package ch.idev.liftoff

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.calculateCentroid
import androidx.compose.foundation.gestures.calculatePan
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import ch.idev.liftoff.core.Variant
import ch.idev.liftoff.core.WingSection
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.floor
import kotlin.math.max
import kotlin.math.min

sealed interface PlanContent {
    /** Fingers drag the points. */
    data class Shape(val insertsBreaks: Boolean) : PlanContent
    data class Spar(val positionMm: Double) : PlanContent
    data class WingJoiner(val positionMm: Double) : PlanContent
}

/** How the fingers moved and enlarged the plan. */
private data class Zoom(val scale: Float = 1f, val shift: Offset = Offset.Zero) {
    fun moved(by: Offset, size: Size) = copy(shift = shift + by).inside(size)

    fun enlarged(factor: Float, middle: Offset, size: Size): Zoom {
        val next = (scale * factor).coerceIn(1f, 8f)
        return Zoom(next, middle - (middle - shift) * (next / scale)).inside(size)
    }

    private fun inside(size: Size) =
        copy(shift = Offset(shift.x.coerceIn(size.width * (1 - scale), 0f), shift.y.coerceIn(size.height * (1 - scale), 0f)))
}

private class PlanDrag(val target: PlanShape.Target, val start: PlanShape, val variant: Variant, val placement: PlanPlacement)

/** The plan of the right half with its dimensions, as in the desktop app. */
@Composable
fun PlanDrawing(model: ModelEditor, content: PlanContent, modifier: Modifier = Modifier, selection: PlanSelection? = null, onSelect: (PlanSelection) -> Unit = {}) {
    var drag by remember { mutableStateOf<PlanDrag?>(null) }
    var zoom by remember { mutableStateOf(Zoom()) }
    val focusManager = LocalFocusManager.current
    val isEditable = content is PlanContent.Shape
    val insertsBreaks = content == PlanContent.Shape(insertsBreaks = true) && drag == null
    val shape = PlanShape.of(model.variant, model.results.complete)
    val description = "${t("Plan")}. ${t("The values beside the plan change it too.")}"

    BoxWithConstraints(modifier.fillMaxSize().background(palette.paper).clipToBounds().semantics { contentDescription = description }) {
        val size = Size(maxWidth.value, maxHeight.value)
        // A fixed scale during a drag keeps the point under the finger.
        val placement = drag?.placement ?: PlanPlacement.fitting(shape, size).zoomed(zoom.scale, zoom.shift)

        fun insertPlace(touch: Offset) =
            if (insertsBreaks) placement.insertPlaces(shape).firstOrNull { (touch - it.center).getDistance() < 24 } else null

        val hands = object : PlanHands {
            override fun begin(touch: Offset): Boolean {
                if (!isEditable || insertPlace(touch) != null) return false
                val target = placement.target(touch, shape) ?: return false
                // A number that the user still types must be in the model before the drag starts.
                focusManager.clearFocus()
                drag = PlanDrag(target, PlanShape.of(model.variant, model.results.complete), model.variant, placement)
                onSelect(PlanSelection(target.surface, target.index))
                return true
            }

            override fun drag(way: Offset) {
                val held = drag ?: return
                val moved = held.start.dragged(held.target, way.x / held.placement.pointsPerMm, way.y / held.placement.pointsPerMm)
                model.draft = if (moved == held.start) null else moved.appliedTo(held.variant, held.target.surface)
            }

            override fun end() {
                model.draft?.let { if (drag != null) model.variant = it }
                drag = null
            }

            override fun cancel() {
                model.draft = null
                drag = null
            }

            override fun transform(way: Offset, factor: Float, middle: Offset) {
                zoom = zoom.enlarged(factor, middle, size).moved(way, size)
            }

            override fun tap(touch: Offset) {
                val place = insertPlace(touch) ?: return
                // A number that the user still types belongs to the section before the change.
                focusManager.clearFocus()
                val changed = PlanShape.of(model.variant, model.results.complete).withBreak(place.surface, place.positionMm)
                model.variant = changed.appliedTo(model.variant, place.surface)
                onSelect(PlanSelection(place.surface, changed.sections(place.surface).indexOfFirst { it.positionMm == place.positionMm }.coerceAtLeast(0)))
            }

            override fun doubleTap() {
                zoom = Zoom()
            }
        }
        val currentHands by rememberUpdatedState<PlanHands>(hands)
        PointCanvas(Modifier.fillMaxSize().pointerInput(Unit) { follow { currentHands } }) {
            PlanPainter(this, shape, placement).draw(model, content, selection.takeIf { isEditable }, drag?.start, insertsBreaks)
        }
    }
}

/** What fingers do on the plan. All places are in points. */
private interface PlanHands {
    /** True if there is something to drag. */
    fun begin(touch: Offset): Boolean
    /** By the whole way since the finger came down. */
    fun drag(way: Offset)
    fun end()
    fun cancel()
    fun transform(way: Offset, factor: Float, middle: Offset)
    fun tap(touch: Offset)
    fun doubleTap()
}

private suspend fun PointerInputScope.follow(hands: () -> PlanHands) {
    var lastTap = 0L
    awaitEachGesture {
        val down = awaitFirstDown()
        var isDragging = hands().begin(down.position / density)
        var hasMoved = false
        while (true) {
            val event = awaitPointerEvent()
            val pressed = event.changes.filter { it.pressed }
            if (pressed.isEmpty()) break
            if (pressed.size > 1 && isDragging) {
                // The first of the two fingers may have touched a point.
                hands().cancel()
                isDragging = false
            }
            val way = pressed[0].position - down.position
            if (pressed.size > 1 || way.getDistance() > viewConfiguration.touchSlop) hasMoved = true
            if (isDragging) {
                hands().drag(way / density)
            } else if (hasMoved) {
                hands().transform(event.calculatePan() / density, event.calculateZoom(), event.calculateCentroid(useCurrent = false) / density)
            }
            event.changes.forEach { it.consume() }
        }
        if (isDragging) hands().end()
        if (hasMoved) return@awaitEachGesture
        if (down.uptimeMillis - lastTap < viewConfiguration.doubleTapTimeoutMillis) hands().doubleTap() else hands().tap(down.position / density)
        lastTap = down.uptimeMillis
    }
}

/** Draws the plan with grid, dimensions, marks and handles. */
private class PlanPainter(private val scope: PointScope, private val shape: PlanShape, private val placement: PlanPlacement) {
    private val colors = scope.colors
    private val size = scope.size

    fun draw(model: ModelEditor, content: PlanContent, selection: PlanSelection?, ghost: PlanShape?, showsInsertButtons: Boolean) {
        drawGrid()
        ModelDrawing(model.results.solid, Camera.fromAbove).drawEdges(scope, Placement(Offset.Zero, placement.origin, placement.pointsPerMm), 1.0, 0.16)
        scope.line(Offset(placement.origin.x, 10f), Offset(placement.origin.x, size.height), colors.mark, dash = floatArrayOf(14f, 5f, 3f, 5f))
        ghost?.surfaces?.forEach { scope.stroke(outline(ghost, it), colors.mutedInk.copy(alpha = 0.5f), dash = floatArrayOf(4f, 4f)) }
        shape.surfaces.forEach(::drawSurface)
        when (content) {
            is PlanContent.Shape -> {
                drawDimensions(selection)
                drawBalance(model)
                selection?.let(::drawHandles)
                if (showsInsertButtons) drawInsertButtons()
            }
            is PlanContent.Spar -> {
                drawSpar(content.positionMm, hasJoiner = false)
                drawDimensions(null)
            }
            is PlanContent.WingJoiner -> {
                drawSpar(content.positionMm, hasJoiner = true)
                drawDimensions(null)
            }
        }
    }

    private fun drawGrid() {
        val stepMm = listOf(5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0).firstOrNull { it * placement.pointsPerMm >= 9 } ?: 1000.0
        val step = stepMm * placement.pointsPerMm
        for (isMajor in listOf(false, true)) {
            val color = if (isMajor) colors.grid else colors.gridMinor
            fun indices(start: Float, length: Float) =
                (ceil(-start / step).toInt()..floor((length - start) / step).toInt()).filter { (it % 5 == 0) == isMajor }
            for (index in indices(placement.origin.x, size.width)) {
                val x = (placement.origin.x + index * step).toFloat()
                scope.line(Offset(x, 0f), Offset(x, size.height), color)
            }
            for (index in indices(placement.origin.y, size.height)) {
                val y = (placement.origin.y + index * step).toFloat()
                scope.line(Offset(0f, y), Offset(size.width, y), color)
            }
        }
        label(t("Grid %@ mm", stepMm.text()), Offset(size.width - 10, size.height - 12), END, isSoft = true)
    }

    private fun outline(shape: PlanShape, surface: PlanSurface): Path {
        val sections = shape.sections(surface)
        val offsetMm = shape.offsetMm(surface)
        return pathOf(edge(sections, 0.0, offsetMm) + edge(sections, 1.0, offsetMm).reversed(), isClosed = true)
    }

    private fun edge(sections: List<WingSection>, share: Double, offsetMm: Double): List<Offset> =
        sections.map { placement.point(it.positionMm, offsetMm + it.frontMm + it.chordMm * share) }

    private fun drawSurface(surface: PlanSurface) {
        val sections = shape.sections(surface)
        val offsetMm = shape.offsetMm(surface)
        val path = outline(shape, surface)
        scope.fill(path, colors.surface.copy(alpha = 0.85f))
        scope.scope.drawPath(path, colors.ink, style = Stroke(1.6f, join = StrokeJoin.Round))
        for (section in sections.drop(1).dropLast(1)) {
            scope.line(edge(listOf(section), 0.0, offsetMm)[0], edge(listOf(section), 1.0, offsetMm)[0], colors.ink, 0.8)
        }
        scope.stroke(pathOf(edge(sections, 0.25, offsetMm)), colors.mutedInk, 0.8, floatArrayOf(8f, 4f))
    }

    private fun drawSpar(positionMm: Double, hasJoiner: Boolean) {
        val sections = shape.wing
        fun frontMm(atMm: Double) = sections.valueAt(atMm) { it.sweepOffsetMm } ?: 0.0
        fun chordMm(atMm: Double) = sections.valueAt(atMm) { it.chordMm } ?: 0.0
        fun centerMm(atMm: Double) = frontMm(atMm) + chordMm(atMm) * SPAR_CHORD_SHARE
        fun side(sign: Int) = sections.map { section ->
            val widthMm = sections.valueAt(section.positionMm) { it.sparWidthMm } ?: 0.0
            placement.point(section.positionMm, centerMm(section.positionMm) + sign * widthMm / 2)
        }
        val spar = pathOf(side(-1) + side(1).reversed(), isClosed = true)
        scope.fill(spar, colors.mutedInk)
        scope.stroke(spar, colors.mutedInk)
        val tipMm = sections.last().positionMm
        val atMm = min(positionMm, tipMm)
        scope.line(placement.point(atMm, frontMm(atMm)), placement.point(atMm, frontMm(atMm) + chordMm(atMm)), colors.mark, 2.0)
        if (!hasJoiner) return
        val (from, to) = listOf(max(0.0, atMm - JOINER_HALF_LENGTH_MM), min(tipMm, atMm + JOINER_HALF_LENGTH_MM)).map { placement.point(it, centerMm(it)) }
        scope.scope.drawLine(colors.mark, from, to, 4f, StrokeCap.Round)
    }

    private fun drawDimensions(selection: PlanSelection?) {
        fun line(from: Offset, to: Offset) = scope.line(from, to, colors.mutedInk, 0.8)
        fun tick(x: Float, y: Float) = line(Offset(x - 4, y + 4), Offset(x + 4, y - 4))
        val topY = max(28f, shape.wing.minOf { placement.point(0.0, it.frontMm).y } - 64)
        var inner: Pair<Float, Double>? = null
        for (section in shape.wing) {
            val front = placement.point(section.positionMm, section.frontMm)
            line(Offset(front.x, max(topY, front.y - 8)), Offset(front.x, topY - 6))
            tick(front.x, topY)
            inner?.let { (fromX, fromMm) ->
                line(Offset(fromX, topY), Offset(front.x, topY))
                if (front.x - fromX > 34) label((section.positionMm - fromMm).text(), Offset((fromX + front.x) / 2, topY - 10), CENTER)
            }
            inner = front.x to section.positionMm
        }
        for (surface in shape.surfaces) {
            val sections = shape.sections(surface)
            for (index in labeled(sections, selection?.takeIf { it.surface == surface }?.index)) {
                val section = sections[index]
                val isTip = index == sections.size - 1
                val top = placement.point(section.positionMm, shape.offsetMm(surface) + section.frontMm)
                val middle = Offset(top.x + if (isTip) 12 else -8, top.y + (section.chordMm * placement.pointsPerMm / 2).toFloat())
                label(section.chordMm.text(), middle, if (isTip) START else END)
                if (index > 0 && section.frontMm.rounded() != 0.0) {
                    label((if (section.frontMm > 0) "+" else "") + section.frontMm.text(), Offset(top.x + 11, top.y - 12), START, isSoft = true)
                }
            }
        }
        shape.tail?.let { tail ->
            val x = placement.origin.x - 30
            val wing = placement.origin.y
            val end = placement.point(0.0, tail.distanceFromWingMm).y
            line(Offset(x, wing), Offset(x, end))
            for (y in listOf(wing, end)) {
                line(Offset(x - 5, y), Offset(placement.origin.x - 12, y))
                tick(x, y)
            }
            label(tail.distanceFromWingMm.text(), Offset(x - 9, (wing + end) / 2), CENTER, degrees = -90f)
        }
    }

    /** The sections whose labels do not collide. The selected one always gets a label. */
    private fun labeled(sections: List<WingSection>, selected: Int?): List<Int> {
        val chosen = mutableListOf<Int>()
        for (index in listOfNotNull(selected, 0, sections.size - 1) + sections.indices) {
            if (index !in sections.indices) continue
            if (chosen.all { abs(sections[it].positionMm - sections[index].positionMm) * placement.pointsPerMm >= 48 }) chosen += index
        }
        return chosen
    }

    private fun drawBalance(model: ModelEditor) {
        val stability = model.result.stability ?: return
        val gravityMm = stability.centersOfGravityMm[model.level]
        val gravity = placement.point(0.0, gravityMm)
        val neutral = placement.point(0.0, stability.neutralPointMm)
        val gap = max(0f, 16 - abs(neutral.y - gravity.y)) / 2 * if (neutral.y < gravity.y) -1 else 1
        scope.scope.drawCircle(colors.paper, 7f, gravity)
        for (start in listOf(0f, 180f)) {
            scope.scope.drawArc(colors.mark, start, 90f, useCenter = true, topLeft = gravity - Offset(7f, 7f), size = Size(14f, 14f))
        }
        scope.scope.drawCircle(colors.mark, 7f, gravity, style = Stroke(1.5f))
        scope.line(neutral - Offset(6f, 0f), neutral + Offset(6f, 0f), colors.ink, 1.5)
        scope.line(neutral - Offset(0f, 6f), neutral + Offset(0f, 6f), colors.ink, 1.5)
        label(t("CG %@", gravityMm.text()), Offset(gravity.x + 13, gravity.y - gap), START, color = colors.mark)
        label(t("NP %@", stability.neutralPointMm.text()), Offset(neutral.x + 13, neutral.y + gap), START)
    }

    private fun drawHandles(selection: PlanSelection) {
        for (surface in shape.surfaces) {
            shape.sections(surface).forEachIndexed { index, section ->
                val isSelected = selection == PlanSelection(surface, index)
                for (part in listOf(PlanShape.Part.LEADING_EDGE, PlanShape.Part.TRAILING_EDGE)) {
                    if (!PlanShape.hasHandle(surface, index, part)) continue
                    val depthMm = section.frontMm + if (part == PlanShape.Part.LEADING_EDGE) 0.0 else section.chordMm
                    val center = placement.point(section.positionMm, shape.offsetMm(surface) + depthMm)
                    val radius = if (isSelected) 7.5f else 5f
                    scope.scope.drawCircle(if (isSelected) colors.accent else colors.paper, radius, center)
                    scope.scope.drawCircle(if (isSelected) colors.paper else colors.accent, radius, center, style = Stroke(2f))
                }
            }
        }
    }

    private fun drawInsertButtons() {
        for (place in placement.insertPlaces(shape)) {
            scope.scope.drawCircle(colors.paper, 11f, place.center)
            scope.scope.drawCircle(colors.accent, 11f, place.center, style = Stroke(1f))
            scope.line(place.center - Offset(5f, 0f), place.center + Offset(5f, 0f), colors.accent, 1.6)
            scope.line(place.center - Offset(0f, 5f), place.center + Offset(0f, 5f), colors.accent, 1.6)
        }
    }

    private fun label(text: String, at: Offset, anchor: Offset, isSoft: Boolean = false, color: Color = colors.ink, degrees: Float = 0f) {
        val style = if (isSoft) Type.caption else Type.caption.copy(fontWeight = FontWeight.SemiBold)
        scope.text(text, at, style, if (isSoft) colors.mutedInk else color, anchor, degrees = degrees)
    }

    private companion object {
        /** For the drawing only. The calculation does not depend on it. */
        const val SPAR_CHORD_SHARE = 1.0 / 3
        const val JOINER_HALF_LENGTH_MM = 130.0
        val START = Offset(0f, 0.5f)
        val CENTER = Offset(0.5f, 0.5f)
        val END = Offset(1f, 0.5f)
    }
}
