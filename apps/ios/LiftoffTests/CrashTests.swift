import Testing

@testable import Liftoff

@MainActor
struct CrashTests {
    @Test(.timeLimit(.minutes(1))) func everyCrashHasAnotherScene() async throws {
        let sample = try #require(ModelDocument.samples.first)
        let results = sample.file.resultsForPages(variants: sample.inputs.variants, shown: 0, mode: .modern)
        let page = WebPage(.crash)
        var scenes: Set<String> = []
        for flight in 1...14 {
            await withCheckedContinuation { done in
                page.onMessage = { if $0 == "crash" { done.resume() } }
                let landing = Landing(flight: flight, x: 130, groundY: 196, startX: 38, distanceM: 31.4, gliderLength: 48)
                page.show(.init(subject: landing.json, results: results))
            }
            scenes.insert(try #require(try await page.view.evaluateJavaScript("document.querySelector('.crash').innerHTML") as? String))
        }
        #expect(scenes.count == 14)
    }
}
