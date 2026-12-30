import Foundation
import Testing

@testable import Liftoff

@MainActor
struct WelcomeTests {
    /// The page answers "shown" after it has drawn.
    private func shown(_ name: WebPage.Name, _ content: WebPage.Content) async -> WebPage {
        let page = WebPage(name)
        await withCheckedContinuation { (shown: CheckedContinuation<Void, Never>) in
            page.onMessage = { if $0 == "shown" { shown.resume() } }
            page.show(content)
        }
        return page
    }

    @Test(.timeLimit(.minutes(1)), arguments: [("", 4), ("import", 0)]) func theWelcomePageHasItsChoices(subject: String, count: Int) async throws {
        let sample = try #require(ModelDocument.samples.first)
        let results = sample.file.resultsForPages(variants: sample.inputs.variants, shown: 0, mode: .modern)
        let page = await shown(.welcome, .init(subject: subject, results: results))
        #expect(try await page.view.evaluateJavaScript("document.querySelectorAll('.choice').length") as? Int == count)
        #expect(try await page.view.evaluateJavaScript("document.querySelector('h1').textContent.length") as? Int ?? 0 > 0)
    }

    @Test(.timeLimit(.minutes(1))) func theLibraryOpensWithoutAModel() async throws {
        let page = WebPage(.airfoils)
        page.onQuestion = { Airfoils.library.answerPage(question: $0, mode: .modern) }
        page.show(.init(results: "null"))
        let count = "document.querySelectorAll('.airfoil-list button').length"
        while try await page.view.evaluateJavaScript(count) as? Int ?? 0 == 0 { try await Task.sleep(for: .milliseconds(100)) }
    }

    @Test(.timeLimit(.minutes(1))) func theAboutPageShowsTheVersionAndTheLicenses() async throws {
        let page = WebPage(.about)
        page.onQuestion = { _ in AboutView.content }
        page.show(.init())
        while try await page.view.evaluateJavaScript("document.querySelectorAll('.card').length") as? Int != 4 { try await Task.sleep(for: .milliseconds(100)) }
        #expect(try await page.view.evaluateJavaScript("document.querySelector('.version').textContent") as? String == AboutView.version)
        let libraries = "document.querySelectorAll('.card')[3].open = true; document.querySelectorAll('.library').length"
        while try await page.view.evaluateJavaScript(libraries) as? Int ?? 0 == 0 { try await Task.sleep(for: .milliseconds(100)) }
    }

    @Test func feedbackKeepsTheBuild() {
        let feedback = Feedback(version: "1.0", system: "iOS 18.2, iPhone")
        #expect(feedback.issueLink(.bug).absoluteString == "https://github.com/lift-off/liftoff-next/issues/new?template=1-bug.yml&version=Liftoff%201.0,%20iOS%2018.2,%20iPhone")
        #expect(feedback.mailLink(subject: "A & B", question: "?").absoluteString.hasPrefix("mailto:liftoff@idev.ch?subject=A%20%26%20B&body=?%0D%0A"))
    }
}

@MainActor
struct TourTests {
    @Test func theTourGoesAlongWithThePage() {
        let tour = Tour()
        tour.start()
        tour.follow(to: .spar)
        #expect(tour.step?.page == .spar)
        tour.follow(to: .reports)
        #expect(tour.step?.target == .button(.reports))
        tour.follow(to: .comparison)
        #expect(tour.step?.page == .reports)
        tour.move(by: Tour.steps.count)
        #expect(tour.index == nil)
    }

    @Test func aRequestCountsOnce() {
        Tour.request()
        #expect(Tour.takeRequest())
        #expect(!Tour.takeRequest())
    }

    @Test(arguments: [
        CGRect(x: 0, y: 700, width: 70, height: 50), CGRect(x: 0, y: 250, width: 390, height: 440), CGRect(x: 10, y: 260, width: 370, height: 40),
    ]) func theCardLeavesTheRingFree(ring: CGRect) {
        let (card, phone) = (CGSize(width: 320, height: 180), CGSize(width: 390, height: 750))
        let shown = CGRect(origin: TourHint.origin(of: card, beside: ring, in: phone), size: card)
        #expect(!shown.intersects(ring))
        #expect(CGRect(origin: .zero, size: phone).contains(shown))
    }
}
