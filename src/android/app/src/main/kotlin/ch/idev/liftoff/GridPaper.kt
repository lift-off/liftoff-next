package ch.idev.liftoff

import androidx.compose.foundation.background
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.unit.dp

/** The grid paper behind a drawing. */
@Composable
fun Modifier.gridPaper(): Modifier {
    val (minor, major) = palette.gridMinor to palette.grid
    return background(palette.paper).drawBehind {
        val step = 14.dp.toPx()
        for (isMajor in listOf(false, true)) {
            val color = if (isMajor) major else minor
            for (index in 0..(size.width / step).toInt()) {
                if ((index % 5 == 0) == isMajor) drawLine(color, Offset(index * step, 0f), Offset(index * step, size.height), 1.dp.toPx())
            }
            for (index in 0..(size.height / step).toInt()) {
                if ((index % 5 == 0) == isMajor) drawLine(color, Offset(0f, index * step), Offset(size.width, index * step), 1.dp.toPx())
            }
        }
    }
}
