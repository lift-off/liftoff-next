package ch.idev.liftoff

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableDoubleStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.JoinerRod
import ch.idev.liftoff.core.JoinerShape
import ch.idev.liftoff.core.Spar
import ch.idev.liftoff.core.SparStation
import kotlin.math.max
import kotlin.math.min

/** The rod that connects the parts of the wing. */
@Composable
fun WingJoinerPage(model: ModelEditor) {
    var positionMm by remember { mutableDoubleStateOf(0.0) }
    DrawingAndValues(
        drawing = { modifier -> PlanDrawing(model, PlanContent.WingJoiner(positionMm), modifier) },
        values = { modifier ->
            Cards(modifier) {
                val spar = model.result.spar
                val station = spar?.station(positionMm)
                if (spar != null && station != null) {
                    JoinerCard(model, spar, station) { positionMm = it }
                } else {
                    model.result.sparProblem?.let { ProblemRow(it.text) }
                }
                LoadCard(model)
                StrengthNote()
            }
        },
    )
}

@Composable
private fun JoinerCard(model: ModelEditor, spar: Spar, station: SparStation, move: (Double) -> Unit) {
    val shape = model.variant.joinerShape
    val lastMm = spar.stations.last().positionMm
    CardSection(term = Term.JOINER) {
        row {
            ChoiceRow(t("Shape"), shape, listOf(Choice(JoinerShape.ROUND, t("Round")), Choice(JoinerShape.RECTANGULAR, t("Rectangular")))) {
                model.variant = model.variant.withJoinerShape(it)
            }
        }
        if (lastMm > 0) {
            row {
                Column {
                    Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp)) {
                        Text(t("Position of the joiner from the center"), Modifier.weight(1f))
                        Text(station.positionMm.text(unit = "mm"), fontWeight = FontWeight.SemiBold)
                    }
                    LiftoffSlider(t("Position of the joiner from the center"), station.positionMm, 0.0..lastMm, change = move)
                }
            }
        }
        row { RodRow(t("Carbon"), station.wingJoiner.carbon, station, shape == JoinerShape.ROUND) }
        row { RodRow(t("Glass"), station.wingJoiner.glass, station, shape == JoinerShape.ROUND) }
        row { RodRow(t("Steel"), station.wingJoiner.steel, station, shape == JoinerShape.ROUND) }
    }
}

@Composable
private fun RodRow(material: String, rod: JoinerRod, station: SparStation, isRound: Boolean) {
    val sizes = station.wingJoiner
    val room = max(0.0, if (isRound) min(sizes.maxWidthMm, sizes.maxHeightMm) else sizes.maxWidthMm).text(1)
    val shown = rod.sizeMm?.let { Rod(it, if (isRound) it else max(0.0, sizes.maxHeightMm), isRound) }
    val size = when {
        shown == null -> "–"
        isRound -> "ø ${shown.widthMm.text(1, "mm")}"
        else -> "${shown.widthMm.text(1)} × ${shown.heightMm.text(1, "mm")}"
    }
    Row(Modifier.semantics(mergeDescendants = true) {}, Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        CrossSection(station, shown, Modifier.size(56.dp))
        Column(Modifier.weight(1f)) {
            Text(material)
            Note(if (rod.fits) t("fits, max. %@ mm", room) else t("too big, max. %@ mm", room), color = if (rod.fits) palette.muted else palette.problem)
        }
        Text(size, fontWeight = FontWeight.Bold)
    }
}
