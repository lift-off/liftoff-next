import Foundation
import PDFKit
import Testing

@testable import Liftoff

@MainActor
struct ReportTests {
    private let sample: ModelDocument

    init() throws {
        sample = try #require(ModelDocument.samples.last)
    }

    @Test(.timeLimit(.minutes(1)), arguments: [(Report.design, 1), (.plan, 1), (.all, 7)])
    func reportFitsOnItsSheets(report: Report, minPages: Int) async throws {
        let page = WebPage(.reports)
        await withCheckedContinuation { done in
            var isDone = false
            page.onMessage = { message in
                guard message == "shown", !isDone else { return }
                isDone = true
                done.resume()
            }
            let results = sample.file.resultsForPages(variants: sample.inputs.variants, shown: 0, mode: .modern)
            page.show(.init(modelName: "Test", subject: report.rawValue, results: results))
        }
        let data = page.pdf()
        try data.write(to: .temporaryDirectory.appending(path: "report-\(report.rawValue).pdf"))
        let pdf = try #require(PDFDocument(data: data))
        if report == .all { #expect(pdf.pageCount >= minPages) } else { #expect(pdf.pageCount == minPages) }
        let first = try #require(pdf.page(at: 0))
        #expect(abs(first.bounds(for: .mediaBox).width - 595.3) < 1)
        #expect(first.string?.contains("Test") == true)
        for index in 0..<pdf.pageCount { #expect(pdf.page(at: index)?.string?.isEmpty == false) }
    }

    @Test func fullSizePlanIsAFile() throws {
        for (format, start) in [(PlanFormat.page, "%PDF"), (.sheets, "%PDF"), (.airfoilTemplates, "%PDF"), (.dxf, "")] {
            let content = try sample.file.fullSizePlan(variant: sample.inputs.variants[0], format: format, sheetingMm: 1.5, language: .german, modelName: "Test")
            #expect(content.count > 1000)
            #expect(content.starts(with: Data(start.utf8)))
        }
        #expect(throws: PlanError.SheetingTooThick) {
            try sample.file.fullSizePlan(variant: sample.inputs.variants[0], format: .dxf, sheetingMm: 20, language: .english, modelName: "Test")
        }
    }
}
