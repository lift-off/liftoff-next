import SwiftUI

/// The plan of wing and tail. Fingers drag its points, and the values stand beside it.
struct FormView: View {
    let model: ModelContext

    @State private var selection: PlanSelection? = PlanSelection(surface: .wing, index: 0)

    private var surface: PlanSurface { selection?.surface ?? .wing }
    private var sections: [WingSection] { model.variant.wing.sections }
    private var index: Int { min(selection?.index ?? 0, sections.count - 1) }

    var body: some View {
        DrawingAndValues {
            PlanDrawing(model: model, content: .shape(insertsBreaks: true), selection: $selection)
        } values: {
            Cards {
                Segments(
                    name: "Surface", selection: Binding { surface } set: { selection = PlanSelection(surface: $0, index: 0) },
                    options: [(.wing, "Wing"), (.tail, model.variant.tailKind == .v ? "V-tail" : "Horizontal tail")]
                )
                if surface == .wing {
                    sectionChoice
                    WingSectionCards(model: model, index: index) { selection = PlanSelection(surface: .wing, index: index - 1) }
                    Button("Insert Break", systemImage: "plus") { model.variant = withPanelBreak(variant: model.variant) }.wideButton()
                } else {
                    TailCards(model: model)
                }
                ShapeFiles(model: model, surface: surface)
            }
        }
    }

    private var sectionChoice: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 6) {
                ForEach(sections.indices, id: \.self) { shown in
                    ChoiceChip(Text(sectionName(shown, of: sections.count)), isSelected: shown == index) {
                        selection = PlanSelection(surface: .wing, index: shown)
                    }
                }
            }
        }
        .outsideCard()
    }
}
