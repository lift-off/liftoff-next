import Foundation

/// The files behind the list "My Models". Other devices and apps can change them at any time.
///
/// Every access can wait for another device, so nothing here belongs on the main thread.
struct ModelFolder: Sendable, Equatable {
    /// The desktop app has the same folder in its storage.
    static let airfoilFolderName = "Liftoff airfoils"

    private static let fileExtension = "liftoff"
    /// Keeps the search short if the user chooses a large folder.
    private static let maxDepth = 3

    let url: URL

    struct File: Sendable, Equatable {
        let url: URL
        let changed: Date
        /// False while the file is only in the cloud.
        let isHere: Bool
        let hasConflict: Bool
    }

    struct Taken: LocalizedError {
        let name: String

        var errorDescription: String? { String(localized: "There is already a model with the name “\(name)”.") }
    }

    var airfoilFolder: URL { url.appending(path: Self.airfoilFolderName, directoryHint: .isDirectory) }

    /// The last changed one comes first. Asks for the files that are only in the cloud.
    func files() -> [File] {
        Self.files(in: url, depth: Self.maxDepth).sorted { ($0.changed, $1.url.path) > ($1.changed, $0.url.path) }
    }

    /// Asks for the airfoils that are only in the cloud. The result changes when one is new, changed or gone.
    func airfoilState() -> [String: Date] {
        let files = Self.files(in: airfoilFolder, depth: 0).filter(\.isHere)
        return Dictionary(files.map { ($0.url.lastPathComponent, $0.changed) }) { $1 }
    }

    private static func files(in folder: URL, depth: Int) -> [File] {
        let keys: Set<URLResourceKey> = [.isDirectoryKey, .contentModificationDateKey, .ubiquitousItemDownloadingStatusKey, .ubiquitousItemHasUnresolvedConflictsKey]
        let entries = (try? FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: Array(keys))) ?? []
        return entries.flatMap { entry -> [File] in
            if let url = realPlace(ofPlaceholder: entry) {
                guard url.pathExtension.lowercased() == fileExtension else { return [] }
                try? FileManager.default.startDownloadingUbiquitousItem(at: url)
                return [File(url: url, changed: .distantPast, isHere: false, hasConflict: false)]
            }
            let values = try? entry.resourceValues(forKeys: keys)
            if values?.isDirectory == true {
                let isOther = entry.lastPathComponent.hasPrefix(".") || entry.lastPathComponent == airfoilFolderName
                return depth > 0 && !isOther ? files(in: entry, depth: depth - 1) : []
            }
            guard entry.pathExtension.lowercased() == fileExtension else { return [] }
            let isHere = values?.ubiquitousItemDownloadingStatus != .notDownloaded
            // Also brings the newest state of a file that is here.
            if values?.ubiquitousItemDownloadingStatus.map({ $0 != .current }) == true { try? FileManager.default.startDownloadingUbiquitousItem(at: entry) }
            return [File(url: entry, changed: values?.contentModificationDate ?? .distantPast, isHere: isHere, hasConflict: values?.ubiquitousItemHasUnresolvedConflicts == true)]
        }
    }

    /// Some systems show `Name.liftoff` as `.Name.liftoff.icloud` as long as it is only in the cloud.
    static func realPlace(ofPlaceholder url: URL) -> URL? {
        let name = url.lastPathComponent
        guard name.hasPrefix("."), name.hasSuffix(".icloud") else { return nil }
        return url.deletingLastPathComponent().appending(path: String(name.dropFirst().dropLast(".icloud".count)))
    }

    /// The name of the file, without characters that Windows does not allow.
    static func fileName(for name: String) -> String {
        let safe = name.components(separatedBy: CharacterSet(charactersIn: #"/\:*?"<>|"#)).joined(separator: "-")
        let trimmed = safe.trimmingCharacters(in: .whitespacesAndNewlines)
        // A dot at the start hides a file.
        return (trimmed.hasPrefix(".") ? "-" + trimmed.dropFirst() : trimmed) + "." + fileExtension
    }

    /// Writes a new file. Takes a number into the name if another file has it.
    @discardableResult
    static func add(_ content: (_ fileName: String) throws -> Data, named name: String, to folder: URL) throws -> URL {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        for number in 1... {
            let url = folder.appending(path: fileName(for: number == 1 ? name : "\(name) \(number)"))
            if isTaken(url) { continue }
            let data = try content(url.lastPathComponent)
            do {
                try coordinate(writing: url, []) { try data.write(to: $0, options: .withoutOverwriting) }
                return url
            } catch CocoaError.fileWriteFileExists {
                continue
            }
        }
        fatalError("There is always a free number.")
    }

    @discardableResult
    func add(_ model: ModelDocument, named name: String? = nil) throws -> URL {
        try Self.add(model.content, named: name ?? model.inputs.name, to: url)
    }

    static func duplicate(_ file: URL, named name: String) throws -> URL {
        let copy = try ModelDocument(content: read(file)).duplicate()
        return try add(copy.content, named: name, to: file.deletingLastPathComponent())
    }

    /// Replaces no other file.
    static func rename(_ file: URL, to name: String) throws -> URL {
        let target = file.deletingLastPathComponent().appending(path: fileName(for: name))
        if target.lastPathComponent == file.lastPathComponent { return file }
        // On a disk that ignores upper and lower case, this can be the same file.
        let isSameFile = target.lastPathComponent.lowercased() == file.lastPathComponent.lowercased()
        if !isSameFile, isTaken(target) { throw Taken(name: name) }
        let coordinator = NSFileCoordinator()
        try coordinator.run { problem, result in
            coordinator.coordinate(writingItemAt: file, options: .forMoving, writingItemAt: target, options: [], error: problem) { from, to in
                result = Result {
                    try FileManager.default.moveItem(at: from, to: to)
                    coordinator.item(at: from, didMoveTo: to)
                }
            }
        }
        return target
    }

    /// The model in the file gets the name of the file too, for the desktop app.
    static func writeName(into file: URL) throws {
        let content = try ModelDocument(content: read(file)).content(fileName: file.lastPathComponent)
        try coordinate(writing: file, .forReplacing) { try content.write(to: $0, options: .atomic) }
    }

    static func read(_ file: URL) throws -> Data {
        let coordinator = NSFileCoordinator()
        var content = Data()
        try coordinator.run { problem, result in
            coordinator.coordinate(readingItemAt: file, options: .withoutChanges, error: problem) { url in
                result = Result { content = try Data(contentsOf: url) }
            }
        }
        return content
    }

    /// To the trash, where there is one.
    static func delete(_ file: URL) throws {
        do {
            // Coordinates the access itself, and waits forever inside another coordination.
            try FileManager.default.trashItem(at: file, resultingItemURL: nil)
        } catch {
            try coordinate(writing: file, .forDeleting) { try FileManager.default.removeItem(at: $0) }
        }
    }

    /// Moves all models to the other folder, with their subfolders. A file never replaces another one.
    /// Gives the names of those that stayed.
    func moveModels(to other: ModelFolder) -> [String] {
        func parts(of url: URL) -> [String] { url.standardizedFileURL.resolvingSymlinksInPath().pathComponents }
        let root = parts(of: url)
        // The new folder can be inside the old one.
        let present = parts(of: other.url)
        return files().filter { !parts(of: $0.url).starts(with: present) }.compactMap { file in
            do {
                let parent = parts(of: file.url.deletingLastPathComponent())
                let target = parent.dropFirst(root.count).reduce(other.url) { $0.appending(path: $1, directoryHint: .isDirectory) }
                let content = try Self.read(file.url)
                let name = file.url.deletingPathExtension().lastPathComponent
                let copy = try Self.add({ _ in content }, named: name, to: target)
                guard try Self.read(copy) == content else { return name }
                // The list is in the order of the changes.
                if file.isHere { try? FileManager.default.setAttributes([.modificationDate: file.changed], ofItemAtPath: copy.path(percentEncoded: false)) }
                try Self.coordinate(writing: file.url, .forDeleting) { try FileManager.default.removeItem(at: $0) }
                return nil
            } catch {
                return file.url.deletingPathExtension().lastPathComponent
            }
        }
    }

    /// If two devices changed a model at the same time, each version becomes a model.
    static func keepAllVersions(of file: URL) throws {
        for version in NSFileVersion.unresolvedConflictVersionsOfItem(at: file) ?? [] {
            let name = file.deletingPathExtension().lastPathComponent
            let device = version.localizedNameOfSavingComputer ?? String(localized: "other device")
            let other = try ModelDocument(content: Data(contentsOf: version.url)).duplicate()
            try add(other.content, named: "\(name) (\(device))", to: file.deletingLastPathComponent())
            version.isResolved = true
        }
        try NSFileVersion.removeOtherVersionsOfItem(at: file)
    }

    private static func isTaken(_ url: URL) -> Bool {
        let placeholder = url.deletingLastPathComponent().appending(path: ".\(url.lastPathComponent).icloud")
        return [url, placeholder].contains { FileManager.default.fileExists(atPath: $0.path(percentEncoded: false)) }
    }

    private static func coordinate(writing file: URL, _ options: NSFileCoordinator.WritingOptions, _ write: (URL) throws -> Void) throws {
        let coordinator = NSFileCoordinator()
        try coordinator.run { problem, result in
            coordinator.coordinate(writingItemAt: file, options: options, error: problem) { url in
                result = Result { try write(url) }
            }
        }
    }
}

private extension NSFileCoordinator {
    /// Throws what the coordinator or the access reports.
    func run(_ access: (NSErrorPointer, inout Result<Void, any Error>) -> Void) throws {
        var problem: NSError?
        var result: Result<Void, any Error> = .success(())
        access(&problem, &result)
        if let problem { throw problem }
        try result.get()
    }
}

/// Tells when something in a folder changes, also from another device.
final class FolderWatcher: NSObject, NSFilePresenter, Sendable {
    let presentedItemURL: URL?
    let presentedItemOperationQueue = OperationQueue()
    private let onChange: @Sendable () -> Void

    init(_ folder: URL, onChange: @escaping @Sendable () -> Void) {
        presentedItemURL = folder
        self.onChange = onChange
    }

    func start() { NSFileCoordinator.addFilePresenter(self) }
    func stop() { NSFileCoordinator.removeFilePresenter(self) }

    func presentedItemDidChange() { onChange() }
    func presentedSubitemDidAppear(at url: URL) { onChange() }
    func presentedSubitemDidChange(at url: URL) { onChange() }
    func presentedSubitem(at oldURL: URL, didMoveTo newURL: URL) { onChange() }
    func presentedSubitem(at url: URL, didGain version: NSFileVersion) { onChange() }
}
