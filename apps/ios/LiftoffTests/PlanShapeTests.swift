import CoreGraphics
import Testing

@testable import Liftoff

struct PlanShapeTests {
    private let variant: Variant
    private let shape: PlanShape

    init() throws {
        let sample = try #require(ModelDocument.samples.last)
        variant = sample.inputs.variants[0]
        shape = PlanShape(variant, complete: sample.file.calculate(variant: variant, mode: .modern).complete)
    }

    @Test func trailingEdgeChangesPositionAndChord() {
        let moved = shape.dragged(.init(part: .trailingEdge, surface: .wing, index: 1), spanwiseMm: 10.4, chordwiseMm: -5)
        #expect(moved.wing[1].positionMm == (shape.wing[1].positionMm + 10.4.rounded()).rounded())
        #expect(moved.wing[1].chordMm == (shape.wing[1].chordMm - 5).rounded())
        #expect(moved.wing[1].sweepOffsetMm == shape.wing[1].sweepOffsetMm)
    }

    @Test func breakCannotPassItsNeighbor() {
        let moved = shape.dragged(.init(part: .leadingEdge, surface: .wing, index: 1), spanwiseMm: 100_000, chordwiseMm: 0)
        #expect(moved.wing[1].positionMm < moved.wing[2].positionMm)
    }

    @Test func draggedWingLeavesASuggestedTailAlone() {
        var suggested = variant
        suggested.horizontalTail = nil
        let moved = shape.dragged(.init(part: .trailingEdge, surface: .wing, index: 0), spanwiseMm: 0, chordwiseMm: 8)
        #expect(moved.applied(to: suggested, .wing).horizontalTail == nil)
    }

    @Test func handleUnderTheFingerIsFound() {
        let placement = PlanPlacement(fitting: shape, in: CGSize(width: 800, height: 500))
        let tip = shape.wing.count - 1
        let point = placement.point(shape.wing[tip].positionMm, shape.wing[tip].sweepOffsetMm ?? 0)
        #expect(placement.target(at: CGPoint(x: point.x + 3, y: point.y - 3), in: shape) == .init(part: .leadingEdge, surface: .wing, index: tip))
        #expect(placement.target(at: CGPoint(x: point.x, y: 499), in: shape) == nil)
    }

    @Test func insertedBreakKeepsTheOutline() {
        var changed = shape
        let middleMm = (shape.wing[0].positionMm + shape.wing[1].positionMm) / 2
        changed.insertBreak(in: .wing, atMm: middleMm)
        #expect(changed.wing.count == shape.wing.count + 1)
        #expect(changed.wing[1].chordMm == (shape.wing[0].chordMm + shape.wing[1].chordMm) / 2)
    }
}
