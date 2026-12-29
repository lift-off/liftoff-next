import SwiftUI

@main
struct LiftoffApp: App {
    var body: some Scene {
        WindowGroup { RootView() }
            .commands { UndoCommands() }
    }
}

/// The list of models or the open model.
private struct RootView: View {
    @State private var shelf = ModelShelf()
    @State private var file: OpenFile?
    @State private var isBusy = false
    @State private var problem: String?
    @AppStorage(Appearance.key) private var appearance = Appearance.automatic
    @Environment(\.scenePhase) private var phase

    var body: some View {
        ZStack {
            if let file {
                OpenModelView(file: file, close: close).transition(.move(edge: .trailing))
            } else {
                StartScreen(shelf: shelf, open: open)
            }
        }
        .animation(.snappy, value: file.map(ObjectIdentifier.init))
        .onChange(of: file == nil, initial: true) { showAppearance() }
        .onChange(of: appearance) { showAppearance() }
        .disabled(isBusy)
        .alert(problem ?? "", isPresented: .init { problem != nil } set: { if !$0 { problem = nil } }) {}
        .onOpenURL { url in Task { await open(.file(url)) } }
        .onChange(of: phase, initial: true) {
            switch phase {
            case .active: Task { await shelf.watch() }
            case .background:
                shelf.stopWatching()
                file?.save()
            default: break
            }
        }
    }

    private func showAppearance() {
        if file == nil { Appearance.showBlueprint() } else { appearance.show() }
    }

    private func open(_ request: OpenRequest) async {
        guard !isBusy else { return }
        isBusy = true
        defer { isBusy = false }
        do {
            // The app can start with a file.
            if Storage.shared.folder == nil { await Storage.shared.find() }
            guard let folder = Storage.shared.folder else { return }
            let next = try await request.file(in: folder)
            await file?.close()
            guard await next.open() else {
                file = nil
                problem = next.problem ?? String(localized: "Liftoff cannot open this file.")
                return
            }
            file = next
        } catch {
            problem = error.localizedDescription
        }
        if file == nil { _ = Tour.takeRequest() }
    }

    private func close() {
        guard let file, !isBusy else { return }
        isBusy = true
        self.file = nil
        Task {
            await file.close()
            await shelf.refresh()
            isBusy = false
        }
    }
}

/// What the user wants to open.
enum OpenRequest {
    case own(URL)
    /// From another app.
    case file(URL)
    case new
    /// The sample itself never changes.
    case sample(ModelDocument)

    @MainActor
    func file(in folder: ModelFolder) async throws -> OpenFile {
        switch self {
        case .own(let url): return OpenFile(url)
        case .new: return try await Self.added(.new(), to: folder, isNew: true)
        case .sample(let sample):
            let url = try await inBackground { try sample.ownCopy(in: folder.url) }
            return OpenFile(url, isNew: true)
        case .file(let url):
            if url.pathExtension.lowercased() == "mdl" {
                let model = try await inBackground { try ModelDocument.imported(from: url) }
                return try await Self.added(model, to: folder, isNew: false)
            }
            // Mail and AirDrop put a copy there.
            let inbox = URL.documentsDirectory.appending(path: "Inbox").resolvingSymlinksInPath()
            guard url.deletingLastPathComponent().resolvingSymlinksInPath() == inbox else { return OpenFile(url) }
            let model = try await inBackground { try ModelDocument(content: Data(contentsOf: url)) }
            let file = try await Self.added(model, named: url.deletingPathExtension().lastPathComponent, to: folder, isNew: false)
            try? FileManager.default.removeItem(at: url)
            return file
        }
    }

    @MainActor
    private static func added(_ model: ModelDocument, named name: String? = nil, to folder: ModelFolder, isNew: Bool) async throws -> OpenFile {
        let url = try await inBackground { try folder.add(model, named: name) }
        return OpenFile(url, isNew: isNew, notes: model.file.notes())
    }
}

/// The open model with the bar of the system above it.
private struct OpenModelView: View {
    let file: OpenFile
    let close: () -> Void

    var body: some View {
        NavigationStack {
            ModelView(document: Binding { file.model } set: { file.change(to: $0) }, notes: file.notes, undoManager: file.undoManager, rename: rename, close: close)
                .navigationTitle(Binding { file.name } set: { rename(to: $0) })
                .navigationBarTitleDisplayMode(.inline)
                .toolbarTitleMenu { RenameButton() }
        }
        .focusedSceneValue(\.modelUndoManager, file.undoManager)
        .alert(file.problem ?? "", isPresented: .init { file.problem != nil } set: { if !$0 { file.forgetProblem() } }) {}
        .onChange(of: file.isGone) { close() }
    }

    private func rename(to name: String) {
        Task { await file.rename(to: name) }
    }
}

extension FocusedValues {
    @Entry var modelUndoManager: UndoManager?
}

private struct UndoCommands: Commands {
    @FocusedValue(\.modelUndoManager) private var undoManager

    var body: some Commands {
        CommandGroup(replacing: .undoRedo) {
            Button("Undo") { undoManager?.undo() }.keyboardShortcut("z").disabled(undoManager == nil)
            Button("Redo") { undoManager?.redo() }.keyboardShortcut("z", modifiers: [.command, .shift]).disabled(undoManager == nil)
        }
    }
}
