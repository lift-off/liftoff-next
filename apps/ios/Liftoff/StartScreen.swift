import SwiftUI

/// The first screen: the last model in large, all models of the user and the samples.
struct StartScreen: View {
    let shelf: ModelShelf
    let open: (OpenRequest) async -> Void

    @AppStorage("isWelcomed") private var isWelcomed = false
    @State private var samples: [Sample] = []
    @State private var sheet: Sheet?
    /// It opens when the sheet is gone.
    @State private var next: ModelDocument?
    @State private var isChoosingFile = false
    @State private var renaming: OwnModel?
    @State private var newName = ""
    @State private var deleting: OwnModel?
    @State private var deleted: DeletedModel?
    @State private var shared: SharedFile?
    @State private var problem: String?

    enum Sheet: Identifiable {
        case welcome, importOld, storage, airfoils, help, feedback, about

        var id: Self { self }
    }

    fileprivate struct Sample: Identifiable, Sendable {
        let document: ModelDocument
        let picture: ModelPicture

        var id: String { document.inputs.name }
    }

    private struct DeletedModel: Equatable {
        let name: String
        let content: Data
        let folder: URL
    }

    var body: some View {
        GeometryReader { area in
            let isWide = area.size.width > 700
            ScrollView {
                VStack(alignment: .leading, spacing: 26) {
                    top(isWide: isWide, height: max(210, min(area.size.height * 0.34, 380)))
                    ownModels(isWide: isWide)
                    section(Text("Samples"), note: Text("A tap opens a copy that belongs to you.")) {
                        grid(isWide: isWide) {
                            ForEach(samples) { sample in
                                ModelCard(name: sample.id, picture: sample.picture) { run(.sample(sample.document)) }
                            }
                        }
                    }
                }
                .padding(.horizontal, isWide ? 28 : 16)
                .padding(.bottom, 28)
                .frame(maxWidth: 1200)
                .frame(maxWidth: .infinity)
            }
        }
        .ignoresSafeArea(.keyboard)
        .liftoffText()
        .background { GridPaper() }
        .overlay(alignment: .bottom) { if let deleted { undoBar(deleted) } }
        .animation(.snappy, value: deleted)
        .onAppear { Appearance.showBlueprint() }
        .task {
            samples = await Self.samples()
            if !isWelcomed { sheet = .welcome }
        }
        .refreshable { await shelf.refresh() }
        .sheet(item: $sheet, onDismiss: openNext, content: content)
        .sheet(item: $shared) { ShareSheet(file: $0) }
        .fileImporter(isPresented: $isChoosingFile, allowedContentTypes: [.liftoffModel, .oldLiftoffModel]) { result in
            if let url = try? result.get() { run(.file(url)) }
        }
        .modifier(Questions(
            renaming: $renaming, newName: $newName, deleting: $deleting, problem: $problem, conflicts: Bindable(shelf).conflicts,
            rename: rename, delete: delete
        ))
    }

    // MARK: Parts

    @ViewBuilder private func top(isWide: Bool, height: Double) -> some View {
        let last = shelf.models?.first { $0.picture != nil }
        let solid = last?.picture?.solid ?? (shelf.models == nil ? nil : samples.first?.picture.solid)
        let hero = Button { if let last { run(.own(last.id)) } else if let sample = samples.first { run(.sample(sample.document)) } } label: {
            VStack(spacing: 2) {
                ZStack {
                    if let solid { TurnableModel(solid: solid, hasShadow: false).allowsHitTesting(false).id(last?.id) }
                }
                .frame(maxWidth: .infinity, minHeight: height, maxHeight: height)
                if let last { Text("Continue with “\(last.name)”").font(.footnote).foregroundStyle(Color(.muted)) }
            }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        if isWide {
            HStack(spacing: 24) {
                VStack(alignment: .leading, spacing: 18) {
                    title
                    actions.frame(maxWidth: 320)
                }
                hero
            }
            .padding(.top, 20)
        } else {
            VStack(alignment: .leading, spacing: 12) {
                title
                hero
                actions
            }
            .padding(.top, 8)
        }
    }

    private var title: some View {
        HStack(spacing: 8) {
            Text("Liftoff").font(.largeTitle.bold()).accessibilityAddTraits(.isHeader)
            Spacer(minLength: 0)
            StartMenu(sheet: $sheet)
        }
    }

    private var actions: some View {
        HStack(spacing: 10) {
            Button { run(.new) } label: {
                Label("New Model", systemImage: "plus")
                    .fontWeight(.semibold)
                    .foregroundStyle(Color(.rail))
                    .frame(maxWidth: .infinity, minHeight: 48)
                    .background(.white, in: .rect(cornerRadius: 10))
            }
            Button { isChoosingFile = true } label: { Text("Open…").frame(minHeight: 48).startButton() }
        }
        .buttonStyle(.plain)
    }

    @ViewBuilder private func ownModels(isWide: Bool) -> some View {
        if let models = shelf.models {
            section(Text("My Models"), note: nil) {
                Button { sheet = .storage } label: {
                    HStack(spacing: 5) {
                        Image(systemName: Storage.shared.isMissing ? "exclamationmark.triangle" : Storage.shared.place.symbol)
                        Text(Storage.shared.isMissing ? "The storage cannot be reached" : Storage.shared.place.note)
                        Image(systemName: "chevron.right").font(.caption2.weight(.semibold))
                    }
                    .font(.footnote)
                    .foregroundStyle(Color(.muted))
                    .frame(minHeight: 32)
                    .contentShape(.rect)
                }
                .buttonStyle(.plain)
                if models.isEmpty {
                    Text("Your models appear here. Liftoff saves them by itself.").padding(.vertical, 8)
                }
                grid(isWide: isWide) { ForEach(models, content: card) }
            }
        } else {
            ProgressView().frame(maxWidth: .infinity, minHeight: 120)
        }
    }

    private func card(_ model: OwnModel) -> some View {
        ModelCard(name: model.name, picture: model.picture, folder: model.folder, state: model.state) {
            switch model.state {
            case .ready: run(.own(model.id))
            case .loading: problem = String(localized: "This model is still in the cloud. It appears as soon as it is on this device.")
            case .unreadable: problem = String(localized: "Liftoff cannot read this file. It is damaged or comes from a newer version of Liftoff.")
            }
        } menu: {
            if model.picture != nil {
                Button("Rename…", systemImage: "pencil") {
                    newName = model.name
                    renaming = model
                }
                Button("Copy", systemImage: "plus.square.on.square") { copy(model) }
                Button("Share…", systemImage: "square.and.arrow.up") { share(model) }
            }
            Button("Delete", systemImage: "trash", role: .destructive) { deleting = model }
        }
    }

    private func section(_ title: Text, note: Text?, @ViewBuilder content: () -> some View) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            title.font(.title3.weight(.semibold)).accessibilityAddTraits(.isHeader)
            if let note { note.font(.footnote).foregroundStyle(Color(.muted)).padding(.bottom, 6) }
            content()
        }
    }

    private func grid(isWide: Bool, @ViewBuilder content: () -> some View) -> some View {
        LazyVGrid(columns: [GridItem(.adaptive(minimum: isWide ? 210 : 150), spacing: 12)], spacing: 12, content: content)
    }

    private func undoBar(_ model: DeletedModel) -> some View {
        HStack {
            Text("“\(model.name)” is deleted.").lineLimit(1)
            Spacer()
            Button("Undo") { bringBack(model) }.fontWeight(.semibold).foregroundStyle(.tint).frame(minHeight: 44)
        }
        .buttonStyle(.plain)
        .liftoffText()
        .padding(.horizontal, 16)
        .background(Color(.row), in: .rect(cornerRadius: 12))
        .overlay { RoundedRectangle(cornerRadius: 12).strokeBorder(Color(.border)) }
        .frame(maxWidth: 480)
        .padding(.horizontal, 16)
        .padding(.bottom, 8)
        .transition(.move(edge: .bottom).combined(with: .opacity))
        .task(id: model) {
            try? await Task.sleep(for: .seconds(10))
            if !Task.isCancelled { deleted = nil }
        }
    }

    @ViewBuilder private func content(of sheet: Sheet) -> some View {
        switch sheet {
        case .welcome: WelcomeView(startsWithImport: false, choose: startTour).onDisappear { isWelcomed = true }
        case .importOld: WelcomeView(startsWithImport: true, choose: startTour)
        case .storage: StorageView(shelf: shelf)
        case .airfoils:
            SheetStack(Text("Airfoils")) { AirfoilsView() }
                .presentationSizing(.page)
                // A drag in the page must not close the sheet.
                .interactiveDismissDisabled()
        case .help: SheetStack(Text("Help")) { HelpView(subject: ModelPage.help.helpSubject) }.presentationSizing(.page)
        case .feedback: FeedbackView()
        case .about: AboutView()
        }
    }

    // MARK: Actions

    private func run(_ request: OpenRequest) {
        Task { await open(request) }
    }

    private func startTour(in document: ModelDocument) {
        next = document
        sheet = nil
    }

    private func openNext() {
        Task {
            // The import can have added models.
            await shelf.refresh()
            guard let document = next else { return }
            next = nil
            Tour.request()
            await open(document.isUntouched ? .new : .sample(document))
        }
    }

    private func change(_ work: @escaping @Sendable () throws -> Void) {
        Task {
            do { try await inBackground(work) } catch { problem = error.localizedDescription }
            await shelf.refresh()
        }
    }

    private func rename(_ model: OwnModel) {
        let (file, name) = (model.id, newName.trimmingCharacters(in: .whitespacesAndNewlines))
        guard !name.isEmpty, name != model.name else { return }
        change { try ModelFolder.writeName(into: ModelFolder.rename(file, to: name)) }
    }

    private func copy(_ model: OwnModel) {
        let (file, name) = (model.id, String(localized: "\(model.name) Copy"))
        change { _ = try ModelFolder.duplicate(file, named: name) }
    }

    private func share(_ model: OwnModel) {
        let file = model.id
        Task {
            do {
                let content = try await inBackground { try ModelFolder.read(file) }
                shared = SharedFile(content: content, name: model.name, type: file.pathExtension)
            } catch {
                problem = error.localizedDescription
            }
        }
    }

    private func delete(_ model: OwnModel) {
        let (file, isHere) = (model.id, model.file.isHere)
        Task {
            do {
                let content = try await inBackground {
                    let content = isHere ? try ModelFolder.read(file) : nil
                    try ModelFolder.delete(file)
                    return content
                }
                deleted = content.map { DeletedModel(name: model.name, content: $0, folder: file.deletingLastPathComponent()) }
            } catch {
                problem = error.localizedDescription
            }
            await shelf.refresh()
        }
    }

    private func bringBack(_ model: DeletedModel) {
        deleted = nil
        change { try ModelFolder.add({ _ in model.content }, named: model.name, to: model.folder) }
    }

    @concurrent private static func samples() async -> [Sample] {
        ModelDocument.samples.map { Sample(document: $0, picture: ModelPicture($0)) }
    }
}

/// The dialogs of the list. One view with all of them takes the compiler too long.
private struct Questions: ViewModifier {
    @Binding var renaming: OwnModel?
    @Binding var newName: String
    @Binding var deleting: OwnModel?
    @Binding var problem: String?
    @Binding var conflicts: [String]
    let rename: (OwnModel) -> Void
    let delete: (OwnModel) -> Void

    func body(content: Content) -> some View {
        content
            .alert("Rename Model", isPresented: .init { renaming != nil } set: { if !$0 { renaming = nil } }, presenting: renaming) { model in
                TextField("Name", text: $newName)
                Button("Rename") { rename(model) }
                Button("Cancel", role: .cancel) {}
            }
            .alert("Delete “\(deleting?.name ?? "")”?", isPresented: .init { deleting != nil } set: { if !$0 { deleting = nil } }, presenting: deleting) { model in
                Button("Delete", role: .destructive) { delete(model) }
                Button("Cancel", role: .cancel) {}
            } message: { _ in
                if Storage.shared.place != .device { Text("The model also disappears from your other devices with the same storage.") }
            }
            .alert(problem ?? "", isPresented: .init { problem != nil } set: { if !$0 { problem = nil } }) {}
            .alert("Changed on two devices", isPresented: .init { !conflicts.isEmpty } set: { if !$0 { conflicts = [] } }) {
            } message: {
                Text("Two devices changed the same model: \(conflicts.joined(separator: ", ")). Both versions are in the list. The name of the second one also has the name of the device.")
            }
    }
}

private extension Storage.Place {
    @MainActor var symbol: String {
        switch self {
        case .iCloud: "icloud"
        case .device: UIDevice.current.userInterfaceIdiom == .pad ? "ipad" : "iphone"
        case .folder: "folder"
        }
    }

    var note: LocalizedStringKey {
        switch self {
        case .iCloud: "In iCloud Drive, on all your devices"
        case .device: "Only on this device"
        case .folder: "In the folder that you chose"
        }
    }
}

/// A drawn model with its name.
private struct ModelCard<Items: View>: View {
    let name: String
    let picture: ModelPicture?
    var folder: String?
    var state = OwnModel.State.loading
    let action: () -> Void
    @ViewBuilder let menu: Items

    var body: some View {
        Button(action: action) {
            VStack(alignment: .leading, spacing: 0) {
                ZStack {
                    Color(.paper)
                    if let picture {
                        StillModel(solid: picture.solid)
                    } else if case .loading = state {
                        Image(systemName: "icloud.and.arrow.down").font(.title2).foregroundStyle(Color(.muted))
                    } else {
                        Image(systemName: "exclamationmark.triangle").font(.title2).foregroundStyle(Color(.problem))
                    }
                }
                .aspectRatio(240.0 / 130, contentMode: .fit)
                Separator()
                VStack(alignment: .leading, spacing: 2) {
                    Text(name).fontWeight(.semibold).lineLimit(1)
                    details.font(.caption).foregroundStyle(Color(.muted)).lineLimit(1)
                }
                .padding(.leading, 12)
                .padding(.trailing, Items.self == EmptyView.self ? 12 : 44)
                .padding(.vertical, 9)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            // A deeper blue than the paper.
            .background(.black.opacity(0.3))
            .background(Color(.paper))
            .clipShape(.rect(cornerRadius: 12))
            .overlay { RoundedRectangle(cornerRadius: 12).strokeBorder(.white.opacity(0.25)) }
            .contentShape(.rect)
        }
        .buttonStyle(CardStyle())
        .overlay(alignment: .bottomTrailing) {
            if Items.self != EmptyView.self {
                Menu { menu } label: { Image(systemName: "ellipsis").frame(width: 44, height: 50).contentShape(.rect) }
                    .accessibilityLabel("More about “\(name)”")
                    .foregroundStyle(.white)
            }
        }
        .contextMenu { menu }
    }

    private var details: Text {
        guard let picture else {
            if case .loading = state { return Text("Still in the cloud") }
            return Text("Not readable")
        }
        var parts = ["\((picture.wingspanMm / 1000).formatted(.number.precision(.fractionLength(2)))) m"]
        if picture.variantCount > 1 { parts.append(String(localized: "\(picture.variantCount) variants")) }
        if let folder { parts.append(folder) }
        return Text(verbatim: parts.joined(separator: " · "))
    }
}

extension ModelCard where Items == EmptyView {
    init(name: String, picture: ModelPicture, action: @escaping () -> Void) {
        self.init(name: name, picture: picture, action: action) { EmptyView() }
    }
}

private struct CardStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label.scaleEffect(configuration.isPressed ? 0.97 : 1).animation(.snappy(duration: 0.2), value: configuration.isPressed)
    }
}

/// What the app offers without a model.
private struct StartMenu: View {
    @Binding var sheet: StartScreen.Sheet?

    @AppStorage(CalculationMode.classicKey) private var isClassicMode = false

    var body: some View {
        HStack(spacing: 8) {
            Button { sheet = .airfoils } label: {
                HStack(spacing: 7) {
                    Image(.iconAirfoils)
                    Text("Airfoils")
                }
                .startButton()
            }
            Menu {
                Button("Storage…", systemImage: "folder") { sheet = .storage }
                Divider()
                Button("Welcome", systemImage: "hand.wave") { sheet = .welcome }
                Button("Bring Over Old Models…", systemImage: "square.and.arrow.down") { sheet = .importOld }
                Divider()
                Picker("Calculation mode", systemImage: "function", selection: $isClassicMode) {
                    Text("New").tag(false)
                    Text("Classic").tag(true)
                }
                .pickerStyle(.menu)
                Divider()
                Button("Help", systemImage: "questionmark.circle") { sheet = .help }
                Button("Give Feedback…", systemImage: "bubble.left") { sheet = .feedback }
                Button("About Liftoff", systemImage: "info.circle") { sheet = .about }
            } label: {
                Image(systemName: "ellipsis").frame(minWidth: 20).startButton()
            }
            .accessibilityLabel("More")
            .foregroundStyle(.white)
        }
        .buttonStyle(.plain)
    }
}

private extension View {
    func startButton() -> some View {
        liftoffText()
            .fontWeight(.medium)
            .padding(.horizontal, 12)
            .frame(minHeight: 44)
            .background(.white.opacity(0.14), in: .rect(cornerRadius: 10))
            .contentShape(.rect)
    }
}

private struct StillModel: View {
    let solid: Solid

    var body: some View {
        Canvas { context, size in
            let drawing = ModelDrawing(solid, camera: .usual)
            drawing.draw(in: context, drawing.placement(in: size, marginPoints: 10))
        }
    }
}
