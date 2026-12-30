package ch.idev.liftoff

import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.ceil
import kotlin.math.floor
import kotlin.math.log10
import kotlin.math.pow

/** The place of the values in a chart, with room for the numbers below and at the right. */
class ChartArea(val scope: PointScope, private val across: Limit, highest: Double) {
    private val steps = steps(0.0, highest, 4)
    private val top = steps.last()
    private val area = area(scope.size)

    fun x(value: Double): Float = (area.width * (value - across.start) / (across.endInclusive - across.start)).toFloat()

    fun y(value: Double): Float = (TOP + area.height * (1 - value / top)).toFloat()

    fun drawGrid(unit: String) {
        val colors = scope.colors
        for (value in steps) {
            scope.line(Offset(0f, y(value)), Offset(area.width, y(value)), colors.border)
            scope.text(value.shortText(2), Offset(area.width + 6, y(value)), Type.small, colors.muted, Offset(0f, 0.5f))
        }
        for (value in steps(across.start, across.endInclusive, 5)) {
            if (value !in across) continue
            scope.line(Offset(x(value), TOP), Offset(x(value), y(0.0)), colors.border)
            scope.text(value.shortText(1), Offset(x(value), y(0.0) + 10), Type.small, colors.muted)
        }
        scope.text(unit, Offset(area.width + 6, y(0.0) + 10), Type.small, colors.muted, Offset(0f, 0.5f))
    }

    companion object {
        private const val TOP = 16f

        fun area(size: Size) = Size(size.width - 36, size.height - TOP - 20)

        /** Round numbers from below the lowest to above the highest value. */
        fun steps(lowest: Double, highest: Double, count: Int): List<Double> {
            val rough = ((highest - lowest) / count).coerceAtLeast(1e-6)
            val power = 10.0.pow(floor(log10(rough)))
            val step = listOf(1.0, 2.0, 5.0, 10.0).first { it * power >= rough * 0.999 } * power
            return (floor(lowest / step).toInt()..ceil(highest / step - 1e-9).toInt()).map { it * step }
        }
    }
}

/** A chart where a tap or a finger that moves sideways selects a value. */
@Composable
fun Chart(across: Limit, highest: Double, unit: String, onTouch: (Double) -> Unit, draw: ChartArea.() -> Unit) {
    val currentAcross by rememberUpdatedState(across)
    val currentTouch by rememberUpdatedState(onTouch)
    fun touch(x: Dp, width: Dp) {
        val share = (x.value / ChartArea.area(Size(width.value, 0f)).width).toDouble().coerceIn(0.0, 1.0)
        currentTouch(currentAcross.start + (currentAcross.endInclusive - currentAcross.start) * share)
    }
    PointCanvas(
        Modifier
            .fillMaxWidth()
            .height(170.dp)
            .pointerInput(Unit) { detectTapGestures { touch(it.x.toDp(), size.width.toDp()) } }
            .pointerInput(Unit) {
                detectHorizontalDragGestures { change, _ ->
                    change.consume()
                    touch(change.position.x.toDp(), size.width.toDp())
                }
            },
    ) {
        ChartArea(this, across, highest).apply {
            drawGrid(unit)
            draw()
        }
    }
}
