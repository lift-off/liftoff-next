import SwiftUI

/// The values of one section of the wing.
struct SectionView: View {
    let model: ModelContext
    let index: Int

    @Environment(\.dismiss) private var dismiss

    private var sections: [WingSection] { model.variant.wing.sections }

    var body: some View {
        SheetStack(Text(sectionName(index, of: sections.count))) {
            // The section can disappear while the sheet closes.
            if sections.indices.contains(index) {
                Cards { WingSectionCards(model: model, index: index, onRemove: { dismiss() }) }
            }
        }
        .presentationDetents([.medium, .large])
    }
}

/// The cards with the values of one section of the wing.
struct WingSectionCards: View {
    let model: ModelContext
    let index: Int
    var onRemove: () -> Void = {}

    @State private var isChoosingAirfoil = false

    private var sections: [WingSection] { model.variant.wing.sections }
    private var isBreak: Bool { model.variant.isPanelBreak(index) }

    var body: some View {
        Group {
            Section {
                if index > 0 {
                    NumberRow(term: .position, unit: "mm", step: 10, decimals: 1, range: Limits.positionMm(of: index, in: sections), value: sections[index].positionMm) {
                        model.variant = withPosition(variant: model.variant, section: UInt32(index), positionMm: $0)
                    }
                }
                NumberRow(term: .chord, unit: "mm", decimals: 1, range: Limits.chordMm, value: sections[index].chordMm) {
                    model.variant = withChord(variant: model.variant, section: UInt32(index), chordMm: $0)
                }
                if index > 0 {
                    NumberRow(term: .sweepOffset, unit: "mm", decimals: 1, range: Limits.sweepOffsetMm, value: sweepOffsetMm) {
                        model.variant = withSweepOffset(variant: model.variant, section: UInt32(index), offsetMm: $0)
                    }
                }
            }
            Section {
                Button {
                    isChoosingAirfoil = true
                } label: {
                    OpenRow(title: Term.airfoil.name, value: sections[index].airfoil ?? String(localized: "Blended"))
                }
                if isBreak && sections[index].airfoil != nil {
                    Button("Blend Between the Neighbors") { model.variant.wing.sections[index].airfoil = nil }.wideButton()
                }
                NumberRow(term: .thickness, unit: "%", step: 0.5, decimals: 1, range: Limits.thicknessPercent, value: sections[index].thicknessPercent) {
                    model.variant.wing.sections[index].thicknessPercent = $0
                }
                NumberRow(term: .sparWidth, unit: "mm", decimals: 1, range: Limits.sparWidthMm, value: sections[index].sparWidthMm) {
                    model.variant.wing.sections[index].sparWidthMm = $0
                }
            }
            if isBreak {
                Button("Remove Break", role: .destructive) {
                    onRemove()
                    model.variant = withoutPanelBreak(variant: model.variant, section: UInt32(index))
                }
                .wideButton()
            }
        }
        .sheet(isPresented: $isChoosingAirfoil) {
            AirfoilPicker(model: model, selected: sections[index].airfoil) { name in
                model.variant.wing.sections[index].airfoil = name
            }
        }
    }

    private var sweepOffsetMm: Double? {
        let complete = model.results.complete.wing.sections
        return sections[index].sweepOffsetMm ?? (complete.indices.contains(index) ? complete[index].sweepOffsetMm : nil)
    }
}

struct TailView: View {
    let model: ModelContext

    var body: some View {
        SheetStack(Text("Horizontal tail")) {
            Cards { TailCards(model: model) }
        }
        .presentationDetents([.medium, .large])
    }
}

/// The horizontal tail. The first change turns the suggestion into a tail of the user.
struct TailCards: View {
    let model: ModelContext

    private var tail: HorizontalTail? { model.variant.horizontalTail ?? model.results.complete.horizontalTail }

    var body: some View {
        if let tail {
            Section {
                NumberRow(term: .distanceFromWing, unit: "mm", step: 10, range: Limits.tailDistanceMm, value: tail.distanceFromWingMm) { value in
                    change { $0.distanceFromWingMm = value }
                }
            }
            ForEach(tail.sections.indices, id: \.self) { index in
                section(index, of: tail.sections)
            }
            if model.variant.horizontalTail != nil {
                Button("Suggest the Tail Again", systemImage: "arrow.counterclockwise") {
                    model.variant.horizontalTail = nil
                }
                .wideButton()
            }
        } else {
            Text("Liftoff can suggest a tail as soon as the other values are complete.")
        }
    }

    private func section(_ index: Int, of sections: [WingSection]) -> some View {
        Section(sectionName(index, of: sections.count)) {
            if index > 0 {
                NumberRow(term: .position, unit: "mm", step: 5, decimals: 1, range: Limits.positionMm(of: index, in: sections), value: sections[index].positionMm) { value in
                    change { $0.sections[index].positionMm = value }
                }
            }
            NumberRow(term: .chord, unit: "mm", decimals: 1, range: Limits.chordMm, value: sections[index].chordMm) { value in
                change { $0.sections[index].chordMm = value }
            }
            if index > 0 {
                NumberRow(term: .sweepOffset, unit: "mm", decimals: 1, range: Limits.sweepOffsetMm, value: sweepOffsetMm(index)) { value in
                    change { $0.sections[index].sweepOffsetMm = value }
                }
            }
            if index > 0 && index < sections.count - 1 {
                Button("Remove Break", role: .destructive) { change { $0.sections.remove(at: index) } }.wideButton()
            }
        }
    }

    private func sweepOffsetMm(_ index: Int) -> Double? {
        let complete = model.results.complete.horizontalTail?.sections ?? []
        return tail?.sections[index].sweepOffsetMm ?? (complete.indices.contains(index) ? complete[index].sweepOffsetMm : nil)
    }

    /// All leading edges stay where they are, so the missing offsets become entered ones.
    private func change(_ apply: (inout HorizontalTail) -> Void) {
        guard var changed = tail else { return }
        for index in changed.sections.indices {
            changed.sections[index].sweepOffsetMm = sweepOffsetMm(index)
        }
        apply(&changed)
        model.variant.horizontalTail = changed
    }
}
