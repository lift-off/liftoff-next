package ch.idev.liftoff

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import ch.idev.liftoff.core.HorizontalTail
import ch.idev.liftoff.core.Variant
import ch.idev.liftoff.core.WingSection
import ch.idev.liftoff.core.insertedBreak
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min

enum class PlanSurface { WING, TAIL }

data class PlanSelection(val surface: PlanSurface, val index: Int)

/** The outline of the right half. Every section has a sweep offset. */
data class PlanShape(val wing: List<WingSection>, val tail: HorizontalTail?) {
    enum class Part { LEADING_EDGE, TRAILING_EDGE, PANEL }

    /** `index` is the one of the section, or of the outer section of a panel. */
    data class Target(val part: Part, val surface: PlanSurface, val index: Int)

    val surfaces: List<PlanSurface> get() = if (tail == null) listOf(PlanSurface.WING) else PlanSurface.entries

    fun sections(surface: PlanSurface): List<WingSection> = if (surface == PlanSurface.WING) wing else tail?.sections ?: emptyList()

    fun offsetMm(surface: PlanSurface): Double = if (surface == PlanSurface.WING) 0.0 else tail?.distanceFromWingMm ?: 0.0

    /** Writes only the surface that changed, so that a suggested tail stays a suggestion. */
    fun appliedTo(variant: Variant, surface: PlanSurface): Variant = when (surface) {
        PlanSurface.WING -> variant.copy(wing = variant.wing.copy(sections = wing))
        PlanSurface.TAIL -> variant.copy(horizontalTail = tail)
    }

    fun withBreak(surface: PlanSurface, positionMm: Double): PlanShape =
        insertedBreak(sections(surface), positionMm)?.let { with(it, surface) } ?: this

    private fun with(sections: List<WingSection>, surface: PlanSurface): PlanShape = when (surface) {
        PlanSurface.WING -> copy(wing = sections)
        PlanSurface.TAIL -> copy(tail = tail?.copy(sections = sections))
    }

    /** Whole millimeters within the limits, as in the desktop app. */
    fun dragged(target: Target, spanwiseMm: Double, chordwiseMm: Double): PlanShape {
        val across = spanwiseMm.rounded()
        val back = chordwiseMm.rounded()
        if (across == 0.0 && back == 0.0) return this
        if (target.surface == PlanSurface.TAIL && (target.part == Part.PANEL || (target.part == Part.LEADING_EDGE && target.index == 0))) {
            return copy(tail = tail?.copy(distanceFromWingMm = moved(offsetMm(PlanSurface.TAIL), back, Limits.tailDistanceMm)))
        }
        val sections = sections(target.surface).toMutableList()
        val index = target.index
        if (target.part == Part.PANEL) {
            // The root is fixed, so the innermost panel moves only its outer section.
            val first = max(1, index - 1)
            val lowest = Limits.positionMm(first, sections).start - sections[first].positionMm
            val highest = Limits.positionMm(index, sections).endInclusive - sections[index].positionMm
            val allowed = min(max(across, min(0.0, lowest)), max(0.0, highest))
            for (moving in first..index) {
                val section = sections[moving]
                sections[moving] = section.copy(
                    positionMm = section.positionMm + allowed,
                    sweepOffsetMm = moved(section.sweepOffsetMm ?: 0.0, back, Limits.sweepOffsetMm),
                )
            }
        } else {
            if (index > 0) sections[index] = sections[index].copy(positionMm = moved(sections[index].positionMm, across, Limits.positionMm(index, sections)))
            if (target.part == Part.TRAILING_EDGE) {
                sections[index] = sections[index].copy(chordMm = moved(sections[index].chordMm, back, Limits.chordMm))
            } else if (index > 0) {
                sections[index] = sections[index].copy(sweepOffsetMm = moved(sections[index].sweepOffsetMm ?: 0.0, back, Limits.sweepOffsetMm))
            }
        }
        return with(sections, target.surface)
    }

    companion object {
        /** `complete` fills in what the user has not entered. */
        fun of(variant: Variant, complete: Variant): PlanShape {
            val tail = variant.horizontalTail ?: complete.horizontalTail
            return PlanShape(
                withOffsets(variant.wing.sections, complete.wing.sections),
                tail?.copy(sections = withOffsets(tail.sections, complete.horizontalTail?.sections ?: emptyList())),
            )
        }

        private fun withOffsets(sections: List<WingSection>, complete: List<WingSection>) = sections.mapIndexed { index, section ->
            section.copy(sweepOffsetMm = section.sweepOffsetMm ?: complete.getOrNull(index)?.sweepOffsetMm ?: 0.0)
        }

        /** The leading edge of the wing root is the origin, so it cannot move. */
        fun hasHandle(surface: PlanSurface, index: Int, part: Part): Boolean =
            !(surface == PlanSurface.WING && index == 0 && part == Part.LEADING_EDGE)

        private fun moved(start: Double, by: Double, range: Limit): Double = if (by == 0.0) start else (start + by).rounded().coerceIn(range)
    }
}

/** Where the plan lies on the screen, in points. The origin is the leading edge of the wing root. */
data class PlanPlacement(val pointsPerMm: Double, val origin: Offset) {
    data class InsertPlace(val surface: PlanSurface, val positionMm: Double, val center: Offset)

    fun zoomed(scale: Float, shift: Offset) = PlanPlacement(pointsPerMm * scale, origin * scale + shift)

    fun point(spanwiseMm: Double, chordwiseMm: Double) =
        Offset((origin.x + spanwiseMm * pointsPerMm).toFloat(), (origin.y + chordwiseMm * pointsPerMm).toFloat())

    /** The plus buttons in the middle of the panels. Narrow panels get none. */
    fun insertPlaces(shape: PlanShape): List<InsertPlace> = shape.surfaces.flatMap { surface ->
        shape.sections(surface).zipWithNext().mapIndexedNotNull { index, (inner, outer) ->
            val smallest = if (surface == PlanSurface.WING && index == 0) 110.0 else 74.0
            if ((outer.positionMm - inner.positionMm) * pointsPerMm < smallest) return@mapIndexedNotNull null
            val positionMm = ((inner.positionMm + outer.positionMm) / 2).rounded()
            val middleMm = (inner.frontMm + outer.frontMm) / 2 + (inner.chordMm + outer.chordMm) / 4
            InsertPlace(surface, positionMm, point(positionMm, shape.offsetMm(surface) + middleMm))
        }
    }

    /** The nearest handle first, then a section line, then a panel. */
    fun target(touch: Offset, shape: PlanShape): PlanShape.Target? {
        var best: PlanShape.Target? = null
        var bestDistance = HANDLE_REACH
        for (surface in shape.surfaces) {
            shape.sections(surface).forEachIndexed { index, section ->
                for (part in listOf(PlanShape.Part.LEADING_EDGE, PlanShape.Part.TRAILING_EDGE)) {
                    if (!PlanShape.hasHandle(surface, index, part)) continue
                    val depthMm = section.frontMm + if (part == PlanShape.Part.LEADING_EDGE) 0.0 else section.chordMm
                    val distance = (touch - point(section.positionMm, shape.offsetMm(surface) + depthMm)).getDistance()
                    if (distance < bestDistance) {
                        best = PlanShape.Target(part, surface, index)
                        bestDistance = distance
                    }
                }
            }
        }
        return best ?: shape.surfaces.firstNotNullOfOrNull { panelTarget(touch, shape, it) }
    }

    private fun panelTarget(touch: Offset, shape: PlanShape, surface: PlanSurface): PlanShape.Target? {
        val spanwiseMm = (touch.x - origin.x) / pointsPerMm
        val depthMm = (touch.y - origin.y) / pointsPerMm - shape.offsetMm(surface)
        val sections = shape.sections(surface)
        for (index in 1 until sections.size) {
            val (inner, outer) = sections[index - 1] to sections[index]
            val isOnLine = abs(outer.positionMm - spanwiseMm) * pointsPerMm < LINE_REACH
            val share = min(1.0, (spanwiseMm - inner.positionMm) / (outer.positionMm - inner.positionMm))
            if (share < 0 || (spanwiseMm > outer.positionMm && !isOnLine)) continue
            val frontMm = inner.frontMm + (outer.frontMm - inner.frontMm) * share
            val chordMm = inner.chordMm + (outer.chordMm - inner.chordMm) * share
            if (depthMm !in frontMm..frontMm + chordMm) continue
            return PlanShape.Target(if (isOnLine) PlanShape.Part.LEADING_EDGE else PlanShape.Part.PANEL, surface, index)
        }
        return null
    }

    companion object {
        private const val HANDLE_REACH = 26f
        private const val LINE_REACH = 10.0
        private const val TOP = 58.0
        private const val LEFT = 46.0
        private const val BOTTOM = 26.0
        private const val RIGHT = 44.0

        fun fitting(shape: PlanShape, size: Size): PlanPlacement {
            var halfSpanMm = 1.0
            var frontMm = 0.0
            var backMm = 1.0
            for (surface in shape.surfaces) {
                for (section in shape.sections(surface)) {
                    val front = shape.offsetMm(surface) + section.frontMm
                    halfSpanMm = max(halfSpanMm, section.positionMm)
                    frontMm = min(frontMm, front)
                    backMm = max(backMm, front + section.chordMm)
                }
            }
            val width = max(50.0, size.width - LEFT - RIGHT)
            val height = max(50.0, size.height - TOP - BOTTOM)
            val pointsPerMm = min(width / halfSpanMm, height / (backMm - frontMm))
            val spareHeight = height - (backMm - frontMm) * pointsPerMm
            return PlanPlacement(pointsPerMm, Offset(LEFT.toFloat(), (TOP + spareHeight / 2 - frontMm * pointsPerMm).toFloat()))
        }
    }
}

val WingSection.frontMm: Double get() = sweepOffsetMm ?: 0.0

/** On the straight line between the sections that have the value. */
fun List<WingSection>.valueAt(positionMm: Double, value: (WingSection) -> Double?): Double? {
    var inner: Pair<Double, Double>? = null
    for (section in this) {
        val own = value(section) ?: continue
        if (section.positionMm >= positionMm) {
            val (innerMm, innerValue) = inner ?: return own
            if (innerMm >= section.positionMm) return own
            return innerValue + (own - innerValue) * (positionMm - innerMm) / (section.positionMm - innerMm)
        }
        inner = section.positionMm to own
    }
    return inner?.second
}
