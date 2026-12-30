import Foundation
import SceneKit
import Testing

@testable import Liftoff

struct SolidTests {
    private func solid(wingspanMm: Double) -> Solid {
        let document = ModelDocument.new()
        let variant = withWingspan(variant: document.inputs.variants[0], wingspanMm: wingspanMm)
        return solidOf(variant: document.file.calculate(variant: variant, mode: .modern).complete)
    }

    @Test func sceneHasTheRealSizeAndStandsOnTheGround() {
        let bounds = solid(wingspanMm: 3000).scene.rootNode.boundingBox
        #expect(abs(bounds.max.x - bounds.min.x - 3) < 0.001)
        #expect(abs(bounds.min.y) < 0.001)
    }

    @Test func aVTailRisesFromTheFuselageInItsRealSize() throws {
        let document = ModelDocument.new()
        var variant = document.inputs.variants[0]
        variant.tailKind = .v
        let complete = document.file.calculate(variant: variant, mode: .modern).complete
        let tail = try #require(complete.horizontalTail)
        let halfMm = try #require(tail.sections.last).positionMm
        let solid = solidOf(variant: complete)
        let node = try #require(solid.scene.rootNode.childNodes.last)
        let bounds = node.boundingBox
        let risingAngle = (180 - 105) / 2 * Double.pi / 180
        #expect(solid.scene.rootNode.boundingBox.min.y > -0.001)
        #expect(abs(Double(bounds.max.x - bounds.min.x) * 1000 - halfMm * cos(risingAngle)) < 15)
        #expect(abs(Double(bounds.max.y - bounds.min.y) * 1000 - halfMm * sin(risingAngle)) < 15)
    }

    @Test func shapeInBetweenLiesInTheMiddle() throws {
        let middle = try #require(solid(wingspanMm: 2000).moved(to: solid(wingspanMm: 3000), by: 0.5))
        let tipMm = middle.parts.flatMap(\.faces).flatMap(\.corners).map(\.rightMm).max() ?? 0
        #expect(abs(tipMm - 1250) < 0.5)
    }
}
