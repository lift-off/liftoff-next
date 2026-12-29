import SwiftUI

/// A model in the list "My Models".
struct OwnModel: Identifiable, Sendable {
    enum State: Sendable {
        case ready(ModelPicture)
        /// Still in the cloud.
        case loading
        /// Damaged or written by a newer Liftoff.
        case unreadable
    }

    let file: ModelFolder.File
    /// Only the name. `nil` for a model that is directly in the storage.
    let folder: String?
    let state: State

    var id: URL { file.url }
    var name: String { file.url.deletingPathExtension().lastPathComponent }
    var picture: ModelPicture? { if case .ready(let picture) = state { picture } else { nil } }
}

/// What a card shows of a model.
struct ModelPicture: Sendable {
    let solid: Solid
    let wingspanMm: Double
    let variantCount: Int

    init(_ document: ModelDocument) {
        let variant = document.inputs.variants[0]
        solid = solidOf(variant: document.file.calculate(variant: variant, mode: document.inputs.calculationMode ?? .modern).complete)
        wingspanMm = Liftoff.wingspanMm(variant: variant)
        variantCount = document.inputs.variants.count
    }
}

/// All models in the storage. Follows the changes of other devices.
@MainActor @Observable
final class ModelShelf {
    /// `nil` until the app has looked.
    private(set) var models: [OwnModel]?
    /// Models that two devices changed at the same time.
    var conflicts: [String] = []

    private var airfoils: [String: Date]?
    private var watcher: FolderWatcher?
    private var query: NSMetadataQuery?
    private var queryObservers: [any NSObjectProtocol] = []
    private var isReading = false
    private var isOutdated = false
    private var waiting: Task<Void, Never>?

    private struct Content: Sendable {
        let models: [OwnModel]
        let conflicts: [String]
        let airfoils: [String: Date]
    }

    /// While the app is in front.
    func watch() async {
        stopWatching()
        await Storage.shared.find()
        guard let folder = Storage.shared.folder else { return }
        await refresh()
        startWatching(folder)
    }

    func stopWatching() {
        watcher?.stop()
        watcher = nil
        query?.stop()
        query = nil
        queryObservers.forEach(NotificationCenter.default.removeObserver)
        queryObservers = []
    }

    private func startWatching(_ folder: ModelFolder) {
        stopWatching()
        let watcher = FolderWatcher(folder.url) { [weak self] in Task { await self?.refreshSoon() } }
        watcher.start()
        self.watcher = watcher
        guard Storage.shared.place == .iCloud else { return }
        // Without a query, iOS does not look for new files of other devices.
        let query = NSMetadataQuery()
        query.searchScopes = [NSMetadataQueryUbiquitousDocumentsScope]
        query.predicate = NSPredicate(format: "%K LIKE '*.liftoff'", NSMetadataItemFSNameKey)
        queryObservers = [.NSMetadataQueryDidFinishGathering, .NSMetadataQueryDidUpdate].map { name in
            NotificationCenter.default.addObserver(forName: name, object: query, queue: .main) { [weak self] _ in Task { await self?.refreshSoon() } }
        }
        query.start()
        self.query = query
    }

    /// One look for many changes.
    private func refreshSoon() {
        waiting?.cancel()
        waiting = Task {
            try? await Task.sleep(for: .milliseconds(300))
            if !Task.isCancelled { await refresh() }
        }
    }

    func refresh() async {
        guard !isReading else {
            isOutdated = true
            return
        }
        isReading = true
        defer { isReading = false }
        repeat {
            isOutdated = false
            guard let folder = Storage.shared.folder else { return }
            if watcher != nil, watcher?.presentedItemURL != folder.url { startWatching(folder) }
            let content = await Self.read(folder, known: models ?? [])
            guard folder == Storage.shared.folder else {
                isOutdated = true
                continue
            }
            models = content.models
            conflicts += content.conflicts
            if let airfoils, airfoils != content.airfoils { _ = await Storage.useAirfoils(in: folder) }
            airfoils = content.airfoils
        } while isOutdated
    }

    @concurrent private static func read(_ folder: ModelFolder, known: [OwnModel]) async -> Content {
        var files = folder.files()
        let conflicts = files.filter { file in file.hasConflict && (try? ModelFolder.keepAllVersions(of: file.url)) != nil }
        if !conflicts.isEmpty { files = folder.files() }
        let present = Dictionary(known.map { ($0.id, $0) }) { $1 }
        let root = folder.url.lastPathComponent
        let models = files.map { file -> OwnModel in
            if let model = present[file.url], model.file == file { return model }
            let parent = file.url.deletingLastPathComponent().lastPathComponent
            return OwnModel(file: file, folder: parent == root ? nil : parent, state: state(of: file))
        }
        return Content(models: models, conflicts: conflicts.map { $0.url.deletingPathExtension().lastPathComponent }, airfoils: folder.airfoilState())
    }

    nonisolated private static func state(of file: ModelFolder.File) -> OwnModel.State {
        guard file.isHere else { return .loading }
        guard let content = try? Data(contentsOf: file.url), let model = try? ModelDocument(content: content) else { return .unreadable }
        return .ready(ModelPicture(model))
    }
}

/// Runs work with files away from the main thread.
@concurrent func inBackground<Value: Sendable>(_ work: @Sendable () throws -> Value) async throws -> Value {
    try work()
}
