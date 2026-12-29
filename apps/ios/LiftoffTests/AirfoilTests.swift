import Foundation
import Testing

@testable import Liftoff

@MainActor
struct AirfoilTests {
    private let sample: ModelDocument

    init() throws {
        sample = try #require(ModelDocument.samples.first)
    }

    private func ask(_ question: String) -> String {
        sample.file.answerAirfoilPage(question: question, variants: sample.inputs.variants, mode: .modern).json
    }

    @Test func theAppShipsAirfoils() throws {
        let answer = ask(#"{"command":"search_airfoils","text":"","thickness":{}}"#)
        let json = try #require(JSONSerialization.jsonObject(with: Data(answer.utf8)) as? [String: [String: Any]])
        #expect(try #require(json["value"]?["total"] as? Int) > 2000)
    }

    @Test(.timeLimit(.minutes(1))) func thePageShowsAirfoils() async throws {
        let page = WebPage(.airfoils)
        page.onQuestion = { ask($0) }
        page.show(.init(modelName: "Test", results: AirfoilPlace.wholeWing(of: sample.inputs.variants[0]).json))
        let count = "document.querySelectorAll('.airfoil-list button').length * document.querySelectorAll('.polar-chart path').length"
        while try await page.view.evaluateJavaScript(count) as? Int ?? 0 == 0 { try await Task.sleep(for: .milliseconds(100)) }
        #expect(try await page.view.evaluateJavaScript("document.querySelector('.airfoil-title h2').textContent") as? String == sample.inputs.variants[0].airfoilNames.first)
    }

    @Test func aMissingAirfoilIsReplacedEverywhere() throws {
        var variant = sample.inputs.variants[0]
        variant.wing.sections[0].airfoil = "Missing"
        let place = AirfoilPlace.missing("Missing", in: variant)
        #expect(place.index == 0 && place.current == nil)
        #expect(variant.replacing(airfoil: "Missing", with: "MH 32").wing.sections[0].airfoil == "MH 32")
    }
}
