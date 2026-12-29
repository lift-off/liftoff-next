import SwiftUI

/// The drawings on the first screen: a model above the title and the samples below the button.
struct StartScreen: View {
    let geometry: DocumentLaunchGeometryProxy

    @AppStorage("isWelcomed") private var isWelcomed = false
    @State private var samples: [Sample] = []
    @State private var sheet: Sheet?
    /// It opens when the sheet is gone.
    @State private var next: ModelDocument?
    @State private var problem: String?

    enum Sheet: Identifiable {
        case welcome, importOld, airfoils, help, feedback, about

        var id: Self { self }
    }

    struct Sample: Identifiable {
        let document: ModelDocument
        let solid: Solid

        var id: String { document.inputs.name }
    }

    var body: some View {
        // The title and the button stand in the middle of their frame.
        let title = geometry.titleViewFrame
        ZStack {
            if let solid = samples.first?.solid {
                TurnableModel(solid: solid, hasShadow: false)
                    .frame(width: min(title.width, 520), height: title.height * 0.36)
                    .position(x: title.midX, y: title.minY + title.height * 0.18)
                    .accessibilityHidden(true)
            }
            // Beside the title.
            StartMenu(sheet: $sheet)
                .padding(.horizontal, 18)
                .frame(width: title.width, alignment: .trailing)
                .position(x: title.midX, y: title.minY + title.height * 0.415)
            SampleRow(samples: samples, open: { open($0) })
                .frame(width: title.width, height: title.height * 0.27)
                .position(x: title.midX, y: title.minY + title.height * 0.865)
        }
        .ignoresSafeArea()
        .sheet(item: $sheet, onDismiss: openNext, content: content)
        .alert(problem ?? "", isPresented: .init { problem != nil } set: { if !$0 { problem = nil } }) {}
        .task {
            samples = ModelDocument.samples.map { document in
                let variant = document.file.calculate(variant: document.inputs.variants[0], mode: .modern).complete
                return Sample(document: document, solid: solidOf(variant: variant))
            }
            if !isWelcomed { sheet = .welcome }
        }
    }

    @ViewBuilder private func content(of sheet: Sheet) -> some View {
        switch sheet {
        case .welcome: WelcomeView(startsWithImport: false, choose: startTour).onDisappear { isWelcomed = true }
        case .importOld: WelcomeView(startsWithImport: true, choose: startTour)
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

    private func startTour(in document: ModelDocument) {
        next = document
        sheet = nil
    }

    private func openNext() {
        guard let document = next else { return }
        next = nil
        Tour.request()
        if !open(document) { _ = Tour.takeRequest() }
    }

    @discardableResult
    private func open(_ document: ModelDocument) -> Bool {
        do {
            let url = try document.ownCopy(in: .documentsDirectory)
            guard let browser = UIDocumentBrowserViewController.shown else {
                problem = String(localized: "The model is now in the folder of Liftoff. Open it from there.")
                return false
            }
            browser.open(url)
            return true
        } catch {
            problem = error.localizedDescription
            return false
        }
    }
}

private struct SampleRow: View {
    let samples: [StartScreen.Sample]
    let open: (ModelDocument) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text("Samples").fontWeight(.semibold).accessibilityAddTraits(.isHeader)
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 10) {
                    ForEach(samples) { sample in
                        Button { open(sample.document) } label: { card(sample) }.buttonStyle(.plain)
                    }
                }
            }
            .scrollClipDisabled()
        }
        .padding(.horizontal, 18)
        .liftoffText()
    }

    private func card(_ sample: StartScreen.Sample) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            StillModel(solid: sample.solid).background(Color(.paper))
            Separator()
            Text(sample.document.inputs.name).font(.caption.weight(.semibold)).lineLimit(1).padding(.horizontal, 8).padding(.vertical, 5)
        }
        .frame(width: 128)
        .background(Color(.row))
        .clipShape(.rect(cornerRadius: 10))
        .overlay { RoundedRectangle(cornerRadius: 10).strokeBorder(Color(.border)) }
    }
}

/// What the app offers without a model.
private struct StartMenu: View {
    @Binding var sheet: StartScreen.Sheet?

    @AppStorage(CalculationMode.classicKey) private var isClassicMode = false

    var body: some View {
        HStack(spacing: 8) {
            // Below the first screen, the system swallows taps on a button that is not in a scroll view.
            ScrollView(.horizontal, showsIndicators: false) {
                Button { sheet = .airfoils } label: {
                    HStack(spacing: 7) {
                        Image(.iconAirfoils)
                        Text("Airfoils")
                    }
                    .startButton()
                }
            }
            .scrollBounceBehavior(.basedOnSize)
            .fixedSize()
            Menu {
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
            drawing.draw(in: context, drawing.placement(in: size, marginPoints: 8))
        }
    }
}

extension ModelDocument {
    /// A file that the user can change. An unchanged copy serves again.
    func ownCopy(in folder: URL) throws -> URL {
        for number in 1... {
            let name = number == 1 ? inputs.name : "\(inputs.name) \(number)"
            let url = folder.appending(path: "\(name).liftoff")
            guard let present = try? Data(contentsOf: url) else {
                try content(fileName: url.lastPathComponent).write(to: url, options: .withoutOverwriting)
                return url
            }
            if let copy = try? ModelDocument(content: present), hasSameValues(as: copy) { return url }
        }
        fatalError("There is always a free number.")
    }

    private func hasSameValues(as other: ModelDocument) -> Bool {
        var inputs = other.inputs
        inputs.name = self.inputs.name
        return inputs == self.inputs
    }
}

private extension UIDocumentBrowserViewController {
    /// The browser below the first screen.
    static var shown: UIDocumentBrowserViewController? {
        let windows = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.flatMap(\.windows)
        return windows.lazy.compactMap { find(in: $0.rootViewController) }.first
    }

    private static func find(in controller: UIViewController?) -> UIDocumentBrowserViewController? {
        guard let controller else { return nil }
        if let browser = controller as? UIDocumentBrowserViewController { return browser }
        if let document = controller as? UIDocumentViewController { return document.launchOptions.browserViewController }
        return (controller.children + [controller.presentedViewController].compactMap { $0 }).lazy.compactMap { find(in: $0) }.first
    }

    /// SwiftUI can open a file by itself only on the Mac. So this does what a tap on the file does.
    func open(_ url: URL) {
        delegate?.documentBrowser?(self, didPickDocumentsAt: [url])
    }
}
