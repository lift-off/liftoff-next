package ch.idev.liftoff

import ch.idev.liftoff.core.CentersOfGravity
import ch.idev.liftoff.core.HorizontalTail
import ch.idev.liftoff.core.JoinerShape
import ch.idev.liftoff.core.NeutralPointRange
import ch.idev.liftoff.core.RovingCut
import ch.idev.liftoff.core.SparBuild
import ch.idev.liftoff.core.SparConstruction
import ch.idev.liftoff.core.SparInputs
import ch.idev.liftoff.core.Variant
import ch.idev.liftoff.core.WingJoinerInputs
import ch.idev.liftoff.core.WingSection
import ch.idev.liftoff.core.WingSparCap
import ch.idev.liftoff.core.wingspanMm
import java.util.UUID
import kotlin.math.max

/** How far back the center of gravity lies, from docile to fast. */
enum class StabilityLevel { SAFE, GLIDE, SPEED }

operator fun CentersOfGravity.get(level: StabilityLevel): Double = when (level) {
    StabilityLevel.SAFE -> safe
    StabilityLevel.GLIDE -> glide
    StabilityLevel.SPEED -> speed
}

enum class TailKind { HORIZONTAL, V }

typealias Limit = ClosedFloatingPointRange<Double>

/** The same limits as in the desktop app. */
object Limits {
    val wingspanMm = 500.0..10_000.0
    val aspectRatio = 4.0..40.0
    val massWithoutWingG = 50.0..50_000.0
    val wingLoadingGPerDm2 = 1.0..300.0
    val staticMarginPercent = 1.0..30.0
    val liftCoefficient = 0.1..1.2
    val tailArmMm = 100.0..5000.0
    val tailDistanceMm = 0.0..5000.0
    val openingAngleDegrees = 60.0..170.0
    val chordMm = 10.0..1000.0
    val sweepOffsetMm = -1000.0..1000.0
    val thicknessPercent = 1.0..30.0
    val sparWidthMm = 1.0..200.0
    val sparLiftCoefficient = 0.1..2.0
    val sparSpeedMPerS = 1.0..150.0

    private const val SMALLEST_PANEL_MM = 5.0

    fun positionMm(index: Int, sections: List<WingSection>): Limit {
        val lowest = sections[index - 1].positionMm + SMALLEST_PANEL_MM
        val highest = sections.getOrNull(index + 1)?.let { it.positionMm - SMALLEST_PANEL_MM } ?: 5000.0
        return lowest..max(lowest, highest)
    }
}

/** What the core uses if nothing is entered. */
object Usual {
    const val LOWEST_LIFT_COEFFICIENT = 0.5
    const val HIGHEST_LIFT_COEFFICIENT = 0.8
    const val SPAR_LIFT_COEFFICIENT = 1.0
    const val SPAR_SPEED_M_PER_S = 40.0
    const val OPENING_ANGLE_DEGREES = 105.0
}

private const val NOTHING_UNKNOWN = "{}"

fun Variant.copyNamed(name: String): Variant =
    copy(id = UUID.randomUUID().toString(), name = name, description = null, sparBuild = null)

val Variant.aspectRatio: Double
    get() {
        val areaMm2 = wing.sections.zipWithNext { inner, outer -> (outer.positionMm - inner.positionMm) * (inner.chordMm + outer.chordMm) }.sum()
        return wingspanMm(this).let { it * it } / areaMm2
    }

val Variant.tailKind: TailKind get() = if (vTailOpeningAngleDegrees == null) TailKind.HORIZONTAL else TailKind.V

/** Keeps the size of a tail that the user entered. */
fun Variant.withTailKind(kind: TailKind): Variant =
    if (kind == tailKind) this else copy(vTailOpeningAngleDegrees = if (kind == TailKind.V) Usual.OPENING_ANGLE_DEGREES else null)

val Variant.tailName: String get() = if (tailKind == TailKind.V) t("V-tail") else t("Horizontal tail")

/** Liftoff then suggests the wing loading. */
fun Variant.withMassWithoutWing(massG: Double): Variant =
    copy(design = design.copy(massWithoutWingG = massG, wingLoadingGPerDm2 = null))

fun Variant.withWingLoading(value: Double): Variant =
    copy(design = design.copy(wingLoadingGPerDm2 = value, massWithoutWingG = null))

private val Variant.rangeInputs: NeutralPointRange get() = neutralPoint ?: NeutralPointRange(null, null, NOTHING_UNKNOWN)

fun Variant.withLowestLiftCoefficient(value: Double): Variant = copy(neutralPoint = rangeInputs.copy(minLiftCoefficient = value))

fun Variant.withHighestLiftCoefficient(value: Double): Variant = copy(neutralPoint = rangeInputs.copy(maxLiftCoefficient = value))

fun Variant.withSpar(change: SparInputs.() -> SparInputs): Variant =
    copy(spar = (spar ?: SparInputs(null, null, null, NOTHING_UNKNOWN)).change())

val Variant.sparConstruction: SparConstruction get() = spar?.construction ?: SparConstruction.CARBON

val Variant.joinerShape: JoinerShape get() = wingJoiner?.shape ?: JoinerShape.ROUND

fun Variant.withJoinerShape(shape: JoinerShape): Variant =
    copy(wingJoiner = (wingJoiner ?: WingJoinerInputs(null, NOTHING_UNKNOWN)).copy(shape = shape))

fun Variant.withSection(index: Int, change: WingSection.() -> WingSection): Variant =
    copy(wing = wing.copy(sections = wing.sections.changed(index, change)))

fun HorizontalTail.withSection(index: Int, change: WingSection.() -> WingSection): HorizontalTail =
    copy(sections = sections.changed(index, change))

private fun List<WingSection>.changed(index: Int, change: WingSection.() -> WingSection) =
    mapIndexed { position, section -> if (position == index) section.change() else section }

fun Variant.isPanelBreak(index: Int): Boolean = index > 0 && index < wing.sections.size - 1

/** The airfoils that the wing names, from the root to the tip. */
val Variant.airfoilNames: List<String> get() = wing.sections.mapNotNull { it.airfoil }.distinct()

/** One airfoil for the whole wing, built as thick as it is. */
fun Variant.withAirfoil(name: String, thicknessPercent: Double?): Variant {
    val sections = wing.sections.mapIndexed { index, section ->
        if (isPanelBreak(index)) section.copy(airfoil = null, thicknessPercent = null)
        else section.copy(airfoil = name, thicknessPercent = thicknessPercent ?: section.thicknessPercent)
    }
    return copy(wing = wing.copy(sections = sections))
}

/** Builds one section as thick as its airfoil. `null` blends airfoil and thickness between the neighbors. */
fun Variant.withSectionAirfoil(index: Int, name: String?, thicknessPercent: Double?): Variant = withSection(index) {
    copy(airfoil = name, thicknessPercent = if (name == null) null else thicknessPercent ?: this.thicknessPercent)
}

fun Variant.withReplacedAirfoil(old: String, new: String): Variant =
    copy(wing = wing.copy(sections = wing.sections.map { if (it.airfoil == old) it.copy(airfoil = new) else it }))

fun Variant.laidMm(cap: WingSparCap): List<Double> = sparBuild?.laidMm(cap) ?: emptyList()

private fun SparBuild.laidMm(cap: WingSparCap) = when (cap) {
    WingSparCap.LEFT_UPPER -> leftUpperLaidMm
    WingSparCap.LEFT_LOWER -> leftLowerLaidMm
    WingSparCap.RIGHT_UPPER -> rightUpperLaidMm
    WingSparCap.RIGHT_LOWER -> rightLowerLaidMm
}

private fun SparBuild.withLaid(cap: WingSparCap, laidMm: List<Double>) = when (cap) {
    WingSparCap.LEFT_UPPER -> copy(leftUpperLaidMm = laidMm)
    WingSparCap.LEFT_LOWER -> copy(leftLowerLaidMm = laidMm)
    WingSparCap.RIGHT_UPPER -> copy(rightUpperLaidMm = laidMm)
    WingSparCap.RIGHT_LOWER -> copy(rightLowerLaidMm = laidMm)
}

fun Variant.withConfirmedCuts(cuts: List<RovingCut>): Variant {
    val nothing = SparBuild(emptyList(), emptyList(), emptyList(), emptyList(), emptyList(), NOTHING_UNKNOWN)
    return copy(sparBuild = (sparBuild ?: nothing).copy(confirmedCuts = cuts))
}

/** The first roving confirms the cuts that the user sees. */
fun Variant.withRoving(lengthMm: Double, cap: WingSparCap, cuts: List<RovingCut>): Variant {
    val begun = if (sparBuild == null) withConfirmedCuts(cuts) else this
    return begun.copy(sparBuild = begun.sparBuild!!.withLaid(cap, laidMm(cap) + lengthMm))
}

fun Variant.withoutRoving(lengthMm: Double, cap: WingSparCap): Variant {
    val laid = laidMm(cap)
    val index = laid.lastIndexOf(lengthMm)
    return if (index < 0) this else copy(sparBuild = sparBuild!!.withLaid(cap, laid.filterIndexed { position, _ -> position != index }))
}

fun Variant.withoutLastRoving(cap: WingSparCap): Variant = laidMm(cap).lastOrNull()?.let { withoutRoving(it, cap) } ?: this

/** Usual loads, as in the old Liftoff. */
data class LoadCase(val kind: Kind, val speedMPerS: Double, val liftCoefficient: Double = 0.8) {
    enum class Kind { THERMAL, ALLROUND, LARGE, COMPETITION, EXTREME }

    companion object {
        fun all(construction: SparConstruction): List<LoadCase> = when (construction) {
            SparConstruction.CARBON -> listOf(
                LoadCase(Kind.ALLROUND, 30.0), LoadCase(Kind.LARGE, 40.0), LoadCase(Kind.COMPETITION, 50.0), LoadCase(Kind.EXTREME, 60.0),
            )
            SparConstruction.PINE -> listOf(LoadCase(Kind.THERMAL, 15.0), LoadCase(Kind.ALLROUND, 20.0), LoadCase(Kind.LARGE, 30.0))
        }
    }
}
