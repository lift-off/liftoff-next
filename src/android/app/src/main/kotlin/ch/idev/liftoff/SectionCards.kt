package ch.idev.liftoff

import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalFocusManager
import ch.idev.liftoff.core.HorizontalTail
import ch.idev.liftoff.core.VTailFigures
import ch.idev.liftoff.core.WingSection
import ch.idev.liftoff.core.withChord
import ch.idev.liftoff.core.withPosition
import ch.idev.liftoff.core.withSweepOffset
import ch.idev.liftoff.core.withoutPanelBreak

/** The values of one section of the wing. */
@Composable
fun SectionSheet(model: ModelEditor, index: Int, close: () -> Unit) {
    val sections = model.variant.wing.sections
    LowSheet(sectionName(index, sections.size), close) { modifier ->
        // The section can disappear while the sheet closes.
        if (index in sections.indices) Cards(modifier) { WingSectionCards(model, index, onRemove = close) }
    }
}

/** The cards with the values of one section of the wing. */
@Composable
fun WingSectionCards(model: ModelEditor, index: Int, onRemove: () -> Unit) {
    var isChoosingAirfoil by remember { mutableStateOf(false) }
    val focusManager = LocalFocusManager.current
    val sections = model.variant.wing.sections
    val section = sections[index]
    val isBreak = model.variant.isPanelBreak(index)
    val sweepOffsetMm = section.sweepOffsetMm ?: model.results.complete.wing.sections.getOrNull(index)?.sweepOffsetMm

    CardSection {
        if (index > 0) {
            row {
                NumberRow(Term.POSITION, section.positionMm, Limits.positionMm(index, sections), unit = "mm", step = 10.0, decimals = 1) {
                    model.variant = withPosition(model.variant, index.toUInt(), it)
                }
            }
        }
        row {
            NumberRow(Term.CHORD, section.chordMm, Limits.chordMm, unit = "mm", decimals = 1) { model.variant = withChord(model.variant, index.toUInt(), it) }
        }
        if (index > 0) {
            row {
                NumberRow(Term.SWEEP_OFFSET, sweepOffsetMm, Limits.sweepOffsetMm, unit = "mm", decimals = 1) {
                    model.variant = withSweepOffset(model.variant, index.toUInt(), it)
                }
            }
        }
    }
    CardSection(below = {
        if (isBreak && section.airfoil != null) {
            WideButton(t("Blend Between the Neighbors")) { model.variant = model.variant.withSection(index) { copy(airfoil = null) } }
        }
    }) {
        row { OpenRow(Term.AIRFOIL.label, section.airfoil ?: t("Blended")) { isChoosingAirfoil = true } }
        row {
            NumberRow(Term.THICKNESS, section.thicknessPercent, Limits.thicknessPercent, unit = "%", step = 0.5, decimals = 1) {
                model.variant = model.variant.withSection(index) { copy(thicknessPercent = it) }
            }
        }
        row {
            NumberRow(Term.SPAR_WIDTH, section.sparWidthMm, Limits.sparWidthMm, unit = "mm", decimals = 1) {
                model.variant = model.variant.withSection(index) { copy(sparWidthMm = it) }
            }
        }
    }
    if (isBreak) {
        WideButton(t("Remove Break"), isDestructive = true) {
            focusManager.clearFocus()
            onRemove()
            model.variant = withoutPanelBreak(model.variant, index.toUInt())
        }
    }
    if (isChoosingAirfoil) AirfoilSheet(model, AirfoilPlace.section(index, model.variant)) { isChoosingAirfoil = false }
}

/** The tail. The first change of its size turns the suggestion into a tail of the user. */
@Composable
fun TailCards(model: ModelEditor) {
    val focusManager = LocalFocusManager.current
    val variant = model.variant
    val complete = model.results.complete.horizontalTail
    val tail = variant.horizontalTail ?: complete
    if (tail == null) {
        Text(t("Liftoff can suggest a tail as soon as the other values are complete."))
        return
    }
    fun sweepOffsetMm(index: Int) = tail.sections[index].sweepOffsetMm ?: complete?.sections?.getOrNull(index)?.sweepOffsetMm

    // All leading edges stay where they are, so the missing offsets become entered ones.
    fun change(apply: HorizontalTail.() -> HorizontalTail) {
        val current = model.variant.horizontalTail ?: tail
        val sections = current.sections.mapIndexed { index, section -> section.copy(sweepOffsetMm = section.sweepOffsetMm ?: sweepOffsetMm(index)) }
        model.variant = model.variant.copy(horizontalTail = current.copy(sections = sections).apply())
    }

    Segments(t("Kind of tail"), variant.tailKind, listOf(Choice(TailKind.HORIZONTAL, t("Horizontal tail")), Choice(TailKind.V, t("V-tail")))) {
        model.variant = model.variant.withTailKind(it)
    }
    variant.vTailOpeningAngleDegrees?.let { VTailCard(model, it) }
    CardSection {
        row {
            NumberRow(Term.DISTANCE_FROM_WING, tail.distanceFromWingMm, Limits.tailDistanceMm, unit = "mm", step = 10.0) { change { copy(distanceFromWingMm = it) } }
        }
    }
    tail.sections.forEachIndexed { index, section ->
        TailSectionCard(index, tail.sections, sweepOffsetMm(index), { change { withSection(index, it) } }) {
            focusManager.clearFocus()
            change { copy(sections = sections - sections[index]) }
        }
    }
    if (variant.horizontalTail != null) {
        WideButton(t("Suggest the Tail Again"), icon = Icons.reset) { model.variant = model.variant.copy(horizontalTail = null) }
    }
}

@Composable
private fun TailSectionCard(index: Int, sections: List<WingSection>, sweepOffsetMm: Double?, change: (WingSection.() -> WingSection) -> Unit, remove: () -> Unit) {
    val isBreak = index > 0 && index < sections.size - 1
    CardSection(
        sectionName(index, sections.size),
        below = if (isBreak) ({ WideButton(t("Remove Break"), isDestructive = true, onClick = remove) }) else null,
    ) {
        if (index > 0) {
            row {
                NumberRow(Term.POSITION, sections[index].positionMm, Limits.positionMm(index, sections), unit = "mm", step = 5.0, decimals = 1) {
                    change { copy(positionMm = it) }
                }
            }
        }
        row { NumberRow(Term.CHORD, sections[index].chordMm, Limits.chordMm, unit = "mm", decimals = 1) { change { copy(chordMm = it) } } }
        if (index > 0) {
            row { NumberRow(Term.SWEEP_OFFSET, sweepOffsetMm, Limits.sweepOffsetMm, unit = "mm", decimals = 1) { change { copy(sweepOffsetMm = it) } } }
        }
    }
}

@Composable
private fun VTailCard(model: ModelEditor, openingAngleDegrees: Double) {
    val vTail = model.result.stability?.vTail
    val details = model.result.details
    CardSection(below = { VTailNote(vTail) }) {
        row {
            NumberRow(Term.OPENING_ANGLE, openingAngleDegrees, Limits.openingAngleDegrees, unit = "°", step = 5.0) {
                model.variant = model.variant.copy(vTailOpeningAngleDegrees = it)
            }
        }
        if (vTail != null && details != null) {
            row { ResultRow(Term.V_TAIL_HORIZONTAL_AREA, vTail.horizontalAreaDm2.text(1, "dm²")) }
            row { ResultRow(Term.V_TAIL_VERTICAL_AREA, vTail.verticalAreaDm2.text(1, "dm²")) }
            row { ResultRow(Term.RECOMMENDED_VERTICAL_TAIL, details.verticalTailAreaDm2.text(1, "dm²")) }
        }
    }
}

/** What the user should know about every result with a V-tail. */
@Composable
fun VTailNote(vTail: VTailFigures?) {
    if (vTail?.isTooSteep == true) Note(t("Below an opening angle of 100°, measurements in the wind tunnel no longer support the calculation."))
    Note(t("All sizes run along the slanted halves. The decalage is measured in the vertical, parallel to the fuselage. The calculation of V-tails is not yet confirmed with real models."))
}
