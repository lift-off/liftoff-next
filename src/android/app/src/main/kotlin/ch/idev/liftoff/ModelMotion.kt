package ch.idev.liftoff

import ch.idev.liftoff.core.Corner
import ch.idev.liftoff.core.Solid
import ch.idev.liftoff.core.SolidFace
import ch.idev.liftoff.core.SolidPart
import kotlin.math.PI
import kotlin.math.exp
import kotlin.math.max
import kotlin.math.round

/**
 * How the model moves: the beginning, the fingers, the swing after them and changes of its shape.
 * All times are in seconds.
 */
class ModelMotion {
    data class Pose(
        val solid: Solid?,
        val camera: Camera,
        val zoom: Double,
        /** 0 for lines on paper, 1 for the shaded model. */
        val solidity: Double = 1.0,
        /** How much of the plan is drawn. */
        val drawnShare: Double = 1.0,
        val dimensionOpacity: Double = 0.0,
    )

    private class Move(val start: Double, val seconds: Double) {
        /** Starts and ends softly. */
        fun share(now: Double): Double {
            val linear = ((now - start) / seconds).coerceIn(0.0, 1.0)
            return linear * linear * (3 - 2 * linear)
        }

        fun isOver(now: Double) = now - start >= seconds
    }

    private class Homeward(val move: Move, val camera: Camera, val zoom: Double)

    private class Swing(val start: Double, val turn: Double, val tilt: Double)

    private var solid: Solid? = null
    private var formerSolid: Solid? = null
    private var camera = Camera.usual
    private var zoom = 1.0
    private var plan: Move? = null
    private var rise: Move? = null
    private var reshaping: Move? = null
    private var homeward: Homeward? = null
    private var swing: Swing? = null
    private var isHeld = false

    fun begin(solid: Solid, now: Double, isAnimated: Boolean) {
        if (this.solid != null) return
        this.solid = solid
        if (!isAnimated) return
        plan = Move(now + 0.2, 1.3)
        rise = Move(now + 1.7, 1.5)
    }

    fun change(solid: Solid, now: Double, isAnimated: Boolean) {
        formerSolid = if (isAnimated) shape(now) else null
        this.solid = solid
        reshaping = if (isAnimated) Move(now, 0.45) else null
    }

    fun hold(now: Double) {
        settle(now)
        isHeld = true
    }

    /** By a way of the finger in points. */
    fun turn(across: Double, down: Double) {
        camera = limited(camera.turn - across * RADIANS_PER_POINT, camera.tilt + down * RADIANS_PER_POINT)
    }

    fun enlarge(factor: Double) {
        zoom = (zoom * factor).coerceIn(1.0, 6.0)
    }

    /** With the speed of the finger in points per second. */
    fun release(across: Double, down: Double, now: Double) {
        isHeld = false
        swing = Swing(now, -across * RADIANS_PER_POINT, down * RADIANS_PER_POINT)
    }

    fun goHome(now: Double, isAnimated: Boolean) {
        settle(now)
        val turns = round((camera.turn - Camera.usual.turn) / (2 * PI)) * 2 * PI
        homeward = if (isAnimated) Homeward(Move(now, 0.6), Camera(camera.turn - turns, camera.tilt), zoom) else null
        camera = Camera.usual
        zoom = 1.0
    }

    fun isResting(now: Double): Boolean {
        val isSwinging = swing?.let { now - it.start < 6 * SWING_SECONDS } ?: false
        return !isHeld && !isSwinging && listOfNotNull(plan, rise, reshaping, homeward?.move).all { it.isOver(now) }
    }

    fun pose(now: Double): Pose {
        var pose = Pose(shape(now), camera, zoom)
        swing?.let {
            // The speed fades out exponentially.
            val way = SWING_SECONDS * (1 - exp(-max(0.0, now - it.start) / SWING_SECONDS))
            pose = pose.copy(camera = limited(camera.turn + it.turn * way, camera.tilt + it.tilt * way))
        }
        homeward?.let {
            val share = it.move.share(now)
            pose = pose.copy(camera = it.camera.moved(camera, share), zoom = it.zoom + (zoom - it.zoom) * share)
        }
        val (plan, rise) = Pair(plan ?: return pose, rise ?: return pose)
        val risen = rise.share(now)
        val drawn = plan.share(now)
        return pose.copy(
            camera = Camera.fromAbove.moved(pose.camera, risen),
            solidity = risen,
            drawnShare = drawn,
            dimensionOpacity = max(0.0, drawn * 2 - 1) * max(0.0, 1 - 3 * risen),
        )
    }

    /** Ends all movements where they are. */
    private fun settle(now: Double) {
        val pose = pose(now)
        camera = pose.camera
        zoom = pose.zoom
        plan = null
        rise = null
        homeward = null
        swing = null
    }

    private fun shape(now: Double): Solid? {
        val reshaping = reshaping?.takeUnless { it.isOver(now) } ?: return solid
        return solid?.let { formerSolid?.moved(it, reshaping.share(now)) } ?: solid
    }

    private companion object {
        const val RADIANS_PER_POINT = 0.01
        const val SWING_SECONDS = 0.55

        fun limited(turn: Double, tilt: Double) = Camera(turn, tilt.coerceIn(-0.3, 1.5))
    }
}

/** A shape in between, or nothing if the two are built differently. */
fun Solid.moved(to: Solid, share: Double): Solid? {
    fun mix(from: Double, to: Double) = from + (to - from) * share
    if (parts.map { part -> part.faces.map { it.corners.size } } != to.parts.map { part -> part.faces.map { it.corners.size } }) return null
    val moved = parts.zip(to.parts) { part, other ->
        SolidPart(part.faces.zip(other.faces) { face, next ->
            SolidFace(face.corners.zip(next.corners) { a, b -> Corner(mix(a.rightMm, b.rightMm), mix(a.backMm, b.backMm), mix(a.upMm, b.upMm)) }, next.isCanopy)
        })
    }
    return to.copy(parts = moved)
}
