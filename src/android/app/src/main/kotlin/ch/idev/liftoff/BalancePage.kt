package ch.idev.liftoff

import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.OutlinePoint
import ch.idev.liftoff.core.Stability
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min

/** Center of gravity, neutral point and decalage. */
@Composable
fun BalancePage(model: ModelEditor) {
    val stability = model.result.stability
    DrawingAndValues(
        drawing = { modifier ->
            if (stability == null) {
                Column(modifier.fillMaxSize().background(palette.paper), Arrangement.spacedBy(8.dp, Alignment.CenterVertically), Alignment.CenterHorizontally) {
                    Icon(Icons.scale, null, Modifier.size(44.dp), tint = palette.mutedInk)
                    Text(t("No center of gravity yet"), color = palette.ink, style = Type.headline)
                }
            } else {
                BalanceFigure(model, stability, modifier.fillMaxSize().gridPaper())
            }
        },
        values = { modifier ->
            Cards(modifier) {
                if (stability != null) {
                    LevelCards(model)
                    AdoptedCard(model)
                    Facts(stability)
                    LiftTable(model, stability)
                } else {
                    model.result.problem?.let { ProblemRow(it.text) }
                }
            }
        },
    )
}

@Composable
private fun LevelCards(model: ModelEditor) {
    CardSection {
        row {
            NumberRow(Term.LIFT_COEFFICIENT, model.variant.design.liftCoefficient, Limits.liftCoefficient, step = 0.1, decimals = 2) {
                model.changeDesign { copy(liftCoefficient = it) }
            }
        }
    }
    CardSection(term = Term.STABILITY_LEVEL, footer = model.level.use, below = {
        for (level in StabilityLevel.entries) {
            val isSelected = level == model.level
            Row(
                Modifier
                    .fillMaxWidth()
                    .clip(controlShape)
                    .background(if (isSelected) palette.selected else Color.Transparent)
                    .selectable(isSelected, role = Role.RadioButton) { model.level = level }
                    .heightIn(min = 44.dp)
                    .padding(horizontal = 10.dp),
                Arrangement.SpaceBetween,
                Alignment.CenterVertically,
            ) {
                Text(level.label)
                Text(model.result.stability?.centersOfGravityMm?.get(level).text(unit = "mm"), style = Type.body.copy(fontFeatureSettings = "tnum"), fontWeight = FontWeight.SemiBold)
            }
        }
    })
}

@Composable
private fun AdoptedCard(model: ModelEditor) {
    val design = model.variant.design
    val centerOfGravityMm = design.centerOfGravityMm ?: return
    CardSection(below = {
        WideButton(t("Remove"), isDestructive = true) { model.changeDesign { copy(centerOfGravityMm = null, decalageDegrees = null) } }
    }) {
        row { ResultRow(Term.ADOPTED_BALANCE, centerOfGravityMm.text(1, "mm")) }
        design.decalageDegrees?.let { row { ResultRow(Term.DECALAGE, it.text(1, "°")) } }
    }
}

@Composable
private fun Facts(stability: Stability) {
    CardSection(below = { stability.vTail?.let { VTailNote(it) } }) {
        row { ResultRow(Term.NEUTRAL_POINT, stability.neutralPointMm.text(unit = "mm")) }
        row { ResultRow(Term.NEUTRAL_POINT_METHODS, stability.althausMm.text(unit = "mm"), "Althaus") }
        row { ResultRow(Term.NEUTRAL_POINT_METHODS, stability.persekeMm.text(unit = "mm"), "Perseke") }
        row { ResultRow(Term.NEUTRAL_POINT_METHODS, stability.schenkMm.text(unit = "mm"), "Schenk") }
        row { ResultRow(Term.MEAN_AERODYNAMIC_CHORD, stability.meanAerodynamicChordMm.text(unit = "mm")) }
        row { ResultRow(Term.TAIL_ARM, stability.tailArmMm.text(unit = "mm")) }
    }
}

@Composable
private fun LiftTable(model: ModelEditor, stability: Stability) {
    val range = model.variant.neutralPoint
    val lowest = range?.minLiftCoefficient ?: Usual.LOWEST_LIFT_COEFFICIENT
    val highest = range?.maxLiftCoefficient ?: Usual.HIGHEST_LIFT_COEFFICIENT
    val design = model.variant.design.liftCoefficient ?: 0.0
    CardSection(t("Center of gravity by lift, in mm")) {
        row {
            NumberRow(Term.LOWEST_LIFT_COEFFICIENT, lowest, Limits.liftCoefficient.start..max(0.1, highest), step = 0.1, decimals = 2) {
                model.variant = model.variant.withLowestLiftCoefficient(it)
            }
        }
        row {
            NumberRow(Term.HIGHEST_LIFT_COEFFICIENT, highest, min(1.2, lowest)..Limits.liftCoefficient.endInclusive, step = 0.1, decimals = 2) {
                model.variant = model.variant.withHighestLiftCoefficient(it)
            }
        }
        row {
            ValueTable(
                heads = listOf(t("CL"), Term.CENTER_OF_PRESSURE.label) + StabilityLevel.entries.map { it.label } + Term.DECALAGE.label,
                rows = stability.range.map { row ->
                    ValueRow(
                        listOf(row.liftCoefficient.text(2), row.centerOfPressureMm.text()) +
                            StabilityLevel.entries.map { row.centersOfGravityMm[it].text() } + row.decalageDegrees.text(1, "°"),
                        isSelected = abs(row.liftCoefficient - design) < 0.01,
                    )
                },
            )
        }
    }
}

/** The airfoil of the wing root on a balance, with the center of gravity as a big number. */
@Composable
private fun BalanceFigure(model: ModelEditor, stability: Stability, modifier: Modifier) {
    val root = model.variant.wing.sections[0]
    val file = model.file
    val outline by produceState(emptyList<OutlinePoint>(), file, root.airfoil) {
        value = root.airfoil?.let { inBackground { file.airfoilOutline(it) } }.orEmpty()
    }
    val centerOfGravityMm = stability.centersOfGravityMm[model.level]
    val level = model.level
    Column(modifier.padding(16.dp).semantics(mergeDescendants = true) {}, Arrangement.spacedBy(4.dp, Alignment.CenterVertically), Alignment.CenterHorizontally) {
        Text(centerOfGravityMm.text(unit = "mm"), color = palette.ink, style = Type.largeTitle.copy(fontWeight = FontWeight.SemiBold, fontFeatureSettings = "tnum"))
        Text(t("behind the leading edge of the wing root"), color = palette.mutedInk, style = Type.footnote, textAlign = TextAlign.Center)
        if (centerOfGravityMm >= stability.neutralPointMm) ProblemRow(t("Unstable: behind the neutral point"))
        PointCanvas(Modifier.fillMaxWidth().weight(1f, fill = false).heightIn(max = 190.dp).fillMaxSize()) {
            drawBalance(stability, level, root.chordMm, outline)
        }
    }
}

private fun PointScope.drawBalance(stability: Stability, level: StabilityLevel, chordMm: Double, outline: List<OutlinePoint>) {
    val centerOfGravityMm = stability.centersOfGravityMm[level]
    val frontMm = min(0.0, centerOfGravityMm)
    val backMm = max(chordMm, max(stability.neutralPointMm, centerOfGravityMm))
    val scale = (size.width - 40) / (backMm - frontMm)
    fun x(mm: Double) = (20 + (mm - frontMm) * scale).toFloat()
    val y = size.height * 0.42f
    if (outline.isEmpty()) {
        line(Offset(x(0.0), y), Offset(x(chordMm), y), colors.ink, 2.0)
    } else {
        val airfoil = pathOf(outline.map { Offset(x(it.x * chordMm), y - (it.y * chordMm * scale).toFloat()) }, isClosed = true)
        fill(airfoil, colors.surface)
        stroke(airfoil, colors.ink, 1.5)
    }
    val foot = y + size.height * 0.22f
    fun mark(x: Float, top: Float, color: Color, width: Double = 1.0, dash: FloatArray? = null) = line(Offset(x, top), Offset(x, foot), color, width, dash)
    for (other in StabilityLevel.entries) if (other != level) mark(x(stability.centersOfGravityMm[other]), y - 14, colors.mutedInk)
    val neutralX = x(stability.neutralPointMm)
    mark(neutralX, y - 24, colors.ink, dash = floatArrayOf(4f, 3f))
    text(t("NP %@", stability.neutralPointMm.text()), Offset(min(neutralX, size.width - 34), y - 34), Type.caption, colors.ink)
    val centerX = x(centerOfGravityMm)
    mark(centerX, y - 24, colors.mark, 2.0)
    fill(pathOf(listOf(Offset(centerX, foot), Offset(centerX + 14, foot + 24), Offset(centerX - 14, foot + 24)), isClosed = true), colors.mark)
}

class ValueRow(val cells: List<String>, val isSelected: Boolean = false, val isUncertain: Boolean = false)

/** Numbers in columns. It scrolls sideways where the screen is too narrow. */
@Composable
fun ValueTable(heads: List<String>, rows: List<ValueRow>) {
    Row(Modifier.horizontalScroll(rememberScrollState()).padding(vertical = 4.dp)) {
        heads.forEachIndexed { column, head ->
            Column(Modifier.width(IntrinsicSize.Max), horizontalAlignment = Alignment.End) {
                Cell { Text(head, color = palette.muted, style = Type.caption, maxLines = 1) }
                for (row in rows) {
                    Separator()
                    Cell(Modifier.background(if (row.isSelected) palette.selected else Color.Transparent)) {
                        Text(
                            row.cells[column],
                            color = if (row.isUncertain) palette.muted else palette.text,
                            fontWeight = if (row.isSelected) FontWeight.SemiBold else null,
                            style = Type.body.copy(fontFeatureSettings = "tnum"),
                            maxLines = 1,
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun Cell(modifier: Modifier = Modifier, content: @Composable () -> Unit) =
    Box(modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 5.dp), Alignment.CenterEnd) { content() }
