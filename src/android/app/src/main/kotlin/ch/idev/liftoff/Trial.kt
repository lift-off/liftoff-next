package ch.idev.liftoff

import ch.idev.liftoff.core.DesignResult
import ch.idev.liftoff.core.FittingFlight
import ch.idev.liftoff.core.Flight
import ch.idev.liftoff.core.FlightSettings
import ch.idev.liftoff.core.StartMode
import ch.idev.liftoff.core.Variant
import ch.idev.liftoff.core.Verdict
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.floor
import kotlin.math.max
import kotlin.math.min

/** The settings of a test flight. They change the model only when the user adopts them. */
object Trial {
    /** Below this static margin, a first flight needs more. */
    private const val LOW_MARGIN_PERCENT = 10.0

    /** Nobody can build it more exactly. */
    private const val SAME_DECALAGE_DEGREES = 0.15

    /** The adopted values, otherwise the chosen level with the fitting decalage. */
    fun first(variant: Variant, result: DesignResult, level: StabilityLevel, start: StartMode): FlightSettings? {
        val stability = result.stability ?: return null
        val massG = result.overview?.massG ?: return null
        return FlightSettings(
            centerOfGravityMm = variant.design.centerOfGravityMm ?: stability.centersOfGravityMm[level].rounded(1),
            decalageDegrees = variant.design.decalageDegrees,
            massG = massG.rounded(),
            start = start,
        )
    }

    /** The variant with the values of the trial. The same variant if nothing differs. */
    fun adopted(settings: FlightSettings, variant: Variant, result: DesignResult): Variant {
        val decalageDegrees = settings.decalageDegrees ?: return variant
        val overview = result.overview ?: return variant
        val massG = overview.massG ?: return variant
        val changed = variant.copy(
            design = variant.design.copy(centerOfGravityMm = settings.centerOfGravityMm, decalageDegrees = decalageDegrees),
        )
        return if (massG.rounded() == settings.massG) changed else changed.withWingLoading((settings.massG / overview.areaDm2).rounded(3))
    }

    /** What the sliders cover. They always reach the present values. */
    class Ranges(settings: FlightSettings, result: DesignResult) {
        val centerOfGravityMm: Limit
        val decalageDegrees: Limit
        val massG: Limit

        init {
            val chordMm = result.stability?.meanAerodynamicChordMm ?: 0.0
            val neutralPointMm = result.stability?.neutralPointMm ?: settings.centerOfGravityMm
            val modelMassG = result.overview?.massG ?: settings.massG
            fun reach(lowest: Double, highest: Double, value: Double) = min(floor(lowest), value)..max(ceil(highest), value)
            centerOfGravityMm = reach(neutralPointMm - 0.5 * chordMm, neutralPointMm + 0.15 * chordMm, settings.centerOfGravityMm)
            decalageDegrees = reach(-3.0, 9.0, settings.decalageDegrees ?: 0.0)
            massG = reach(modelMassG * 0.5, modelMassG * 2, settings.massG)
        }
    }

    sealed interface Advice {
        data class OfVerdict(val verdict: Verdict) : Advice
        data object MoveForward : Advice
        data class UseFitting(val decalageDegrees: Double) : Advice
        data object LessLift : Advice
        data object LowMargin : Advice
    }

    /** What the flight means and what helps. */
    fun advice(flight: Flight, fitting: FittingFlight?): List<Advice> = buildList {
        add(Advice.OfVerdict(flight.verdict))
        val mustMoveForward = flight.verdict == Verdict.UNSTABLE || flight.verdict == Verdict.BARELY_STABLE
        if (mustMoveForward) {
            add(Advice.MoveForward)
        } else if (!flight.verdict.isGood) {
            if (fitting != null && abs(fitting.decalageDegrees - flight.decalageDegrees) >= SAME_DECALAGE_DEGREES) {
                add(Advice.UseFitting(fitting.decalageDegrees))
            } else if (flight.verdict == Verdict.STALLS) {
                add(Advice.LessLift)
            } else {
                add(Advice.MoveForward)
            }
        }
        if (!mustMoveForward && flight.staticMarginPercent < LOW_MARGIN_PERCENT) add(Advice.LowMargin)
    }
}

val Verdict.isGood: Boolean get() = this == Verdict.CALM || this == Verdict.RECOVERS
