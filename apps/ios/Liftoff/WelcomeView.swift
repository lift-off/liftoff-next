import SwiftUI

/// The page of the first start, and the import from the old Liftoff. Both are as in the desktop app.
struct WelcomeView: View {
    let startsWithImport: Bool
    /// The model for a tour.
    let choose: (ModelDocument) -> Void

    @AppStorage(CalculationMode.classicKey) private var isClassicMode = false
    @Environment(\.dismiss) private var dismiss
    @State private var page = WebPage(.welcome)
    @State private var picker = FilePicker()
    @State private var oldLiftoff = OldLiftoffImport(airfoils: .library, targetFolder: (Storage.shared.folder?.url ?? .documentsDirectory).path(percentEncoded: false))
    /// Stays accessible until the user has chosen what to copy.
    @State private var folder: URL?

    private static let picture = (ModelDocument.samples.first { $0.inputs.name.hasPrefix("Nimbus") } ?? ModelDocument.new()).pictureJSON

    var body: some View {
        WebPageView(page: page, content: .init(calculationMode: .init(isClassic: isClassicMode), subject: startsWithImport ? "import" : "", results: Self.picture))
            .background(Color(.row))
            .ignoresSafeArea(edges: .bottom)
            .filePicker(picker)
            .presentationSizing(.page)
            .onAppear {
                page.onMessage = receive
                page.onQuestion = answer
            }
            .onDisappear { folder?.stopAccessingSecurityScopedResource() }
    }

    private func receive(_ message: String) {
        switch message {
        case "create": choose(.new())
        case "sample": choose(.quasar)
        case "finish": dismiss()
        default: break
        }
    }

    private func answer(_ json: String) async -> String {
        guard let question = PageQuestion(json) else { return PageQuestion.canceled }
        guard question.command == "choose_old_liftoff" else { return await Self.answer(oldLiftoff, json) }
        guard let chosen = await picker.pick(isFolder: true).first else { return PageQuestion.canceled }
        folder?.stopAccessingSecurityScopedResource()
        folder = chosen.startAccessingSecurityScopedResource() ? chosen : nil
        return await Self.answer(oldLiftoff, question.json(with: [chosen]))
    }

    /// Not on the main thread, because the old Liftoff has thousands of airfoils.
    @concurrent private static func answer(_ oldLiftoff: OldLiftoffImport, _ question: String) async -> String {
        oldLiftoff.answer(question: question)
    }
}

private extension ModelDocument {
    static var quasar: ModelDocument { samples.first { $0.inputs.name.hasPrefix("Quasar") } ?? .new() }

    var pictureJSON: String { file.resultsForPages(variants: inputs.variants, shown: 0, mode: .modern) }
}
