package ch.idev.liftoff

import androidx.compose.foundation.Canvas
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFontFamilyResolver
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection

/** A drawing whose units are dp, for lines, places and texts. */
@Composable
fun PointCanvas(modifier: Modifier = Modifier, draw: PointScope.() -> Unit) {
    val density = LocalDensity.current
    val fonts = LocalFontFamilyResolver.current
    val measurer = remember(density.fontScale, fonts) { TextMeasurer(fonts, Density(1f, density.fontScale), LayoutDirection.Ltr) }
    val colors = palette
    Canvas(modifier) {
        val scale = this.density
        withTransform({ scale(scale, scale, Offset.Zero) }) {
            PointScope(this, Size(size.width / scale, size.height / scale), colors, measurer).draw()
        }
    }
}

class PointScope(val scope: DrawScope, val size: Size, val colors: Palette, private val measurer: TextMeasurer) {
    fun line(from: Offset, to: Offset, color: Color, width: Double = 1.0, dash: FloatArray? = null) =
        scope.drawLine(color, from, to, width.toFloat(), pathEffect = dash?.let { PathEffect.dashPathEffect(it) })

    fun stroke(path: Path, color: Color, width: Double = 1.0, dash: FloatArray? = null) =
        scope.drawPath(path, color, style = Stroke(width.toFloat(), pathEffect = dash?.let { PathEffect.dashPathEffect(it) }))

    fun fill(path: Path, color: Color) = scope.drawPath(path, color)

    /** `anchor` is the part of the text that lies at the place, from 0 to 1 in both directions. */
    fun text(text: String, at: Offset, style: TextStyle, color: Color, anchor: Offset = Offset(0.5f, 0.5f), background: Color? = null, degrees: Float = 0f) {
        val measured = measurer.measure(text, style.copy(color = color), softWrap = false)
        val size = Size(measured.size.width.toFloat(), measured.size.height.toFloat())
        val corner = Offset(at.x - size.width * anchor.x, at.y - size.height * anchor.y)
        scope.withTransform({ rotate(degrees, at) }) {
            if (background != null) drawRect(background, corner - Offset(3f, 0f), Size(size.width + 6, size.height))
            drawText(measured, topLeft = corner)
        }
    }

    fun width(text: String, style: TextStyle): Float = measurer.measure(text, style, softWrap = false).size.width.toFloat()
}

fun pathOf(points: List<Offset>, isClosed: Boolean = false): Path = Path().apply {
    points.forEachIndexed { index, point -> if (index == 0) moveTo(point.x, point.y) else lineTo(point.x, point.y) }
    if (isClosed) close()
}

fun offset(x: Double, y: Double) = Offset(x.toFloat(), y.toFloat())
