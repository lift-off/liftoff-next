import SwiftUI

/// Where the models and airfoils of the user are.
@MainActor @Observable
final class Storage {
    enum Place: String, CaseIterable {
        case iCloud, device, folder
    }

    static let shared = Storage()

    private(set) var place = Place.device
    /// `nil` until the app knows whether iCloud Drive is there.
    private(set) var folder: ModelFolder?
    private(set) var isICloudAvailable = false
    /// The chosen place cannot be reached. Until it is back, the models are on the device.
    private(set) var isMissing = false
    /// Keeps the access to a folder of another app.
    private var openFolder: URL?

    private static let placeKey = "storagePlace"
    private static let bookmarkKey = "storageFolder"
    private static let deviceFolder = ModelFolder(url: .documentsDirectory)

    /// At the first start, iCloud Drive is the place if the user has it. Later the choice stays.
    func find() async {
        let iCloud = await Self.iCloudFolder()
        isICloudAvailable = iCloud != nil
        let chosen = UserDefaults.standard.string(forKey: Self.placeKey).flatMap(Place.init)
        place = chosen ?? (iCloud == nil ? .device : .iCloud)
        let found = switch place {
        case .iCloud: iCloud
        case .device: Self.deviceFolder
        case .folder: savedFolder()
        }
        isMissing = found == nil
        let folder = found ?? Self.deviceFolder
        if folder != self.folder { _ = await Self.useAirfoils(in: folder) }
        self.folder = folder
        if chosen == nil { UserDefaults.standard.set(place.rawValue, forKey: Self.placeKey) }
    }

    /// Copies the airfoils of the user there. The models stay, see `ModelFolder.moveModels`.
    ///
    /// `chosen` is for a folder from the file dialog.
    func change(to place: Place, chosen: URL? = nil) async throws {
        let found: ModelFolder?
        var bookmark: Data?
        switch place {
        case .iCloud: found = await Self.iCloudFolder()
        case .device: found = Self.deviceFolder
        case .folder:
            guard let chosen else { return }
            _ = chosen.startAccessingSecurityScopedResource()
            bookmark = try chosen.bookmarkData()
            found = ModelFolder(url: chosen)
        }
        guard let found, await Self.moveAirfoils(to: found) else {
            chosen?.stopAccessingSecurityScopedResource()
            throw CocoaError(.fileWriteNoPermission)
        }
        // The old folder stays accessible, because the user can still move the models.
        openFolder = chosen ?? openFolder
        self.place = place
        folder = found
        isMissing = false
        UserDefaults.standard.set(place.rawValue, forKey: Self.placeKey)
        UserDefaults.standard.set(bookmark, forKey: Self.bookmarkKey)
    }

    private func savedFolder() -> ModelFolder? {
        if let openFolder { return ModelFolder(url: openFolder) }
        var isStale = false
        guard let bookmark = UserDefaults.standard.data(forKey: Self.bookmarkKey), let url = try? URL(resolvingBookmarkData: bookmark, bookmarkDataIsStale: &isStale),
              url.startAccessingSecurityScopedResource()
        else { return nil }
        if isStale, let renewed = try? url.bookmarkData() { UserDefaults.standard.set(renewed, forKey: Self.bookmarkKey) }
        openFolder = url
        return ModelFolder(url: url)
    }

    /// The first call can take a while.
    @concurrent private static func iCloudFolder() async -> ModelFolder? {
        guard let container = FileManager.default.url(forUbiquityContainerIdentifier: nil) else { return nil }
        let documents = container.appending(path: "Documents", directoryHint: .isDirectory)
        try? FileManager.default.createDirectory(at: documents, withIntermediateDirectories: true)
        return ModelFolder(url: documents)
    }

    /// Reads the airfoils again.
    @concurrent static func useAirfoils(in folder: ModelFolder) async -> Bool {
        Airfoils.library.useOwnFolder(folder: folder.airfoilFolder.path(percentEncoded: false))
    }

    @concurrent private static func moveAirfoils(to folder: ModelFolder) async -> Bool {
        Airfoils.library.moveOwnFolder(folder: folder.airfoilFolder.path(percentEncoded: false))
    }
}

/// The choice of the storage.
struct StorageView: View {
    let shelf: ModelShelf

    @State private var picker = FilePicker()
    @State private var question: Question?
    @State private var problem: String?
    @State private var isBusy = false

    private struct Question {
        let from: ModelFolder
        let to: ModelFolder
        let count: Int
    }

    private var storage: Storage { .shared }

    var body: some View {
        SheetStack(Text("Storage")) {
            Cards {
                Section {
                    row(.iCloud, "iCloud Drive", storage.isICloudAvailable ? "The same models on your iPhone, iPad and Mac" : "Not available. Turn on iCloud Drive in the settings of the system.")
                        .disabled(!storage.isICloudAvailable)
                    row(.device, "Only This Device", "In the Files app under “On My iPhone” or “On My iPad”, in the folder “Liftoff”")
                    row(.folder, "Another Folder…", folderName ?? "For example in OneDrive or Dropbox")
                } header: {
                    Text("Where are your models and airfoils?")
                } footer: {
                    Text("Everything also works without the internet. Liftoff itself never sends your models anywhere. Not every storage app lets Liftoff choose a folder. Then it is gray in the selection.")
                }
                if storage.isMissing {
                    Section { ProblemRow(text: String(localized: "Liftoff cannot reach the chosen storage. Until it is back, new models stay on this device.")) }
                }
                Section("On the Mac") {
                    Text("In Liftoff on the Mac, open Settings and Storage. With iCloud Drive, choose “Share Storage” there. With another folder, choose the same folder.")
                }
            }
            .disabled(isBusy)
            .overlay { if isBusy { ProgressView() } }
        }
        .filePicker(picker)
        .alert("Take your models along?", isPresented: .init { question != nil } set: { if !$0 { question = nil } }, presenting: question) { question in
            Button("Move") { run { await move(question) } }
            Button("Leave Them There", role: .cancel) {}
        } message: { question in
            Text("There are models in the old place: \(question.count). If you leave them there, they no longer appear in the list.")
        }
        .alert(problem ?? "", isPresented: .init { problem != nil } set: { if !$0 { problem = nil } }) {}
    }

    private var folderName: LocalizedStringKey? {
        guard storage.place == .folder, !storage.isMissing, let name = storage.folder?.url.lastPathComponent else { return nil }
        return "Folder “\(name)”"
    }

    private func row(_ place: Storage.Place, _ name: LocalizedStringKey, _ note: LocalizedStringKey) -> some View {
        let isChosen = storage.place == place
        return Button {
            if !isChosen || place == .folder { run { await choose(place) } }
        } label: {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text(name).fontWeight(.medium).foregroundStyle(Color(.text))
                    Text(note).font(.footnote).foregroundStyle(Color(.muted)).multilineTextAlignment(.leading)
                }
                Spacer()
                if isChosen { Image(systemName: "checkmark").fontWeight(.semibold).foregroundStyle(.tint) }
            }
            .padding(.vertical, 6)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(isChosen ? .isSelected : [])
    }

    private func run(_ action: @escaping () async -> Void) {
        isBusy = true
        Task {
            await action()
            isBusy = false
        }
    }

    private func choose(_ place: Storage.Place) async {
        var chosen: URL?
        if place == .folder {
            chosen = await picker.pick(isFolder: true).first
            if chosen == nil { return }
        }
        let before = storage.folder
        let count = shelf.models?.count ?? 0
        do {
            try await storage.change(to: place, chosen: chosen)
        } catch {
            problem = String(localized: "Liftoff cannot write there. Please choose another place.")
            return
        }
        await shelf.refresh()
        if let before, let folder = storage.folder, before != folder, count > 0 { question = Question(from: before, to: folder, count: count) }
    }

    private func move(_ question: Question) async {
        let left = await Self.move(question.from, question.to)
        await shelf.refresh()
        if !left.isEmpty { problem = String(localized: "These models stayed in the old place: \(left.joined(separator: ", "))") }
    }

    @concurrent private static func move(_ from: ModelFolder, _ to: ModelFolder) async -> [String] {
        from.moveModels(to: to)
    }
}
