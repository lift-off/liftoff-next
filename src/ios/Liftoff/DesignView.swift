import SwiftUI

/// The inputs of the model with the most important results.
struct DesignView: View {
    let model: ModelContext

    @AppStorage("isModelIn3D") private var isIn3D = true
    @State private var sheet: Sheet?
    @State private var selection: PlanSelection? = PlanSelection(surface: .wing, index: 0)

    private enum Sheet: Identifiable, Hashable {
        case wingAirfoil, missingAirfoil(String), section(Int), tail

        var id: Self { self }
    }

    private var design: DesignInputs { model.variant.design }
    private var complete: Variant { model.results.complete }

    var body: some View {
        DrawingAndValues {
            Group {
                if isIn3D {
                    TurnableModel(solid: model.results.solid)
                        .background { GridPaper() }
                        .overlay(alignment: .bottomTrailing) {
                            if RealSizeButton.isAvailable {
                                RealSizeButton(solid: model.results.solid, name: model.variant.name).padding(10)
                            }
                        }
                } else {
                    PlanDrawing(model: model, content: .shape(insertsBreaks: false), selection: $selection)
                }
            }
            .overlay(alignment: .topTrailing) {
                Segments(name: "Display", selection: $isIn3D, options: [(false, "Plan"), (true, "3D")])
                    .font(.footnote)
                    .frame(width: 120)
                    .padding(10)
            }
        } values: {
            Cards {
                if let chooseStart = model.chooseStart {
                    Button("Start from a Sample or an Old Model…", systemImage: "square.and.arrow.down", action: chooseStart).wideButton()
                }
                if let problem = model.result.problem {
                    ProblemRow(problem)
                }
                if !model.results.missingAirfoils.isEmpty {
                    ProblemRow(text: String(localized: "These airfoils are missing: \(model.results.missingAirfoils.formatted()). Replace them with others."))
                    ForEach(model.results.missingAirfoils, id: \.self) { name in
                        Button("Replace \(name)…") { sheet = .missingAirfoil(name) }.wideButton()
                    }
                }
                results
                size
                wing
                tail
                more
            }
        }
        .sheet(item: $sheet) { sheet in
            switch sheet {
            case .wingAirfoil: AirfoilSheet(model: model, place: .wholeWing(of: model.variant))
            case .missingAirfoil(let name): AirfoilSheet(model: model, place: .missing(name, in: model.variant))
            case .section(let index): SectionView(model: model, index: index)
            case .tail: TailView(model: model)
            }
        }
    }

    private var results: some View {
        Section {
            let overview = model.result.overview
            let stability = model.result.stability
            ResultGrid(results: [
                (.centerOfGravity, (stability?.centersOfGravityMm[model.level]).text(unit: "mm")),
                (.neutralPoint, (stability?.neutralPointMm).text(unit: "mm")),
                (.mass, (overview?.massG).text(unit: "g")),
                (.area, (overview?.areaDm2).text(1, unit: "dm²")),
                (.aspectRatio, model.variant.aspectRatio.text(1)),
                (.bestGlideRatio, bestGlideRatio),
            ])
            .tourTarget(.results)
        }
    }

    private var bestGlideRatio: String {
        guard let best = model.result.overview?.bestGlideRatio else { return "–" }
        return best.isUncertain ? String(localized: "at least \(best.value.text(1))") : best.value.text(1)
    }

    private var size: some View {
        Section("Size and weight") {
            NumberRow(term: .wingspan, unit: "mm", step: 50, range: Limits.wingspanMm, value: wingspanMm(variant: model.variant)) {
                model.variant = withWingspan(variant: model.variant, wingspanMm: $0)
            }
            .tourTarget(.wingspan)
            NumberRow(term: .aspectRatio, step: 0.5, decimals: 1, range: Limits.aspectRatio, value: model.variant.aspectRatio) {
                model.variant = withAspectRatio(variant: model.variant, aspectRatio: $0)
            }
            NumberRow(term: .massWithoutWing, unit: "g", step: 50, range: Limits.massWithoutWingG, value: massWithoutWingG) {
                model.variant.enterMassWithoutWing($0)
            }
            NumberRow(
                term: .wingLoading, unit: "g/dm²", decimals: 1, range: Limits.wingLoadingGPerDm2, value: complete.design.wingLoadingGPerDm2,
                suggestion: .init(isUsed: design.wingLoadingGPerDm2 == nil) {
                    model.variant.enterMassWithoutWing(max(Limits.massWithoutWingG.lowerBound, massWithoutWingG ?? 0))
                }
            ) {
                model.variant.enterWingLoading($0)
            }
        }
    }

    /// Follows from the wing loading if the user entered that one.
    private var massWithoutWingG: Double? {
        design.wingLoadingGPerDm2 == nil ? design.massWithoutWingG : model.result.overview?.massWithoutWingG?.rounded()
    }

    private var wing: some View {
        Section {
            Button {
                sheet = .wingAirfoil
            } label: {
                OpenRow(title: Term.airfoil.name, value: airfoilText)
            }
            let sections = complete.wing.sections
            ForEach(sections.indices, id: \.self) { index in
                Button {
                    sheet = .section(index)
                } label: {
                    OpenRow(title: sectionName(index, of: sections.count), value: sectionText(sections[index], index: index))
                }
            }
            Button("Insert Break", systemImage: "plus") { model.variant = withPanelBreak(variant: model.variant) }.wideButton()
        } header: {
            Text("Wing")
        }
    }

    private var airfoilText: String {
        let names = model.variant.airfoilNames
        return names.isEmpty ? String(localized: "Choose…") : names.joined(separator: " / ")
    }

    private func sectionText(_ section: WingSection, index: Int) -> String {
        let chord = section.chordMm.text(unit: "mm")
        return index == 0 ? chord : String(localized: "\(chord) at \(section.positionMm.text())")
    }

    private var tail: some View {
        Section {
            Button {
                sheet = .tail
            } label: {
                OpenRow(title: String(localized: "Horizontal tail"), value: tailText)
            }
        } footer: {
            if model.variant.horizontalTail == nil {
                Text("Suggestion. The tail follows the other values. As soon as you change it, it stays as it is.")
            }
        }
    }

    private var tailText: String {
        guard let sections = complete.horizontalTail?.sections, let root = sections.first, let tip = sections.last else { return "–" }
        return "\((2 * tip.positionMm).text()) × \(root.chordMm.text(unit: "mm"))"
    }

    private var more: some View {
        Section("More values") {
            NumberRow(
                term: .staticMargin, unit: "%", decimals: 1, range: Limits.staticMarginPercent, value: complete.design.staticMarginPercent,
                suggestion: .init(isUsed: design.staticMarginPercent == nil) { model.variant.design.staticMarginPercent = nil }
            ) {
                model.variant.design.staticMarginPercent = $0
            }
            NumberRow(term: .liftCoefficient, step: 0.1, decimals: 2, range: Limits.liftCoefficient, value: design.liftCoefficient) {
                model.variant.design.liftCoefficient = $0
            }
            // The arm only sets the place and size of the suggested tail.
            if model.variant.horizontalTail == nil {
                NumberRow(
                    term: .tailArm, unit: "mm", step: 10, range: Limits.tailArmMm,
                    value: design.tailArmMm ?? model.result.details?.tailArmMm.rounded(),
                    suggestion: .init(isUsed: design.tailArmMm == nil) { model.variant.design.tailArmMm = nil }
                ) {
                    model.variant.design.tailArmMm = $0
                }
            }
        }
    }
}

/// A row that opens more values.
struct OpenRow: View {
    let title: String
    let value: String

    var body: some View {
        HStack {
            Text(title).foregroundStyle(Color(.text))
            Spacer()
            HStack(spacing: 6) {
                Text(value).multilineTextAlignment(.trailing)
                Image(systemName: "chevron.forward").font(.caption2.weight(.semibold))
            }
            .foregroundStyle(Color(.text))
            .controlBox()
        }
        .contentShape(.rect)
    }
}
