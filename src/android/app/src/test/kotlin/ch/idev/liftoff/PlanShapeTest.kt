package ch.idev.liftoff

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import ch.idev.liftoff.core.CalculationMode
import ch.idev.liftoff.core.Solid
import ch.idev.liftoff.core.solidOf
import ch.idev.liftoff.core.withWingspan
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PlanShapeTest {
    init {
        Core
    }

    private val sample = ModelDocument.samples.last()
    private val variant = sample.inputs.variants[0]
    private val shape = PlanShape.of(variant, sample.file.calculate(variant, CalculationMode.MODERN).complete)

    private fun target(part: PlanShape.Part, index: Int) = PlanShape.Target(part, PlanSurface.WING, index)

    @Test
    fun trailingEdgeChangesPositionAndChord() {
        val moved = shape.dragged(target(PlanShape.Part.TRAILING_EDGE, 1), 10.4, -5.0)
        assertEquals((shape.wing[1].positionMm + 10).rounded(), moved.wing[1].positionMm, 0.0)
        assertEquals((shape.wing[1].chordMm - 5).rounded(), moved.wing[1].chordMm, 0.0)
        assertEquals(shape.wing[1].sweepOffsetMm, moved.wing[1].sweepOffsetMm)
    }

    @Test
    fun breakCannotPassItsNeighbor() {
        val moved = shape.dragged(target(PlanShape.Part.LEADING_EDGE, 1), 100_000.0, 0.0)
        assertTrue(moved.wing[1].positionMm < moved.wing[2].positionMm)
    }

    @Test
    fun draggedWingLeavesASuggestedTailAlone() {
        val moved = shape.dragged(target(PlanShape.Part.TRAILING_EDGE, 0), 0.0, 8.0)
        assertNull(moved.appliedTo(variant.copy(horizontalTail = null), PlanSurface.WING).horizontalTail)
    }

    @Test
    fun handleUnderTheFingerIsFound() {
        val placement = PlanPlacement.fitting(shape, Size(800f, 500f))
        val tip = shape.wing.size - 1
        val point = placement.point(shape.wing[tip].positionMm, shape.wing[tip].frontMm)
        assertEquals(target(PlanShape.Part.LEADING_EDGE, tip), placement.target(point + Offset(3f, -3f), shape))
        assertNull(placement.target(Offset(point.x, 499f), shape))
    }

    @Test
    fun insertedBreakKeepsTheOutline() {
        val (root, next) = shape.wing
        val changed = shape.withBreak(PlanSurface.WING, (root.positionMm + next.positionMm) / 2)
        assertEquals(shape.wing.size + 1, changed.wing.size)
        assertEquals((root.chordMm + next.chordMm) / 2, changed.wing[1].chordMm, 0.0)
    }

    @Test
    fun aShapeInBetweenLiesInTheMiddle() {
        fun solid(wingspanMm: Double): Solid {
            val document = ModelDocument.new()
            return solidOf(document.file.calculate(withWingspan(document.inputs.variants[0], wingspanMm), CalculationMode.MODERN).complete)
        }
        val middle = solid(2000.0).moved(solid(3000.0), 0.5)!!
        assertEquals(1250.0, middle.parts.flatMap { it.faces }.flatMap { it.corners }.maxOf { it.rightMm }, 0.5)
    }
}
