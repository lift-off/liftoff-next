package ch.idev.liftoff

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.PerformancePoint
import kotlin.math.abs

/** Glide ratio and sink rate over the speed. */
@Composable
fun PerformancePage(model: ModelEditor) {
    var touchedSpeed by remember { mutableStateOf<Double?>(null) }
    val performance = model.result.performance
    Cards(Modifier.fillMaxSize()) {
        if (performance == null || performance.points.isEmpty()) {
            ProblemRow(model.result.problem?.text ?: t("There are no polars for these airfoils."))
            return@Cards
        }
        val points = performance.points
        // The point under the finger, otherwise the one that the model is designed for.
        val selected = points.indices.minBy { index ->
            touchedSpeed?.let { abs(points[index].speedMPerS - it) } ?: abs(points[index].liftCoefficient - (model.variant.design.liftCoefficient ?: 0.0))
        }
        val note = if (points.any { it.isUncertain }) t("Pale rows and dashed lines are uncertain: the airfoil data does not reach that far.") else null
        CardSection(footer = note) {
            row { PerformanceChart(Term.GLIDE_RATIO, points, points[selected], 1, { touchedSpeed = it }) { it.glideRatio } }
            row { PerformanceChart(Term.SINK_RATE, points, points[selected], 2, { touchedSpeed = it }) { it.sinkRateMPerS } }
        }
        CardSection { row { PerformanceTable(points, selected) } }
        CardSection(term = Term.PERFORMANCE_INDEX) {
            row { ResultRow(Term.PERFORMANCE_INDEX, performance.allroundIndex.text(2), t("Allround")) }
            row { ResultRow(Term.PERFORMANCE_INDEX, performance.thermalIndex.text(2), t("Thermal")) }
            row { ResultRow(Term.PERFORMANCE_INDEX, performance.speedIndex.text(2), t("Speed")) }
        }
    }
}

@Composable
private fun PerformanceChart(
    term: Term,
    points: List<PerformancePoint>,
    selected: PerformancePoint,
    decimals: Int,
    onTouch: (Double) -> Unit,
    value: (PerformancePoint) -> Double,
) {
    Column(Modifier.padding(vertical = 4.dp), Arrangement.spacedBy(8.dp)) {
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            TermLabel(term, Modifier.weight(1f), style = Type.body.copy(fontWeight = FontWeight.SemiBold))
            Text(t("%@ at %@ m/s", value(selected).text(decimals), selected.speedMPerS.text(1)), color = palette.muted, style = Type.body.copy(fontFeatureSettings = "tnum"))
        }
        Chart(points.minOf { it.speedMPerS }..points.maxOf { it.speedMPerS }, points.maxOf(value), "m/s", onTouch) {
            fun place(point: PerformancePoint) = Offset(x(point.speedMPerS), y(value(point)))
            for ((from, to) in points.zipWithNext()) {
                val isUncertain = from.isUncertain || to.isUncertain
                scope.line(place(from), place(to), scope.colors.accent.copy(alpha = if (isUncertain) 0.5f else 1f), 2.0, if (isUncertain) floatArrayOf(4f, 4f) else null)
            }
            val place = place(selected)
            scope.line(Offset(place.x, y(0.0)), Offset(place.x, 16f), scope.colors.mark.copy(alpha = 0.4f))
            scope.scope.drawCircle(scope.colors.mark, 4.5f, place)
        }
    }
}

@Composable
private fun PerformanceTable(points: List<PerformancePoint>, selected: Int) = ValueTable(
    heads = listOf(t("CL")) + listOf(Term.SPEED, Term.REYNOLDS, Term.DRAG_COEFFICIENT, Term.GLIDE_RATIO, Term.SINK_RATE, Term.DECALAGE).map { it.label },
    rows = points.mapIndexed { index, point ->
        ValueRow(
            listOf(
                point.liftCoefficient.text(1), point.speedMPerS.text(1), (point.reynolds / 1000).text(), point.dragCoefficient.text(4),
                point.glideRatio.text(1), point.sinkRateMPerS.text(2), point.decalageDegrees.text(1, "°"),
            ),
            isSelected = index == selected,
            isUncertain = point.isUncertain,
        )
    },
)
