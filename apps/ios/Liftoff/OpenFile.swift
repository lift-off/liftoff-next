import SwiftUI

/// The open model and its file. The system saves the file by itself and brings changes of other devices.
@MainActor @Observable
final class OpenFile {
    private(set) var model = ModelDocument.new()
    /// The model has the name of its file.
    private(set) var name: String
    /// Another device or app deleted the file.
    fileprivate(set) var isGone = false
    fileprivate(set) var problem: String?
    let undoManager = UndoManager()
    /// What the user should know after an import.
    let notes: [ImportNote]
    /// The content of a file that the app made for the user just now.
    @ObservationIgnored private let fresh: Data?
    @ObservationIgnored private let document: SystemDocument
    @ObservationIgnored private var isAccessing = false

    init(_ url: URL, isNew: Bool = false, notes: [ImportNote] = []) {
        self.notes = notes
        fresh = isNew ? try? Data(contentsOf: url) : nil
        name = url.deletingPathExtension().lastPathComponent
        document = SystemDocument(fileURL: url)
        document.owner = self
        // The document marks itself as changed with every step.
        document.undoManager = undoManager
    }

    var url: URL { document.fileURL }

    /// False if there is a `problem`.
    func open() async -> Bool {
        isAccessing = url.startAccessingSecurityScopedResource()
        let isOpen = await withCheckedContinuation { done in document.open { done.resume(returning: $0) } }
        if !isOpen { stopAccessing() }
        return isOpen
    }

    func save() {
        document.autosave()
    }

    /// Nothing stays of a new model or a sample that the user only looked at.
    func close() async {
        let isUnused = fresh != nil && !undoManager.canUndo
        await withCheckedContinuation { done in document.close { _ in done.resume() } }
        if let fresh, isUnused {
            let file = url
            try? await inBackground { if try ModelFolder.read(file) == fresh { try ModelFolder.delete(file) } }
        }
        stopAccessing()
    }

    private func stopAccessing() {
        if isAccessing { url.stopAccessingSecurityScopedResource() }
        isAccessing = false
    }

    /// One step to undo.
    func change(to new: ModelDocument) {
        let old = model
        if new.file === old.file, new.inputs == old.inputs { return }
        undoManager.registerUndo(withTarget: self) { $0.change(to: old) }
        model = new
        model.inputs.name = name
    }

    func rename(to name: String) async {
        let file = url
        let name = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !name.isEmpty, name != self.name else { return }
        do {
            show(try await inBackground { try ModelFolder.rename(file, to: name) })
            document.updateChangeCount(.done)
        } catch {
            problem = error.localizedDescription
        }
    }

    func forgetProblem() {
        problem = nil
    }

    fileprivate func content(fileName: String) throws -> Data {
        try model.content(fileName: fileName)
    }

    /// Also when another device saved the model. The steps to undo belong to the old state.
    fileprivate func load(_ content: Data) throws {
        model = try ModelDocument(content: content)
        model.inputs.name = name
        undoManager.removeAllActions()
    }

    fileprivate func show(_ url: URL) {
        name = url.deletingPathExtension().lastPathComponent
        model.inputs.name = name
    }
}

private final class SystemDocument: UIDocument {
    weak var owner: OpenFile?

    // The system promises to call the first two on the thread of `open`, which is the main thread.

    override func contents(forType typeName: String) throws -> Any {
        let (owner, fileName) = (owner, fileURL.lastPathComponent)
        // Never replaces the file with nothing.
        guard let owner else { throw CocoaError(.fileWriteUnknown) }
        return try MainActor.assumeIsolated { try owner.content(fileName: fileName) }
    }

    override func load(fromContents contents: Any, ofType typeName: String?) throws {
        let (owner, content) = (owner, contents as? Data ?? Data())
        try MainActor.assumeIsolated { try owner?.load(content) }
    }

    override func handleError(_ error: any Error, userInteractionPermitted: Bool) {
        let (owner, text) = (owner, error.localizedDescription)
        Task { @MainActor in owner?.problem = text }
        super.handleError(error, userInteractionPermitted: false)
    }

    override func presentedItemDidMove(to newURL: URL) {
        super.presentedItemDidMove(to: newURL)
        let owner = owner
        Task { @MainActor in owner?.show(newURL) }
    }

    override func accommodatePresentedItemDeletion(completionHandler: @escaping @Sendable ((any Error)?) -> Void) {
        let owner = owner
        Task { @MainActor in owner?.isGone = true }
        super.accommodatePresentedItemDeletion(completionHandler: completionHandler)
    }
}
