package ch.idev.liftoff

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableDoubleStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.FlightPoint
import ch.idev.liftoff.core.Solid
import ch.idev.liftoff.core.TestFlightResult
import org.json.JSONObject
import kotlin.math.PI
import kotlin.math.max
import kotlin.math.min

/** Nobody wants to wait for a real glide. */
private const val SPEED_UP = 2.0
private const val GHOST_EVERY_S = 3.0

/** Nearly from the side, so that the wing stays visible. */
private val flightCamera = Camera(turn = PI / 2 - 0.3, tilt = 0.22)
private val fittingDash = floatArrayOf(6f, 5f)

/**
 * The flight from the side. The model flies along its path.
 *
 * `crashedModel` is from `resultsForPages`, after a crash. Every new `flightNumber` starts the flight again.
 */
@Composable
fun FlightDrawing(solid: Solid, centerOfGravityMm: Double, result: TestFlightResult?, crashedModel: String?, flightNumber: Int, modifier: Modifier = Modifier) {
    val points = result?.flight?.points.orEmpty()
    val glider = remember(solid) { ModelDrawing(solid, flightCamera) }
    var timeS by remember { mutableDoubleStateOf(Double.MAX_VALUE) }
    /** A new flight starts a moment after its number changed. */
    var landedFlight by remember { mutableIntStateOf(0) }
    /** The page then shows the model, too. */
    var isCrashShown by remember { mutableStateOf(false) }
    val hasLanded = landedFlight == flightNumber

    LaunchedEffect(flightNumber) {
        isCrashShown = false
        val lastS = points.lastOrNull()?.timeS
        if (lastS != null && isMotionAllowed) {
            timeS = 0.0
            val begin = withFrameNanos { it }
            while (timeS < lastS) withFrameNanos { timeS = (it - begin) / 1e9 * SPEED_UP }
        }
        timeS = Double.MAX_VALUE
        landedFlight = flightNumber
    }
    val fitting = result?.fitting?.takeIf { it.decalageDegrees != result.flight?.decalageDegrees }
    val description = listOfNotNull(t("Test flight from the side"), result?.flight?.verdict?.label).joinToString(". ")

    BoxWithConstraints(modifier.background(palette.paper).clipToBounds().semantics { contentDescription = description }) {
        val scale = FlightScale(Size(maxWidth.value, maxHeight.value), points + fitting?.points.orEmpty())
        PointCanvas(Modifier.fillMaxSize()) {
            drawGround(scale)
            fitting?.let { stroke(pathOf(scale.points(it.points)), colors.mutedInk, 1.4, fittingDash) }
            if (points.isEmpty()) return@PointCanvas
            stroke(pathOf(scale.points(points)), colors.ink, 1.8)
            for ((from, to) in points.zipWithNext()) {
                if (from.isStalled || to.isStalled) line(scale.point(from), scale.point(to), colors.mark, 3.0)
            }
            var next = points.first().timeS
            for (point in points) {
                if (point.timeS < next) continue
                draw(glider, point, centerOfGravityMm, scale, 0.22)
                next += GHOST_EVERY_S
            }
            if (!isCrashShown) draw(glider, points.position(timeS), centerOfGravityMm, scale, 1.0)
        }
        if (crashedModel != null && hasLanded) {
            val landing = landing(flightNumber, points.last().distanceM, scale)
            WebPageView(WebPage.CRASH, PageContent(subject = landing, results = crashedModel), Modifier.fillMaxSize(), isTouchable = false) {
                if (it == "crash") isCrashShown = true
            }
        }
        Column(Modifier.align(Alignment.TopEnd).padding(8.dp), Arrangement.spacedBy(2.dp), Alignment.End) {
            fitting?.let { LegendRow(t("with fitting decalage %@", it.decalageDegrees.text(1, "°")), palette.mutedInk, 1.4, fittingDash) }
            if (points.any { it.isStalled }) LegendRow(t("stalled"), palette.mark, 3.0, null)
        }
    }
}

/** The same as `Landing` in `crashpage.ts`. */
private fun landing(flight: Int, distanceM: Double, scale: FlightScale): String {
    val place = scale.point(distanceM, 0.0)
    return JSONObject()
        .put("flight", flight)
        .put("x", place.x.toDouble())
        .put("groundY", place.y.toDouble())
        .put("startX", scale.point(0.0, 0.0).x.toDouble())
        .put("distanceM", distanceM)
        .put("gliderLength", scale.gliderLength)
        .toString()
}

@Composable
private fun LegendRow(name: String, color: Color, width: Double, dash: FloatArray?) {
    Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(name, color = palette.ink, style = Type.caption)
        PointCanvas(Modifier.width(28.dp).height(4.dp)) { line(Offset(0f, 2f), Offset(28f, 2f), color, width, dash) }
    }
}

private fun PointScope.drawGround(scale: FlightScale) {
    val ground = scale.point(0.0, 0.0).y
    for (isMajor in listOf(false, true)) {
        val color = if (isMajor) colors.grid else colors.gridMinor
        for (step in -20..80) {
            if ((step % 5 == 0) != isMajor) continue
            val x = scale.point(5.0 * step, 0.0).x
            val y = scale.point(0.0, 5.0 * step).y
            line(Offset(x, 0f), Offset(x, ground), color)
            if (step > 0) line(Offset(0f, y), Offset(size.width, y), color)
        }
    }
    for (meters in 10..40 step 10) {
        text(meters.toDouble().text(unit = "m"), Offset(6f, scale.point(0.0, meters.toDouble()).y - 7), Type.small, colors.mutedInk, Offset(0f, 0.5f))
    }
    for (meters in 0..150 step 50) {
        text(meters.toDouble().text(unit = "m"), Offset(scale.point(meters.toDouble(), 0.0).x, ground + 11), Type.small, colors.mutedInk)
    }
    line(Offset(0f, ground), Offset(size.width, ground), colors.ink, 1.6)
}

/** The center of gravity follows the path. */
private fun PointScope.draw(glider: ModelDrawing, at: FlightPoint, centerOfGravityMm: Double, scale: FlightScale, opacity: Double) {
    val placement = Placement(glider.point(centerOfGravityMm), scale.point(at), scale.gliderLength / glider.bounds.width, -at.pitchDegrees)
    layered(opacity) { glider.draw(this, placement) }
}

/** Where the model is at a time. The list must not be empty. */
fun List<FlightPoint>.position(timeS: Double): FlightPoint {
    val next = indexOfFirst { it.timeS > timeS }
    if (next < 0) return last()
    if (next == 0) return first()
    val from = this[next - 1]
    val to = this[next]
    val share = (timeS - from.timeS) / (to.timeS - from.timeS)
    fun mix(value: (FlightPoint) -> Double) = value(from) + (value(to) - value(from)) * share
    return FlightPoint(timeS, mix { it.distanceM }, mix { it.heightM }, mix { it.pitchDegrees }, from.isStalled)
}

/** The same scale for both axes. It shows at least the usual range and height. */
private class FlightScale(size: Size, points: List<FlightPoint>) {
    val gliderLength: Double = (size.width * 0.12).coerceIn(44.0, 92.0)
    private val pointsPerM: Double
    private val originX: Double
    private val originY: Double

    init {
        val left = gliderLength / 2 + 14
        val firstM = min(0.0, points.minOfOrNull { it.distanceM } ?: 0.0)
        val highestM = max(USUAL_HEIGHT_M, (points.maxOfOrNull { it.heightM } ?: 0.0) + 2)
        val width = size.width - left - RIGHT
        pointsPerM = max(0.1, min(width / (RANGE_M - firstM), (size.height - TOP - BOTTOM) / highestM))
        val spare = max(0.0, width - (RANGE_M - firstM) * pointsPerM)
        originX = left + spare / 2 - firstM * pointsPerM
        originY = size.height - BOTTOM
    }

    fun point(distanceM: Double, heightM: Double) = offset(originX + distanceM * pointsPerM, originY - heightM * pointsPerM)

    fun point(point: FlightPoint) = point(point.distanceM, point.heightM)

    fun points(points: List<FlightPoint>) = points.map(::point)

    private companion object {
        const val RANGE_M = 170.0
        const val USUAL_HEIGHT_M = 44.0
        const val TOP = 20.0
        const val RIGHT = 16.0
        const val BOTTOM = 24.0
    }
}
