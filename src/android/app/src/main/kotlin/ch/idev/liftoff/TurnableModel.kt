package ch.idev.liftoff

import android.animation.ValueAnimator
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.calculatePan
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableDoubleStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Paint
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChanged
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import ch.idev.liftoff.core.Solid
import kotlin.math.min

/** False if the user turned the animations of the system off. */
val isMotionAllowed: Boolean get() = ValueAnimator.areAnimatorsEnabled()

/** The model in 3D. It begins as a plan from above and rises from the paper. Fingers turn and enlarge it. */
@Composable
fun TurnableModel(solid: Solid, modifier: Modifier = Modifier, margin: Double = 16.0, hasShadow: Boolean = true, isTurnable: Boolean = true) {
    val motion = remember { ModelMotion() }
    var now by remember { mutableDoubleStateOf(seconds()) }
    var movement by remember { mutableIntStateOf(0) }

    LaunchedEffect(solid) {
        motion.begin(solid, seconds(), isMotionAllowed)
        motion.change(solid, seconds(), isMotionAllowed)
        movement++
    }
    LaunchedEffect(movement) {
        do withFrameNanos { now = seconds() } while (!motion.isResting(now))
    }
    val description = "${t("Model in 3D")}. ${t("Fuselage, vertical tail and dihedral of the wing are assumed. The calculation does not use them.")}"
    PointCanvas(
        modifier
            .then(if (!isTurnable) Modifier else Modifier
                .pointerInput(motion) { turn(motion) { movement++ } }
                .pointerInput(motion) {
                    detectTapGestures(onDoubleTap = {
                        motion.goHome(seconds(), isMotionAllowed)
                        movement++
                    })
                })
            .semantics { contentDescription = description },
    ) {
        draw(motion.pose(now), margin, hasShadow)
    }
}

private fun seconds(): Double = System.nanoTime() / 1e9

private suspend fun PointerInputScope.turn(motion: ModelMotion, onMove: () -> Unit) = awaitEachGesture {
    awaitFirstDown(requireUnconsumed = false)
    val speed = VelocityTracker()
    var isHeld = false
    var fingers = 1
    while (true) {
        val event = awaitPointerEvent()
        val pressed = event.changes.filter { it.pressed }
        if (pressed.isEmpty()) break
        // The middle of the fingers jumps when one comes or goes.
        if (pressed.size != fingers) speed.resetTracking()
        fingers = pressed.size
        val way = event.calculatePan()
        if (!isHeld && way.getDistance() > 0) {
            isHeld = true
            motion.hold(seconds())
        }
        if (isHeld) {
            motion.turn(way.x.toDp().value.toDouble(), way.y.toDp().value.toDouble())
            motion.enlarge(event.calculateZoom().toDouble())
            speed.addPosition(pressed[0].uptimeMillis, pressed[0].position)
            onMove()
        }
        event.changes.forEach { if (it.positionChanged()) it.consume() }
    }
    if (isHeld) {
        val velocity = speed.calculateVelocity()
        val factor = if (isMotionAllowed && fingers == 1) 1 / density else 0f
        motion.release((velocity.x * factor).toDouble(), (velocity.y * factor).toDouble(), seconds())
        onMove()
    }
}

private fun PointScope.draw(pose: ModelMotion.Pose, margin: Double, hasShadow: Boolean) {
    val solid = pose.solid ?: return
    val drawing = ModelDrawing(solid, pose.camera)
    val bounds = drawing.bounds
    val halfSpanMm = solid.parts.maxOf { part -> part.faces.maxOf { face -> face.corners.maxOf { it.rightMm } } }
    // The wingspan sets the size, so that the model does not grow and shrink while it turns.
    val scale = min((size.width - 2 * margin) / (2 * halfSpanMm), (size.height - 2 * margin) / bounds.height) * pose.zoom
    if (scale <= 0 || !scale.isFinite()) return
    val placement = Placement(bounds.center, Offset(size.width / 2, size.height / 2), scale)
    if (pose.solidity > 0) {
        if (hasShadow) drawing.drawShadow(this, placement, 0.22 * pose.solidity)
        layered(pose.solidity) { drawing.draw(this, placement) }
    }
    if (pose.solidity < 1) {
        drawing.drawEdges(this, placement, pose.drawnShare, 1 - pose.solidity)
        if (pose.dimensionOpacity > 0) {
            val corners = Rect(placement.place(bounds.topLeft), placement.place(bounds.bottomRight))
            drawSpan(corners, halfSpanMm, pose.dimensionOpacity.toFloat())
        }
    }
    drawing.drawAxis(this, placement, pose.drawnShare.toFloat())
}

/** Draws everything together with one opacity. */
fun PointScope.layered(opacity: Double, draw: () -> Unit) {
    if (opacity >= 1) return draw()
    val canvas = scope.drawContext.canvas
    canvas.saveLayer(Rect(Offset.Zero, size), Paint().apply { alpha = opacity.toFloat() })
    draw()
    canvas.restore()
}

/** The dimension line of the plan. */
private fun PointScope.drawSpan(frame: Rect, halfSpanMm: Double, opacity: Float) {
    val y = frame.bottom - frame.height * 0.3f
    val color = colors.mutedInk.copy(alpha = opacity)
    line(Offset(frame.left, y), Offset(frame.right, y), color, 0.8)
    for (x in listOf(frame.left, frame.right)) {
        line(Offset(x, y - 6), Offset(x, y + 6), color, 0.8)
        line(Offset(x - 4, y + 4), Offset(x + 4, y - 4), color, 0.8)
    }
    val style = Type.footnote.copy(fontWeight = FontWeight.SemiBold)
    text((2 * halfSpanMm).text(unit = "mm"), Offset(frame.left + frame.width * 0.25f, y - 11), style, colors.ink.copy(alpha = opacity))
}
