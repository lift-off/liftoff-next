import SwiftUI

/// Where the chosen airfoil goes.
struct AirfoilPlace: Encodable {
    /// Of the wing section. For the whole wing, this is the root.
    let index: Int
    let sectionCount: Int
    let chordMm: Double
    let current: String?
    /// The choice replaces this airfoil in all variants.
    var missing: String?
    let isWholeWing: Bool
    let canBlend: Bool

    static func wholeWing(of variant: Variant) -> AirfoilPlace {
        .init(index: 0, of: variant, isWholeWing: true)
    }

    static func section(_ index: Int, of variant: Variant) -> AirfoilPlace {
        .init(index: index, of: variant, isWholeWing: false)
    }

    static func missing(_ name: String, in variant: Variant) -> AirfoilPlace {
        let index = variant.wing.sections.firstIndex { $0.airfoil == name } ?? 0
        return .init(index: index, of: variant, isWholeWing: false, missing: name)
    }

    private init(index: Int, of variant: Variant, isWholeWing: Bool, missing: String? = nil) {
        let section = variant.wing.sections[index]
        self.index = index
        sectionCount = variant.wing.sections.count
        chordMm = section.chordMm
        current = missing == nil ? section.airfoil : nil
        self.missing = missing
        self.isWholeWing = isWholeWing
        canBlend = !isWholeWing && section.airfoil != nil && variant.isPanelBreak(index)
    }

    var json: String {
        (try? JSONEncoder().encode(self)).flatMap { String(data: $0, encoding: .utf8) } ?? "{}"
    }
}

/// Search, polars, wind tunnel and the airfoils of the user, as in the desktop app.
struct AirfoilsView: View {
    /// Without a model, the page shows only the library.
    private let use: Use?

    @AppStorage(CalculationMode.classicKey) private var isClassicMode = false
    @Environment(\.openURL) private var openURL
    @State private var page = WebPage(.airfoils)
    @State private var picker = FilePicker()
    @State private var shared: SharedFile?
    @State private var help: HelpSubject?

    private struct HelpSubject: Identifiable {
        let id: String
    }

    private struct Use {
        let model: ModelContext
        let place: AirfoilPlace
        let onChoose: () -> Void
    }

    init() {
        use = nil
    }

    init(model: ModelContext, place: AirfoilPlace, onChoose: @escaping () -> Void) {
        use = Use(model: model, place: place, onChoose: onChoose)
    }

    var body: some View {
        WebPageView(page: page, content: .init(modelName: use?.model.inputs.name ?? "", results: use?.place.json ?? "null"))
            .background(Color(.row))
            .onAppear {
                page.onMessage = receive
                page.onQuestion = answer
            }
            .filePicker(picker)
            .sheet(item: $shared) { ShareSheet(file: $0) }
            .sheet(item: $help) { help in
                SheetStack(Text("Help")) { HelpView(subject: help.id) }
            }
    }

    private func receive(_ message: String) {
        let parts = message.split(separator: ":", maxSplits: 1, omittingEmptySubsequences: false).map(String.init)
        guard parts.count == 2 else { return }
        if parts[0] == "help" { help = .init(id: parts[1]) }
        if parts[0] == "choose", let use {
            use.model.choose(parts[1].isEmpty ? nil : parts[1], for: use.place)
            use.onChoose()
        }
    }

    private func answer(_ json: String) async -> String {
        guard let question = PageQuestion(json) else { return PageQuestion.canceled }
        let files: [URL]
        switch question.command {
        case "open_link":
            if let link: String = question["url"], let url = URL(string: link) { openURL(url) }
            return PageQuestion.canceled
        case "export_airfoil":
            guard let name: String = question["name"], let type: String = question["extension"], let content = airfoilFile(name, type)
            else { return #"{"problem":"inaccessible"}"# }
            shared = SharedFile(content: content, name: name, type: type)
            return PageQuestion.canceled
        case "read_airfoil_file": files = await picker.pick()
        case "import_airfoils": files = await picker.pick(isFolder: question["fromFolder"] == true, allowsSeveral: true)
        default: return await ask(json)
        }
        if files.isEmpty { return PageQuestion.canceled }
        let opened = files.filter { $0.startAccessingSecurityScopedResource() }
        defer { opened.forEach { $0.stopAccessingSecurityScopedResource() } }
        return await ask(question.json(with: files))
    }

    private func airfoilFile(_ name: String, _ type: String) -> Data? {
        guard let use else { return Airfoils.library.file(name: name, extension: type) }
        return use.model.file.airfoilFile(name: name, extension: type)
    }

    private func ask(_ question: String) async -> String {
        guard let model = use?.model else { return await Self.answer(question, CalculationMode(isClassic: isClassicMode)) }
        let answer = await Self.answer(model.file, question, model.inputs.variants, model.mode)
        if let changed = answer.model { model.file = changed }
        return answer.json
    }

    /// Not on the main thread, because the wind tunnel takes a while.
    @concurrent private static func answer(_ file: OpenModel, _ question: String, _ variants: [Variant], _ mode: CalculationMode) async -> PageAnswer {
        file.answerAirfoilPage(question: question, variants: variants, mode: mode)
    }

    @concurrent private static func answer(_ question: String, _ mode: CalculationMode) async -> String {
        Airfoils.library.answerPage(question: question, mode: mode)
    }
}

/// The airfoil page for one place of the model.
struct AirfoilSheet: View {
    let model: ModelContext
    let place: AirfoilPlace

    @Environment(\.dismiss) private var dismiss

    var body: some View {
        SheetStack(Text("Airfoils"), closing: .cancel) {
            AirfoilsView(model: model, place: place) { dismiss() }
        }
        .presentationSizing(.page)
        // A drag in the page must not close the sheet.
        .interactiveDismissDisabled()
    }
}

extension ModelContext {
    /// `nil` blends the airfoil between the neighbors.
    func choose(_ airfoil: String?, for place: AirfoilPlace) {
        let thickness = airfoil.flatMap { file.airfoilThicknessPercent(name: $0) }?.rounded(toDecimals: 1)
        if let missing = place.missing, let airfoil {
            inputs.variants = inputs.variants.map { $0.replacing(airfoil: missing, with: airfoil) }
        } else if place.isWholeWing, let airfoil {
            variant.useAirfoil(airfoil, thicknessPercent: thickness)
        } else if variant.wing.sections.indices.contains(place.index) {
            variant.useAirfoil(airfoil, thicknessPercent: thickness, at: place.index)
        }
    }
}

extension Variant {
    func replacing(airfoil old: String, with new: String) -> Variant {
        var changed = self
        for index in changed.wing.sections.indices where changed.wing.sections[index].airfoil == old {
            changed.wing.sections[index].airfoil = new
        }
        return changed
    }
}
