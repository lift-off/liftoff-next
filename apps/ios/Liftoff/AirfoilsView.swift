import SwiftUI
import UniformTypeIdentifiers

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
    let model: ModelContext
    @State var place: AirfoilPlace
    let onChoose: () -> Void

    @State private var page = WebPage(.airfoils)
    @State private var picking: FilePicking?
    @State private var shared: SharedFile?
    @State private var help: HelpSubject?

    private struct HelpSubject: Identifiable {
        let id: String
    }

    /// The page waits for the files. Without any, the user canceled.
    private struct FilePicking {
        let isFolder: Bool
        let allowsSeveral: Bool
        let answer: CheckedContinuation<[URL], Never>
    }

    var body: some View {
        WebPageView(page: page, content: .init(modelName: model.inputs.name, results: place.json))
            .background(Color(.row))
            .onAppear {
                page.onMessage = receive
                page.onQuestion = answer
            }
            .fileImporter(
                isPresented: .init { picking != nil } set: { _ in },
                allowedContentTypes: picking?.isFolder == true ? [.folder] : [.data],
                allowsMultipleSelection: picking?.allowsSeveral == true
            ) { result in
                finishPicking((try? result.get()) ?? [])
            } onCancellation: {
                finishPicking([])
            }
            .sheet(item: $shared) { ShareSheet(file: $0) }
            .sheet(item: $help) { help in
                SheetStack(Text("Help")) { HelpView(subject: help.id) }
            }
    }

    private func finishPicking(_ urls: [URL]) {
        picking?.answer.resume(returning: urls)
        picking = nil
    }

    private func receive(_ message: String) {
        let parts = message.split(separator: ":", maxSplits: 1, omittingEmptySubsequences: false).map(String.init)
        guard parts.count == 2 else { return }
        if parts[0] == "help" { help = .init(id: parts[1]) }
        if parts[0] == "choose" {
            model.choose(parts[1].isEmpty ? nil : parts[1], for: place)
            onChoose()
        }
    }

    private func answer(_ question: String) async -> String {
        guard var values = (try? JSONSerialization.jsonObject(with: Data(question.utf8))) as? [String: Any] else { return Self.canceled }
        var files: [URL] = []
        switch values["command"] as? String {
        case "export_airfoil":
            guard let name = values["name"] as? String, let type = values["extension"] as? String,
                let content = model.file.airfoilFile(name: name, extension: type)
            else { return #"{"problem":"inaccessible"}"# }
            shared = SharedFile(content: content, name: name, type: type)
            return Self.canceled
        case "read_airfoil_file": files = await pickFiles(isFolder: false, allowsSeveral: false)
        case "import_airfoils": files = await pickFiles(isFolder: values["fromFolder"] as? Bool == true, allowsSeveral: true)
        default: return await ask(question)
        }
        if files.isEmpty { return Self.canceled }
        let opened = files.filter { $0.startAccessingSecurityScopedResource() }
        defer { opened.forEach { $0.stopAccessingSecurityScopedResource() } }
        values["paths"] = files.map { $0.path(percentEncoded: false) }
        guard let data = try? JSONSerialization.data(withJSONObject: values) else { return Self.canceled }
        return await ask(String(decoding: data, as: UTF8.self))
    }

    private static let canceled = #"{"value":null}"#

    private func pickFiles(isFolder: Bool, allowsSeveral: Bool) async -> [URL] {
        guard picking == nil else { return [] }
        return await withCheckedContinuation { picking = .init(isFolder: isFolder, allowsSeveral: allowsSeveral && !isFolder, answer: $0) }
    }

    private func ask(_ question: String) async -> String {
        let answer = await Self.answer(model.file, question, model.inputs.variants, model.mode)
        if let changed = answer.model { model.file = changed }
        return answer.json
    }

    /// Not on the main thread, because the wind tunnel takes a while.
    @concurrent private static func answer(_ file: OpenModel, _ question: String, _ variants: [Variant], _ mode: CalculationMode) async -> PageAnswer {
        file.answerAirfoilPage(question: question, variants: variants, mode: mode)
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
        if let missing = place.missing, let airfoil {
            inputs.variants = inputs.variants.map { $0.replacing(airfoil: missing, with: airfoil) }
        } else if place.isWholeWing, let airfoil {
            let thickness = file.airfoilThicknessPercent(name: airfoil)
            variant.useAirfoil(airfoil, thicknessPercent: thickness?.rounded(toDecimals: 1))
        } else if variant.wing.sections.indices.contains(place.index) {
            variant.wing.sections[place.index].airfoil = airfoil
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
