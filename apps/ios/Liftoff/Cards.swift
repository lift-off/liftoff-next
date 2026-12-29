import SwiftUI

/// Groups of rows on cards, as in the desktop app.
struct Cards<Content: View>: View {
    @ViewBuilder let content: Content

    @Environment(\.shownTourTarget) private var shownTourTarget
    @State private var editor = NumberEditor()

    var body: some View {
        ScrollViewReader { scroll in
            ScrollView {
                VStack(alignment: .leading, spacing: 18) {
                    Group(sections: content) { sections in
                        ForEach(sections) { CardSection(section: $0) }
                    }
                }
                .padding(.horizontal, 14)
                .padding(.vertical, 16)
            }
            .onChange(of: shownTourTarget) { if let shownTourTarget { withAnimation { scroll.scrollTo(shownTourTarget, anchor: .center) } } }
        }
        .scrollDismissesKeyboard(.interactively)
        .liftoffText()
        .background(Color(.page))
        .environment(editor)
        .safeAreaInset(edge: .bottom, spacing: 0) {
            if let editing = editor.editing { EditingBar(editing: editing) }
        }
    }
}

/// The buttons above the keyboard.
private struct EditingBar: View {
    let editing: NumberEditor.Editing

    var body: some View {
        HStack(spacing: 8) {
            Button { editing.move(-1) } label: { Image(systemName: "minus").frame(minWidth: 30).controlBox() }
                .accessibilityLabel("Less")
            Button { editing.move(1) } label: { Image(systemName: "plus").frame(minWidth: 30).controlBox() }
                .accessibilityLabel("More")
            Spacer()
            Button("Done", action: editing.end).fontWeight(.semibold).foregroundStyle(.tint)
        }
        .buttonStyle(.plain)
        .liftoffText()
        .padding(.horizontal, 14)
        .padding(.vertical, 8)
        .background(Color(.row))
        .overlay(alignment: .top) { Separator() }
    }
}

private struct CardSection: View {
    let section: SectionConfiguration

    var body: some View {
        let rows = section.content.filter { !$0.containerValues.isOutsideCard }
        let others = section.content.filter(\.containerValues.isOutsideCard)
        VStack(alignment: .leading, spacing: 8) {
            if !section.header.isEmpty {
                section.header.fontWeight(.semibold).accessibilityAddTraits(.isHeader)
            }
            if !rows.isEmpty {
                VStack(alignment: .leading, spacing: 0) {
                    ForEach(rows) { row in
                        if row.id != rows.first?.id { Separator() }
                        row.padding(.vertical, 5).frame(maxWidth: .infinity, minHeight: 44, alignment: .leading)
                    }
                }
                .padding(.horizontal, 12)
                .background(Color(.row), in: .rect(cornerRadius: 10))
                .overlay { RoundedRectangle(cornerRadius: 10).strokeBorder(Color(.border)) }
            }
            ForEach(others) { $0.frame(maxWidth: .infinity, alignment: .leading) }
            if !section.footer.isEmpty {
                section.footer.font(.footnote).foregroundStyle(Color(.muted))
            }
        }
    }
}

struct Separator: View {
    var body: some View {
        Rectangle().fill(Color(.border)).frame(height: 1)
    }
}

extension ContainerValues {
    @Entry fileprivate var isOutsideCard = false
}

extension View {
    func outsideCard() -> some View {
        containerValue(\.isOutsideCard, true)
    }

    /// The text of the desktop app: ink, and muted for everything secondary.
    func liftoffText() -> some View {
        font(.subheadline).foregroundStyle(Color(.text), Color(.muted))
    }

    /// The gray box around everything that the user can change.
    func controlBox() -> some View {
        padding(.horizontal, 10).frame(minHeight: 34).background(Color(.control), in: .rect(cornerRadius: 7))
    }
}

/// A button as wide as the cards.
struct WideButtonStyle: ButtonStyle {
    var isPrimary = false

    @Environment(\.isEnabled) private var isEnabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .frame(maxWidth: .infinity, minHeight: 44)
            .foregroundStyle(isPrimary ? Color(.row) : configuration.role == .destructive ? Color(.problem) : Color(.text))
            .background(isPrimary ? Color.accentColor : Color(.control), in: .rect(cornerRadius: 7))
            .opacity(!isEnabled ? 0.45 : configuration.isPressed ? 0.7 : 1)
            .contentShape(.rect)
    }
}

extension View {
    func wideButton(isPrimary: Bool = false) -> some View {
        buttonStyle(WideButtonStyle(isPrimary: isPrimary)).outsideCard()
    }
}

/// A choice between a few options that stay visible.
struct Segments<Value: Hashable>: View {
    let name: LocalizedStringKey
    @Binding var selection: Value
    let options: [(value: Value, name: LocalizedStringKey)]

    var body: some View {
        HStack(spacing: 0) {
            ForEach(options, id: \.value) { option in
                let isSelected = option.value == selection
                Button {
                    selection = option.value
                } label: {
                    Text(option.name)
                        .fontWeight(isSelected ? .medium : .regular)
                        .frame(maxWidth: .infinity, minHeight: 36)
                        .background { if isSelected { Capsule().fill(Color(.raised)).shadow(color: .black.opacity(0.2), radius: 1.5, y: 1) } }
                        .contentShape(.capsule)
                }
                .buttonStyle(.plain)
                .accessibilityAddTraits(isSelected ? .isSelected : [])
            }
        }
        .padding(2)
        .background(Color(.control), in: .capsule)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Text(name))
        .outsideCard()
    }
}

/// A row with a menu of options.
struct ChoiceRow<Value: Hashable>: View {
    let name: LocalizedStringKey
    @Binding var selection: Value
    let options: [(value: Value, name: LocalizedStringKey)]

    var body: some View {
        HStack {
            Text(name)
            Spacer()
            Menu {
                Picker(name, selection: $selection) {
                    ForEach(options, id: \.value) { Text($0.name).tag($0.value) }
                }
            } label: {
                HStack(spacing: 6) {
                    if let shown = options.first(where: { $0.value == selection }) { Text(shown.name) }
                    Image(systemName: "chevron.down").font(.caption2.weight(.semibold))
                }
                .foregroundStyle(Color(.text))
                .controlBox()
            }
            .accessibilityLabel(Text(name))
        }
    }
}

/// The most important numbers side by side.
struct ResultGrid: View {
    let results: [(term: Term, value: String)]

    var body: some View {
        LazyVGrid(columns: [GridItem(.adaptive(minimum: 96), spacing: 10, alignment: .bottomLeading)], alignment: .leading, spacing: 12) {
            ForEach(results, id: \.term) { result in
                VStack(alignment: .leading, spacing: 1) {
                    TermLabel(term: result.term).font(.caption).foregroundStyle(Color(.muted))
                    Text(result.value).font(.title3.weight(.semibold)).monospacedDigit().minimumScaleFactor(0.5).lineLimit(1)
                }
                .accessibilityElement(children: .combine)
            }
        }
        .padding(.vertical, 6)
    }
}
