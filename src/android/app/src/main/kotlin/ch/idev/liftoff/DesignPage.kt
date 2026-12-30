package ch.idev.liftoff

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.WingSection
import ch.idev.liftoff.core.wingspanMm
import ch.idev.liftoff.core.withAspectRatio
import ch.idev.liftoff.core.withPanelBreak
import ch.idev.liftoff.core.withWingspan
import kotlin.math.max

private sealed interface DesignSheet {
    data object WingAirfoil : DesignSheet
    data class MissingAirfoil(val name: String) : DesignSheet
    data class Section(val index: Int) : DesignSheet
    data object Tail : DesignSheet
}

/** The inputs of the model with the most important results. */
@Composable
fun DesignPage(model: ModelEditor) {
    var isIn3D by rememberSaveable { mutableStateOf(true) }
    var sheet by remember { mutableStateOf<DesignSheet?>(null) }
    var selection by remember { mutableStateOf(PlanSelection(PlanSurface.WING, 0)) }

    DrawingAndValues(
        drawing = { modifier ->
            Box(modifier) {
                if (isIn3D) {
                    TurnableModel(model.results.solid, Modifier.fillMaxSize().gridPaper())
                } else {
                    PlanDrawing(model, PlanContent.Shape(insertsBreaks = false), selection = selection) { selection = it }
                }
                Segments(t("Display"), isIn3D, listOf(Choice(false, t("Plan")), Choice(true, "3D")), Modifier.align(Alignment.TopEnd).padding(10.dp).width(140.dp)) { isIn3D = it }
            }
        },
        values = { modifier ->
            Cards(modifier) {
                if (model.open.model.isUntouched) {
                    WideButton(t("Start from a Sample or an Old Model…"), icon = Icons.import) { model.sheet = ModelEditor.Sheet.START }
                }
                Problems(model) { sheet = DesignSheet.MissingAirfoil(it) }
                MainResults(model)
                SizeCard(model)
                WingCard(model) { sheet = it }
                TailCard(model) { sheet = DesignSheet.Tail }
                MoreValues(model)
            }
        },
    )
    val close = { sheet = null }
    when (val shown = sheet) {
        null -> {}
        DesignSheet.WingAirfoil -> AirfoilSheet(model, AirfoilPlace.wholeWing(model.variant), close)
        is DesignSheet.MissingAirfoil -> AirfoilSheet(model, AirfoilPlace.missing(shown.name, model.variant), close)
        is DesignSheet.Section -> SectionSheet(model, shown.index, close)
        DesignSheet.Tail -> LowSheet(model.variant.tailName, close) { modifier -> Cards(modifier) { TailCards(model) } }
    }
}

@Composable
private fun Problems(model: ModelEditor, replace: (String) -> Unit) {
    model.result.problem?.let { ProblemRow(it.text) }
    val missing = model.results.missingAirfoils
    if (missing.isEmpty()) return
    ProblemRow(t("These airfoils are missing: %@. Replace them with others.", missing.joinToString()))
    for (name in missing) WideButton(t("Replace %@…", name)) { replace(name) }
}

@Composable
private fun MainResults(model: ModelEditor) {
    val overview = model.result.overview
    val stability = model.result.stability
    val best = overview?.bestGlideRatio
    CardSection(modifier = Modifier.tourTarget(TourTarget.Results)) {
        row {
            ResultGrid(
                listOf(
                    Result(Term.CENTER_OF_GRAVITY, stability?.centersOfGravityMm?.get(model.level).text(unit = "mm")),
                    Result(Term.NEUTRAL_POINT, stability?.neutralPointMm.text(unit = "mm")),
                    Result(Term.MASS, overview?.massG.text(unit = "g")),
                    Result(Term.AREA, overview?.areaDm2.text(1, "dm²")),
                    Result(Term.ASPECT_RATIO, model.variant.aspectRatio.text(1)),
                    Result(Term.BEST_GLIDE_RATIO, if (best?.isUncertain == true) t("at least %@", best.value.text(1)) else best?.value.text(1)),
                ),
            )
        }
    }
}

@Composable
private fun SizeCard(model: ModelEditor) {
    val variant = model.variant
    val design = variant.design
    // Follows from the wing loading if the user entered that one.
    val massWithoutWingG = if (design.wingLoadingGPerDm2 == null) design.massWithoutWingG else model.result.overview?.massWithoutWingG?.rounded()
    CardSection(t("Size and weight")) {
        row {
            NumberRow(Term.WINGSPAN, wingspanMm(variant), Limits.wingspanMm, Modifier.tourTarget(TourTarget.Wingspan), unit = "mm", step = 50.0) {
                model.variant = withWingspan(model.variant, it)
            }
        }
        row {
            NumberRow(Term.ASPECT_RATIO, variant.aspectRatio, Limits.aspectRatio, step = 0.5, decimals = 1) { model.variant = withAspectRatio(model.variant, it) }
        }
        row {
            NumberRow(Term.MASS_WITHOUT_WING, massWithoutWingG, Limits.massWithoutWingG, unit = "g", step = 50.0) {
                model.variant = model.variant.withMassWithoutWing(it)
            }
        }
        row {
            NumberRow(
                Term.WING_LOADING, model.results.complete.design.wingLoadingGPerDm2, Limits.wingLoadingGPerDm2, unit = "g/dm²", decimals = 1,
                suggestion = Suggestion(design.wingLoadingGPerDm2 == null) {
                    model.variant = model.variant.withMassWithoutWing(max(Limits.massWithoutWingG.start, massWithoutWingG ?: 0.0))
                },
            ) { model.variant = model.variant.withWingLoading(it) }
        }
    }
}

@Composable
private fun WingCard(model: ModelEditor, open: (DesignSheet) -> Unit) {
    val names = model.variant.airfoilNames
    val sections = model.results.complete.wing.sections
    CardSection(
        t("Wing"),
        below = { WideButton(t("Insert Break"), icon = Icons.add) { model.variant = withPanelBreak(model.variant) } },
    ) {
        row { OpenRow(Term.AIRFOIL.label, names.joinToString(" / ").ifEmpty { t("Choose…") }) { open(DesignSheet.WingAirfoil) } }
        sections.forEachIndexed { index, section ->
            row { OpenRow(sectionName(index, sections.size), sectionText(section, index)) { open(DesignSheet.Section(index)) } }
        }
    }
}

private fun sectionText(section: WingSection, index: Int): String {
    val chord = section.chordMm.text(unit = "mm")
    return if (index == 0) chord else t("%@ at %@", chord, section.positionMm.text())
}

@Composable
private fun TailCard(model: ModelEditor, open: () -> Unit) {
    val sections = model.results.complete.horizontalTail?.sections.orEmpty()
    val size = if (sections.isEmpty()) "–" else "${(2 * sections.last().positionMm).text()} × ${sections.first().chordMm.text(unit = "mm")}"
    val isSuggested = model.variant.horizontalTail == null
    CardSection(footer = if (isSuggested) t("Suggestion. The tail follows the other values. As soon as you change it, it stays as it is.") else null) {
        row { OpenRow(model.variant.tailName, size, open) }
    }
}

@Composable
private fun MoreValues(model: ModelEditor) {
    val design = model.variant.design
    CardSection(t("More values")) {
        row {
            NumberRow(
                Term.STATIC_MARGIN, model.results.complete.design.staticMarginPercent, Limits.staticMarginPercent, unit = "%", decimals = 1,
                suggestion = Suggestion(design.staticMarginPercent == null) { model.changeDesign { copy(staticMarginPercent = null) } },
            ) { model.changeDesign { copy(staticMarginPercent = it) } }
        }
        row {
            NumberRow(Term.LIFT_COEFFICIENT, design.liftCoefficient, Limits.liftCoefficient, step = 0.1, decimals = 2) {
                model.changeDesign { copy(liftCoefficient = it) }
            }
        }
        // The arm only sets the place and size of the suggested tail.
        if (model.variant.horizontalTail == null) {
            row {
                NumberRow(
                    Term.TAIL_ARM, design.tailArmMm ?: model.result.details?.tailArmMm?.rounded(), Limits.tailArmMm, unit = "mm", step = 10.0,
                    suggestion = Suggestion(design.tailArmMm == null) { model.changeDesign { copy(tailArmMm = null) } },
                ) { model.changeDesign { copy(tailArmMm = it) } }
            }
        }
    }
}
