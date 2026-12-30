package ch.idev.liftoff

import android.graphics.BlurMaskFilter
import android.graphics.Paint
import android.graphics.PathMeasure
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.asAndroidPath
import androidx.compose.ui.graphics.asComposePath
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import ch.idev.liftoff.core.Corner
import ch.idev.liftoff.core.Solid
import ch.idev.liftoff.core.SolidFace
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.math.sqrt

/** Where the viewer stands. The model turns around its vertical axis and tilts towards the viewer. */
data class Camera(val turn: Double, val tilt: Double) {
    fun moved(to: Camera, share: Double) = Camera(turn + (to.turn - turn) * share, tilt + (to.tilt - tilt) * share)

    companion object {
        val usual = Camera(turn = 2.55, tilt = 0.5)
        val fromAbove = Camera(turn = 0.0, tilt = PI / 2)
    }
}

/** From millimeters to the drawing: moved so that `from` lies at `to`, enlarged and turned. */
class Placement(private val from: Offset, private val to: Offset, val scale: Double, degrees: Double = 0.0) {
    private val across = scale * cos(degrees * PI / 180)
    private val down = scale * sin(degrees * PI / 180)

    fun place(point: Offset): Offset {
        val x = (point.x - from.x).toDouble()
        val y = (point.y - from.y).toDouble()
        return offset(to.x + x * across - y * down, to.y + x * down + y * across)
    }
}

/** The model as shaded faces in millimeters. The leading edge of the wing root is at the origin. */
class ModelDrawing(solid: Solid, private val camera: Camera) {
    private class Vector(val x: Double, val y: Double, val z: Double) {
        val point: Offset get() = offset(x, y)
    }

    private class Face(val corners: List<Offset>, val shade: Int)

    private val parts: List<List<Face>>
    private val shadow: List<List<Offset>>
    private val axis: List<Offset>
    val bounds: Rect

    init {
        val corners = solid.parts.flatMap { part -> part.faces.flatMap { it.corners } }
        val noseMm = corners.minOfOrNull { it.backMm } ?: 0.0
        val endMm = corners.maxOfOrNull { it.backMm } ?: 0.0
        axis = listOf(noseMm * 1.12, endMm - noseMm * 0.12).map(::point)
        parts = solid.parts
            .map { part -> part.faces.map { it to it.corners.map(::turned) } }
            .sortedBy { faces -> faces.sumOf { (_, turned) -> turned.sumOf { it.z } } / faces.sumOf { it.second.size } }
            .map { faces -> faces.mapNotNull { (face, turned) -> face(face, turned) } }
        val depthMm = (corners.maxOfOrNull { it.rightMm } ?: 0.0) * 0.3
        shadow = solid.parts.flatMap { it.faces }.mapNotNull { face ->
            val flat = face.corners.map { turned(Corner(it.rightMm, it.backMm, -depthMm)) }
            // One side is enough. Both together would cancel out.
            if (normal(flat).z > 0) flat.map { it.point } else null
        }
        bounds = boundsOf(parts.flatMap { faces -> faces.flatMap { it.corners } })
    }

    /** As large as fits. */
    fun placement(size: Size, margin: Double): Placement {
        val scale = min((size.width - 2 * margin) / bounds.width, (size.height - 2 * margin) / bounds.height)
        return Placement(bounds.center, Offset(size.width / 2, size.height / 2), scale)
    }

    /** Where a point on the axis of the fuselage appears. */
    fun point(behindRootMm: Double): Offset = turned(Corner(0.0, behindRootMm, 0.0)).point

    fun drawAxis(scope: PointScope, placement: Placement, opacity: Float = 1f) {
        scope.line(placement.place(axis[0]), placement.place(axis[1]), scope.colors.mark.copy(alpha = opacity), dash = floatArrayOf(14f, 5f, 3f, 5f))
    }

    /** The shadow on a table below the model. */
    fun drawShadow(scope: PointScope, placement: Placement, opacity: Double) {
        val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = scope.colors.outline.copy(alpha = opacity.toFloat()).toArgb()
            maskFilter = BlurMaskFilter(7f, BlurMaskFilter.Blur.NORMAL)
        }
        scope.scope.drawContext.canvas.nativeCanvas.drawPath(path(shadow, placement).asAndroidPath(), paint)
    }

    /** All edges as thin lines, of which only the first share is drawn yet. */
    fun drawEdges(scope: PointScope, placement: Placement, share: Double, opacity: Double) {
        for (faces in parts) {
            val edges = path(faces.map { it.corners }, placement)
            scope.stroke(if (share < 1) edges.start(share) else edges, scope.colors.ink.copy(alpha = opacity.toFloat()), 0.7)
        }
    }

    fun draw(scope: PointScope, placement: Placement) {
        val shades = shades(scope.colors)
        val outline = Stroke(2f, join = StrokeJoin.Round)
        // Closes the thin gaps between neighbors.
        val seam = Stroke(0.5f)
        for (faces in parts) {
            scope.scope.drawPath(path(faces.map { it.corners }, placement), scope.colors.outline, style = outline)
            for ((shade, same) in faces.groupBy { it.shade }.toSortedMap()) {
                val path = path(same.map { it.corners }, placement)
                scope.scope.drawPath(path, shades[shade])
                scope.scope.drawPath(path, shades[shade], style = seam)
            }
        }
    }

    private fun path(faces: List<List<Offset>>, placement: Placement) = Path().apply {
        for (corners in faces) {
            corners.forEachIndexed { index, corner ->
                val place = placement.place(corner)
                if (index == 0) moveTo(place.x, place.y) else lineTo(place.x, place.y)
            }
            close()
        }
    }

    /** Only the sides that face the viewer. */
    private fun face(face: SolidFace, turned: List<Vector>): Face? {
        val normal = normal(turned)
        if (normal.z <= 0) return null
        val length = sqrt(normal.x * normal.x + normal.y * normal.y + normal.z * normal.z)
        val lit = (normal.x * light.x + normal.y * light.y + normal.z * light.z) / length
        val brightness = min(1.0, AMBIENT_LIGHT + (1 - AMBIENT_LIGHT) * max(0.0, lit))
        return Face(turned.map { it.point }, (brightness * SHADES).roundToInt() + if (face.isCanopy) SHADES + 1 else 0)
    }

    /** Right, down and towards the eye. */
    private fun turned(corner: Corner): Vector {
        val depth = corner.rightMm * sin(camera.turn) + corner.backMm * cos(camera.turn)
        return Vector(
            corner.rightMm * cos(camera.turn) - corner.backMm * sin(camera.turn),
            depth * sin(camera.tilt) - corner.upMm * cos(camera.tilt),
            depth * cos(camera.tilt) + corner.upMm * sin(camera.tilt),
        )
    }

    /** Newell's method. */
    private fun normal(corners: List<Vector>): Vector {
        var x = 0.0
        var y = 0.0
        var z = 0.0
        corners.forEachIndexed { index, a ->
            val b = corners[(index + 1) % corners.size]
            x += (a.y - b.y) * (a.z + b.z)
            y += (a.z - b.z) * (a.x + b.x)
            z += (a.x - b.x) * (a.y + b.y)
        }
        return Vector(x, y, z)
    }

    companion object {
        private const val AMBIENT_LIGHT = 0.3
        private const val SHADES = 24
        private val light = Vector(-0.45, -0.5, 0.74)

        private val lightShades by lazy { mix(Palette.light) }
        private val darkShades by lazy { mix(Palette.dark) }

        private fun shades(colors: Palette) = if (colors.isDark) darkShades else lightShades

        /** First the shades of the model, then the ones of the canopy. */
        private fun mix(colors: Palette): List<Color> =
            listOf(colors.modelDark to colors.modelLight, colors.canopyDark to colors.canopyLight).flatMap { (dark, light) ->
                (0..SHADES).map { lerp(dark, light, it / SHADES.toFloat()) }
            }
    }
}

fun boundsOf(points: List<Offset>): Rect =
    if (points.isEmpty()) Rect.Zero else Rect(points.minOf { it.x }, points.minOf { it.y }, points.maxOf { it.x }, points.maxOf { it.y })

/** The first share of the lines. */
private fun Path.start(share: Double): Path {
    val measure = PathMeasure(asAndroidPath(), false)
    val lengths = buildList { do add(measure.length) while (measure.nextContour()) }
    var rest = (lengths.sum() * share).toFloat()
    val start = android.graphics.Path()
    measure.setPath(asAndroidPath(), false)
    for (length in lengths) {
        if (rest <= 0) break
        measure.getSegment(0f, min(rest, length), start, true)
        rest -= length
        measure.nextContour()
    }
    return start.asComposePath()
}
