import SwiftUI

/// The variants of the model side by side.
struct ComparisonView: View {
    let model: ModelContext

    @State private var page = WebPage(.comparison)
    @State private var results: String?

    var body: some View {
        ZStack {
            Color(.row)
            if let results {
                WebPageView(page: page, content: .init(modelName: model.inputs.name, calculationMode: model.mode, results: results))
            } else {
                ProgressView()
            }
        }
        .onAppear { page.onMessage = { if $0 == "editVariants" { model.editVariants() } } }
        .task(id: model.pageQuestion) { results = await model.resultsForPages() }
    }
}

struct HelpView: View {
    /// A page of the help, with the anchor of a heading if needed.
    let subject: String

    @State private var page = WebPage(.help)

    var body: some View {
        WebPageView(page: page, content: .init(subject: subject)).background(Color(.row))
    }
}

extension ModelContext {
    struct PageQuestion: Equatable {
        let variants: [Variant]
        let shown: String
        let mode: CalculationMode
    }

    /// The results for the pages depend on this.
    var pageQuestion: PageQuestion { .init(variants: inputs.variants, shown: variant.id, mode: mode) }

    @MainActor
    func resultsForPages() async -> String {
        await Self.results(file, pageQuestion)
    }

    nonisolated private static func results(_ file: OpenModel, _ question: PageQuestion) async -> String {
        let shown = question.variants.firstIndex { $0.id == question.shown } ?? 0
        return file.resultsForPages(variants: question.variants, shown: UInt32(shown), mode: question.mode)
    }
}
