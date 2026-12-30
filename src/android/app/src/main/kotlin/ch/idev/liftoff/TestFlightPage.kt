package ch.idev.liftoff

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.CalculationMode
import ch.idev.liftoff.core.FlightSettings
import ch.idev.liftoff.core.Overview
import ch.idev.liftoff.core.Stability
import ch.idev.liftoff.core.StartMode
import ch.idev.liftoff.core.TestFlightResult
import ch.idev.liftoff.core.Variant
import kotlinx.coroutines.delay
import kotlin.math.round

/** A result with the settings that it belongs to. `crashedModel` is from `resultsForPages`, if the model crashed. */
private class Flown(val question: FlightQuestion, val result: TestFlightResult, val crashedModel: String?)

private data class FlightQuestion(val variant: Variant, val mode: CalculationMode, val settings: FlightSettings?)

/** What the settings begin with. New values of the model start them again. */
private data class Subject(val variant: Variant, val level: StabilityLevel, val stability: Stability?, val overview: Overview?)

/** Flies the model. Nothing here changes it until the user adopts the values. */
@Composable
fun TestFlightPage(model: ModelEditor, isShown: Boolean) {
    var settings by remember { mutableStateOf<FlightSettings?>(null) }
    var start by remember { mutableStateOf(StartMode.GLIDE) }
    var flown by remember { mutableStateOf<Flown?>(null) }
    var flightNumber by remember { mutableIntStateOf(0) }
    val question = FlightQuestion(model.variant, model.mode, settings)

    LaunchedEffect(Subject(model.variant, model.level, model.result.stability, model.result.overview)) {
        settings = Trial.first(model.variant, model.result, model.level, start)
        if (settings == null) flown = null
    }
    LaunchedEffect(question, isShown) {
        val asked = question.settings
        if (!isShown || asked == null || flown?.question == question) return@LaunchedEffect
        // The sliders send many values.
        if (flown != null) delay(120)
        val file = model.file
        val (result, crashedModel) = inBackground {
            val result = file.fly(question.variant, question.mode, asked)
            result to if (result.flight?.isCrash == true) file.resultsForPages(listOf(question.variant), 0u, question.mode) else null
        }
        val answered = result.flight?.let { asked.copy(decalageDegrees = it.decalageDegrees) } ?: asked
        flown = Flown(question.copy(settings = answered), result, crashedModel)
        settings = answered
        flightNumber++
    }

    DrawingAndValues(
        drawing = { modifier ->
            Box(modifier, Alignment.Center) {
                if (isShown) {
                    FlightDrawing(model.results.solid, settings?.centerOfGravityMm ?: 0.0, flown?.result, flown?.crashedModel, flightNumber, Modifier.fillMaxSize())
                }
                if (settings != null && flown == null) CircularProgressIndicator()
            }
        },
        values = { modifier ->
            Cards(modifier) {
                flown?.let { VerdictCard(model, it.result) }
                val present = settings
                if (present != null) {
                    TrialCards(
                        model, present, flown?.result,
                        change = {
                            settings = it
                            start = it.start
                        },
                        startAgain = { flightNumber++ },
                    )
                } else {
                    model.result.problem?.let { ProblemRow(it.text) }
                }
            }
        },
    )
}

@Composable
private fun VerdictCard(model: ModelEditor, result: TestFlightResult) {
    result.problem?.let { ProblemRow(it.text) }
    val flight = result.flight ?: return
    CardSection(below = {
        Note(t("This is an approximation. It does not replace a careful first flight and does not guarantee that it succeeds."))
        if (model.variant.tailKind == TailKind.V) VTailNote(model.result.stability?.vTail)
    }) {
        row {
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(flight.verdict.label, color = if (flight.verdict.isGood) palette.text else palette.problem, style = Type.headline)
                for (advice in Trial.advice(flight, result.fitting)) Text(advice.text)
            }
        }
        row {
            ResultGrid(
                listOf(
                    Result(Term.SPEED, flight.trim?.speedMPerS.text(1)),
                    Result(Term.GLIDE_RATIO, flight.trim?.glideRatio.text(1)),
                    Result(Term.SINK_RATE, flight.trim?.sinkRateMPerS.text(2)),
                    Result(Term.TRIM_LIFT, flight.trim?.liftCoefficient.text(2)),
                    Result(Term.NEUTRAL_POINT, model.result.stability?.neutralPointMm.text(unit = "mm")),
                    Result(Term.FLIGHT_MARGIN, flight.staticMarginPercent.text(1, "%")),
                ),
            )
        }
    }
}

@Composable
private fun TrialCards(model: ModelEditor, settings: FlightSettings, result: TestFlightResult?, change: (FlightSettings) -> Unit, startAgain: () -> Unit) {
    val ranges = Trial.Ranges(settings, model.result)
    CardSection(term = Term.START_MODE, below = {
        Segments(t("Start"), settings.start, listOf(Choice(StartMode.GLIDE, t("Glide")), Choice(StartMode.NOSE_DOWN, t("Nose down")))) {
            change(settings.copy(start = it))
        }
    })
    CardSection(t("Settings to try out"), below = {
        result?.fitting?.decalageDegrees?.let { fitting ->
            WideButton(t("Set Fitting Decalage"), isEnabled = fitting != settings.decalageDegrees) { change(settings.copy(decalageDegrees = fitting)) }
        }
        WideButton(t("Start Again"), isEnabled = result?.flight != null, onClick = startAgain)
        val adopted = Trial.adopted(settings, model.variant, model.result)
        WideButton(t("Adopt in the Model"), isPrimary = true, isEnabled = adopted != model.variant) { model.variant = adopted }
        Note(t("Trying out does not change your model. Only “Adopt in the Model” writes center of gravity, decalage and weight into it. “Undo” takes it back."))
    }) {
        row {
            TrialSlider(Term.TRIAL_CENTER_OF_GRAVITY, "mm", 0.5, 1, ranges.centerOfGravityMm, settings.centerOfGravityMm) { change(settings.copy(centerOfGravityMm = it)) }
        }
        row {
            TrialSlider(Term.DECALAGE, "°", 0.1, 1, ranges.decalageDegrees, settings.decalageDegrees ?: 0.0) { change(settings.copy(decalageDegrees = it)) }
        }
        row { TrialSlider(Term.MASS, "g", 10.0, 0, ranges.massG, settings.massG) { change(settings.copy(massG = it)) } }
    }
}

@Composable
private fun TrialSlider(term: Term, unit: String, step: Double, decimals: Int, range: Limit, value: Double, change: (Double) -> Unit) {
    // The scale must not move under the finger.
    var heldRange by remember { mutableStateOf<Limit?>(null) }
    Column {
        NumberRow(term, value, range, unit = unit, step = step, decimals = decimals, change = change)
        LiftoffSlider(term.label, value, heldRange ?: range, onEnd = { heldRange = null }) {
            if (heldRange == null) heldRange = range
            val stepped = (round(it / step) * step).rounded(decimals)
            if (stepped != value) change(stepped)
        }
    }
}

@Composable
fun LiftoffSlider(name: String, value: Double, range: Limit, onEnd: () -> Unit = {}, change: (Double) -> Unit) = Slider(
    value.toFloat(),
    { change(it.toDouble()) },
    Modifier.semantics { contentDescription = name },
    valueRange = range.start.toFloat()..range.endInclusive.toFloat(),
    onValueChangeFinished = onEnd,
    colors = SliderDefaults.colors(thumbColor = palette.accent, activeTrackColor = palette.accent, inactiveTrackColor = palette.control),
)
