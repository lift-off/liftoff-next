package ch.idev.liftoff

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableDoubleStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.RovingBuild
import ch.idev.liftoff.core.Spar
import ch.idev.liftoff.core.SparConstruction
import ch.idev.liftoff.core.SparStation
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min

/** The spar. */
@Composable
fun SparPage(model: ModelEditor) {
    /** The station that the user looks at. */
    var positionMm by remember { mutableDoubleStateOf(0.0) }
    var isBuilding by remember { mutableStateOf(false) }
    val spar = model.result.spar
    DrawingAndValues(
        drawing = { modifier -> PlanDrawing(model, PlanContent.Spar(positionMm), modifier) },
        values = { modifier ->
            Cards(modifier) {
                val station = spar?.station(positionMm)
                if (spar != null && station != null) {
                    StationChart(spar, station, model.variant.sparConstruction == SparConstruction.CARBON) { positionMm = it }
                    spar.rovingBuild?.let { BuildButton(it) { isBuilding = true } }
                    CutCard(station)
                } else {
                    model.result.sparProblem?.let { ProblemRow(it.text) }
                }
                LoadCard(model)
                WidthCard(model)
                StrengthNote()
            }
        },
    )
    val build = spar?.rovingBuild
    if (isBuilding && build != null) SparBuildSheet(model, spar.stations, build) { isBuilding = false }
}

@Composable
private fun BuildButton(build: RovingBuild, open: () -> Unit) {
    CardSection(below = {
        WideButton(t("Build the spar"), isPrimary = true, onClick = open)
        if (build.isChanged) {
            Note(t("The model has changed. The spar needs other rovings."), color = palette.problem)
        } else if (build.laidInAllCaps > 0) {
            Note(t("%lld of %lld", build.laidInAllCaps, build.caps.size * build.countPerCap.toInt()))
        } else {
            Note(t("Rovings to cut and a list to check off"))
        }
    })
}

@Composable
private fun StationChart(spar: Spar, selected: SparStation, isCarbon: Boolean, onTouch: (Double) -> Unit) {
    fun amount(station: SparStation) = if (isCarbon) station.rovingCount.toDouble() else station.sparCapHeightMm
    CardSection(footer = t("Calculated with %@ N of lift, spread evenly over the wingspan, and 1.6 mm sheeting.", spar.maxLiftN.text())) {
        row {
            Column(Modifier.padding(vertical = 4.dp), Arrangement.spacedBy(8.dp)) {
                TermLabel(
                    Term.ROVINGS,
                    name = if (isCarbon) t("Rovings per cap, every 100 mm from the center") else t("Height of the pine caps in mm, every 100 mm from the center"),
                    style = Type.body.copy(fontWeight = FontWeight.SemiBold),
                )
                Chart(-50.0..spar.stations.last().positionMm + 50, spar.stations.maxOf(::amount), "mm", onTouch) {
                    for (station in spar.stations) {
                        val left = x(station.positionMm - 35)
                        val top = y(amount(station))
                        val isSelected = station == selected
                        scope.scope.drawRect(if (isSelected) scope.colors.mark else scope.colors.accent, Offset(left, top), Size(x(station.positionMm + 35) - left, y(0.0) - top))
                        if (isSelected) {
                            val style = Type.caption.copy(fontWeight = FontWeight.Bold)
                            scope.text(amount(station).text(if (isCarbon) 0 else 1), Offset(x(station.positionMm), top - 8), style, scope.colors.text)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun CutCard(station: SparStation) {
    CardSection(t("Cut at %@ mm", station.positionMm.text())) {
        row { CrossSection(station, null, Modifier.fillMaxWidth().height(110.dp)) }
        row { ResultRow(Term.SPAR_WIDTH, station.sparWidthMm.text(1, "mm")) }
        row { ResultRow(Term.SPAR_CAP, station.sparCapHeightMm.text(2, "mm")) }
        row { ResultRow(Term.SHEAR_WEB, station.shearWebHeightMm.text(1, "mm")) }
        row { ResultRow(Term.SHEAR_WEB_THICKNESS, station.shearWebThicknessMm.text(2, "mm")) }
        row { ResultRow(Term.BENDING_MOMENT, station.bendingMomentNm.text(1, "Nm")) }
        row { ResultRow(Term.SHEAR_FORCE, station.shearForceN.text(unit = "N")) }
        row { ResultRow(Term.CORE_SHEAR_CAPACITY, station.coreShearCapacityN.text(unit = "N")) }
    }
}

@Composable
private fun WidthCard(model: ModelEditor) {
    val sections = model.variant.wing.sections
    CardSection(t("Spar width")) {
        sections.forEachIndexed { index, section ->
            row {
                NumberRow(Term.SPAR_WIDTH, section.sparWidthMm, Limits.sparWidthMm, name = sectionName(index, sections.size), unit = "mm", decimals = 1) {
                    model.variant = model.variant.withSection(index) { copy(sparWidthMm = it) }
                }
            }
        }
    }
}

/** The load that the spar and the wing joiner must carry. */
@Composable
fun LoadCard(model: ModelEditor) {
    val variant = model.variant
    val liftCoefficient = variant.spar?.maxLiftCoefficient ?: Usual.SPAR_LIFT_COEFFICIENT
    val speedMPerS = variant.spar?.maxSpeedMPerS ?: Usual.SPAR_SPEED_M_PER_S
    var isOpen by remember { mutableStateOf(false) }
    val loads = LoadCase.all(variant.sparConstruction)
    val present = loads.firstOrNull { it.speedMPerS == speedMPerS && it.liftCoefficient == liftCoefficient }
    CardSection(t("Load")) {
        row {
            ChoiceRow(t("Material"), variant.sparConstruction, listOf(Choice(SparConstruction.CARBON, t("Carbon")), Choice(SparConstruction.PINE, t("Pine")))) {
                model.variant = model.variant.withSpar { copy(construction = it) }
            }
        }
        row {
            Box {
                OpenRow(t("Usual loads"), present?.label ?: t("own")) { isOpen = true }
                ChoiceMenu(isOpen, present, loads.map { Choice(it, "${it.label}: ${it.speedMPerS.text()} m/s") }, { isOpen = false }) { load ->
                    if (load != null) model.variant = model.variant.withSpar { copy(maxLiftCoefficient = load.liftCoefficient, maxSpeedMPerS = load.speedMPerS) }
                }
            }
        }
        row {
            NumberRow(Term.SPAR_LIFT_COEFFICIENT, liftCoefficient, Limits.sparLiftCoefficient, step = 0.1, decimals = 2) {
                model.variant = model.variant.withSpar { copy(maxLiftCoefficient = it) }
            }
        }
        row {
            NumberRow(Term.SPAR_SPEED, speedMPerS, Limits.sparSpeedMPerS, unit = "m/s", step = 5.0, decimals = 1) {
                model.variant = model.variant.withSpar { copy(maxSpeedMPerS = it) }
            }
        }
    }
}

@Composable
fun StrengthNote() =
    Note(t("The calculation follows the proven formulas of the classic Liftoff. A safety margin is not included. Liftoff calculates, but how strong the model is in the end depends a lot on how carefully you build and which material you use. So plan a reserve."))

/** The nearest one that Liftoff calculated. */
fun Spar.station(positionMm: Double): SparStation? = stations.minByOrNull { abs(it.positionMm - positionMm) }

class Rod(val widthMm: Double, val heightMm: Double, val isRound: Boolean)

/** Spar caps, web and the joiner between them, to scale. */
@Composable
fun CrossSection(station: SparStation, rod: Rod?, modifier: Modifier) = PointCanvas(modifier) {
    val width = station.sparWidthMm
    val cap = station.sparCapHeightMm
    val web = station.shearWebHeightMm
    val height = web + 2 * cap
    val scale = min(size.width / max(width, rod?.widthMm ?: 0.0), size.height / max(height, rod?.heightMm ?: 0.0)) * 0.95
    fun corner(boxWidth: Double, top: Double) = offset(size.width / 2 - boxWidth / 2 * scale, size.height / 2 + top * scale)
    fun box(boxWidth: Double, boxHeight: Double) = Size((boxWidth * scale).toFloat(), (boxHeight * scale).toFloat())
    scope.drawRect(colors.surface, corner(width, -web / 2), box(width, web))
    scope.drawRect(colors.mutedInk, corner(width, -height / 2), box(width, cap))
    scope.drawRect(colors.mutedInk, corner(width, web / 2), box(width, cap))
    if (rod == null) return@PointCanvas
    val place = corner(rod.widthMm, -rod.heightMm / 2)
    val rodSize = box(rod.widthMm, rod.heightMm)
    if (rod.isRound) scope.drawOval(colors.mark, place, rodSize) else scope.drawRect(colors.mark, place, rodSize)
}
