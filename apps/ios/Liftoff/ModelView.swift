import SwiftUI

/// What Liftoff calculates for the shown variant.
struct Results {
    let calculation: Calculation
    let solid: Solid
    let missingAirfoils: [String]

    var result: DesignResult { calculation.result }
    /// With all suggestions filled in.
    var complete: Variant { calculation.complete }
}

/// What the tabs of a model share.
struct ModelContext {
    @Binding var file: OpenModel
    /// With all variants, as they are in the document.
    @Binding var inputs: ModelInputs
    @Binding var variant: Variant
    /// Shown while a finger still drags. It becomes the variant at the end, as one step to undo.
    @Binding var draft: Variant?
    @Binding var level: StabilityLevel
    let mode: CalculationMode
    let results: Results
    /// Only for a new model that nobody has changed yet.
    let chooseStart: (() -> Void)?
    let editVariants: () -> Void

    var result: DesignResult { results.result }
}

struct ModelView: View {
    @Binding var document: ModelDocument
    /// What the user should know after an import.
    var notes: [ImportNote] = []
    let undoManager: UndoManager
    let rename: (String) -> Void
    let close: () -> Void

    @AppStorage(Appearance.key) private var appearance = Appearance.automatic
    /// For models without a mode of their own.
    @AppStorage(CalculationMode.classicKey) private var isClassicMode = false
    @State private var variantId: String?
    @State private var level = StabilityLevel.safe
    @State private var results: Results?
    @State private var draft: Variant?
    @State private var page = ModelPage.design
    @State private var navigation = PageNavigation.tabs
    @State private var tour = Tour()
    @State private var sheet: Sheet?
    /// They wait here until the sheet is gone.
    @State private var importedNotes: [ImportNote] = []
    @State private var importNotes: [ImportNote] = []

    private enum Sheet: Identifiable {
        case details, about, start, feedback, help

        var id: Self { self }
    }

    private struct Question: Equatable {
        /// Changes with an airfoil of the model.
        let file: ObjectIdentifier
        let variant: Variant
        let mode: CalculationMode
    }

    private var mode: CalculationMode { document.inputs.calculationMode ?? CalculationMode(isClassic: isClassicMode) }

    private var variantIndex: Int {
        document.inputs.variants.firstIndex { $0.id == variantId } ?? 0
    }

    private var variant: Variant { draft ?? document.inputs.variants[variantIndex] }

    var body: some View {
        content
            .task(id: Question(file: ObjectIdentifier(document.file), variant: variant, mode: mode)) {
                let calculated = await Self.calculate(document.file, variant, mode)
                if !Task.isCancelled { results = calculated }
            }
            .onAppear { importNotes = notes }
            .toolbar {
                if navigation == .sidebar {
                    BarItem(placement: .topBarLeading) { pageTitle }
                    BarItem(placement: .primaryAction) { undoButton.buttonStyle(BarIconStyle()) }
                    BarItem(placement: .primaryAction) { redoButton.buttonStyle(BarIconStyle()) }
                } else {
                    BarItem(placement: .topBarLeading) { back }
                }
                BarItem(placement: .primaryAction) { helpButton }
                BarItem(placement: .primaryAction) { menu }
            }
            // The name is in the sidebar.
            .toolbar(removing: navigation == .sidebar ? .title : nil)
            .toolbarBackground(Color(.rail), for: .navigationBar)
            .toolbarBackgroundVisibility(.visible, for: .navigationBar)
            .toolbarColorScheme(.dark, for: .navigationBar)
            .sheet(item: $sheet) {
                importNotes = importedNotes
                importedNotes = []
            } content: { sheet in
                switch sheet {
                case .details: ModelDetailsView(inputs: $document.inputs, variantId: $variantId)
                case .about: AboutView()
                case .feedback: FeedbackView()
                case .help: SheetStack(Text("Help")) { HelpView(subject: page.helpSubject) }.presentationSizing(.page)
                case .start:
                    StartPicker { start in
                        document = start
                        importedNotes = start.file.notes()
                    }
                }
            }
            .alert("Please check the imported model", isPresented: .init { !importNotes.isEmpty } set: { if !$0 { importNotes = [] } }) {
            } message: {
                Text(importNotes.map(\.text).joined(separator: "\n\n"))
            }
            .onReceive(NotificationCenter.default.publisher(for: UITextField.textDidBeginEditingNotification)) { note in
                (note.object as? UITextField)?.prepareForTyping()
            }
    }

    @ViewBuilder private var content: some View {
        if let results {
            let context = ModelContext(
                file: $document.file,
                inputs: $document.inputs,
                variant: Binding { variant } set: {
                    draft = nil
                    document.inputs.variants[variantIndex] = $0
                },
                draft: $draft,
                level: $level,
                mode: mode,
                results: results,
                chooseStart: document.isUntouched ? { sheet = .start } : nil,
                editVariants: { sheet = .details }
            )
            ModelPages(
                model: context, page: $page, navigation: $navigation, tour: tour,
                sidebar: SidebarActions(showModels: close, rename: rename) { variantId = $0 }
            )
                .onAppear { if Tour.takeRequest() { tour.start() } }
                .onChange(of: wingspanMm(variant: document.inputs.variants[variantIndex])) { tour.wingspanChanged() }
        } else {
            ProgressView()
        }
    }

    private var back: some View {
        Button(action: close) { Label("Models", systemImage: "chevron.left").labelStyle(.titleAndIcon) }
    }

    /// Above the page, not above the sidebar.
    private var pageTitle: some View {
        Text(page.name).font(.headline).foregroundStyle(.white).fixedSize().padding(.leading, navigation.barWidth)
            .accessibilityAddTraits(.isHeader)
    }

    private var undoButton: some View {
        Button("Undo", systemImage: "arrow.uturn.backward") { undoManager.undo() }.disabled(!undoManager.canUndo)
    }

    private var redoButton: some View {
        Button("Redo", systemImage: "arrow.uturn.forward") { undoManager.redo() }.disabled(!undoManager.canRedo)
    }

    private var helpButton: some View {
        Button("Help", systemImage: "questionmark.circle") { sheet = .help }
    }

    private var menu: some View {
        Menu("Model", systemImage: "ellipsis.circle") {
            if navigation != .sidebar { modelMenu }
            Picker("Appearance", systemImage: "circle.lefthalf.filled", selection: $appearance) {
                ForEach(Appearance.allCases, id: \.self) { Text($0.name) }
            }
            .pickerStyle(.menu)
            Picker("Calculation mode", systemImage: "function", selection: $isClassicMode) {
                Text("New").tag(false)
                Text("Classic").tag(true)
            }
            .pickerStyle(.menu)
            Divider()
            Button("Tour", systemImage: "signpost.right") { tour.start() }
            Button("Give Feedback…", systemImage: "bubble.left") { sheet = .feedback }
            Button("About Liftoff", systemImage: "info.circle") { sheet = .about }
        }
    }

    /// In the sidebar, where there is one.
    @ViewBuilder private var modelMenu: some View {
        Picker("Variant", selection: Binding { document.inputs.variants[variantIndex].id } set: { variantId = $0 }) {
            ForEach(document.inputs.variants, id: \.id) { Text(document.inputs.label(of: $0)).tag($0.id) }
        }
        Button("Model and Variants…", systemImage: "square.stack") { sheet = .details }
        Divider()
        undoButton
        redoButton
        Divider()
    }

    nonisolated private static func calculate(_ file: OpenModel, _ variant: Variant, _ mode: CalculationMode) async -> Results {
        let calculation = file.calculate(variant: variant, mode: mode)
        return Results(
            calculation: calculation,
            solid: solidOf(variant: calculation.complete),
            missingAirfoils: file.missingAirfoils(variants: [variant])
        )
    }
}

/// The system paints disabled buttons of the bar in its own blue.
private struct BarIconStyle: ButtonStyle {
    @Environment(\.isEnabled) private var isEnabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .labelStyle(.iconOnly)
            .foregroundStyle(.white.opacity(!isEnabled ? 0.4 : configuration.isPressed ? 0.6 : 1))
            .frame(minWidth: 44, minHeight: 44)
            .contentShape(.rect)
    }
}

/// An item of the bar without the glass of the system.
private struct BarItem<Content: View>: ToolbarContent {
    let placement: ToolbarItemPlacement
    @ViewBuilder let content: Content

    var body: some ToolbarContent {
        if #available(iOS 26, *) {
            ToolbarItem(placement: placement) { content }.sharedBackgroundVisibility(.hidden)
        } else {
            ToolbarItem(placement: placement) { content }
        }
    }
}

extension ModelInputs {
    /// A new model has a variant without a name.
    func label(of variant: Variant) -> String {
        let number = (variants.firstIndex { $0.id == variant.id } ?? 0) + 1
        return variant.name.isEmpty ? String(localized: "Variant \(number)") : variant.name
    }
}

extension CalculationMode {
    /// Where the app keeps its own mode.
    static let classicKey = "isClassicMode"

    init(isClassic: Bool) {
        self = isClassic ? .classic : .modern
    }
}

extension EnvironmentValues {
    /// The page is wider than high.
    @Entry var isDrawingBeside = false
}

/// A drawing with its values: above them on a phone, beside them where there is room.
struct DrawingAndValues<Drawing: View, Values: View>: View {
    @ViewBuilder let drawing: Drawing
    @ViewBuilder let values: Values

    @Environment(\.isDrawingBeside) private var isWide

    var body: some View {
        GeometryReader { area in
            let layout = isWide ? AnyLayout(HStackLayout(spacing: 0)) : AnyLayout(VStackLayout(spacing: 0))
            layout {
                drawing
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .frame(height: isWide ? nil : area.size.height * (area.size.width > 600 ? 0.45 : 0.36))
                    .background(Color(.paper))
                Rectangle().fill(Color(.border)).frame(width: isWide ? 1 : nil, height: isWide ? nil : 1)
                values.frame(width: isWide ? min(380, area.size.width * 0.5) : nil).tourTarget(.values)
            }
        }
    }
}

/// Why Liftoff cannot calculate something.
struct ProblemRow: View {
    let text: String

    init(_ problem: Problem) {
        text = problem.text
    }

    init(text: String) {
        self.text = text
    }

    var body: some View {
        Label(text, systemImage: "exclamationmark.triangle").foregroundStyle(Color(.problem))
    }
}

private extension UITextField {
    /// The system selects before the cursor is set and leaves the row behind the buttons above the keyboard.
    func prepareForTyping() {
        Task {
            try? await Task.sleep(for: .milliseconds(50))
            selectAll(nil)
            try? await Task.sleep(for: .milliseconds(450))
            guard isEditing, let scrollView = sequence(first: superview, next: { $0?.superview }).lazy.compactMap({ $0 as? UIScrollView }).first else { return }
            let buttonsHeight = 70.0
            scrollView.scrollRectToVisible(convert(bounds, to: scrollView).insetBy(dx: 0, dy: -buttonsHeight), animated: true)
        }
    }
}
