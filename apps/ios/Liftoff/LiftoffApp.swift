import SwiftUI
import UniformTypeIdentifiers

@main
struct LiftoffApp: App {
    var body: some Scene {
        DocumentGroup(newDocument: ModelDocument.new()) { file in
            ModelView(document: file.$document)
        }
        DocumentGroupLaunchScene("Liftoff") {
            LaunchActions()
        } background: {
            LinearGradient(colors: [Color(.surface), Color(.paper)], startPoint: .top, endPoint: .bottom)
        }
    }
}

/// The ways to a new document on the first screen.
private struct LaunchActions: View {
    @State private var isChoosingStart = false
    @State private var isChoosingOldModel = false
    @State private var importProblem: ReadProblem?
    @State private var waiting: CheckedContinuation<ModelDocument?, Never>?

    var body: some View {
        NewDocumentButton("New Model")
        // The first screen has room for two buttons only.
        NewDocumentButton("Sample or Old Model…", for: ModelDocument.self) {
            await chosen { isChoosingStart = true }
        }
        .confirmationDialog("Samples", isPresented: $isChoosingStart, titleVisibility: .visible) {
            ForEach(ModelDocument.samples, id: \.inputs.name) { sample in
                Button(sample.inputs.name) { finish(with: sample) }
            }
            Button("Import from the Old Liftoff…") { isChoosingOldModel = true }
            Button("Cancel", role: .cancel) { finish(with: nil) }
        } message: {
            Text("The samples use JX airfoils by Jochen Guenzel (CC BY-SA 4.0) instead of the original ones.")
        }
        .fileImporter(isPresented: $isChoosingOldModel, allowedContentTypes: [.oldLiftoffModel], allowsMultipleSelection: false) { result in
            finish(with: (try? result.get().first).flatMap(imported))
        } onCancellation: {
            finish(with: nil)
        }
        .alert("Import from the Old Liftoff", isPresented: isProblemShown) {
            Button("OK") {}
        } message: {
            Text(importProblem?.localizedDescription ?? "")
        }
    }

    private var isProblemShown: Binding<Bool> {
        Binding { importProblem != nil } set: { if !$0 { importProblem = nil } }
    }

    private func chosen(open: () -> Void) async -> ModelDocument? {
        finish(with: nil)
        return await withCheckedContinuation { continuation in
            waiting = continuation
            open()
        }
    }

    private func finish(with document: ModelDocument?) {
        waiting?.resume(returning: document)
        waiting = nil
    }

    private func imported(from url: URL) -> ModelDocument? {
        do {
            return try ModelDocument.imported(from: url)
        } catch {
            importProblem = error as? ReadProblem ?? .init(error: .Unreadable)
            return nil
        }
    }
}
