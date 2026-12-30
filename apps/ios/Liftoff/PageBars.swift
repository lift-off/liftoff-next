import SwiftUI

/// The pages of a model in the order of the work. A phone has no room for all pages at once.
enum PageArea: CaseIterable {
    case draft, flight, building, output

    var name: LocalizedStringKey {
        switch self {
        case .draft: "Draft"
        case .flight: "Flight"
        case .building: "Build"
        case .output: "Output"
        }
    }

    var pages: [ModelPage] {
        switch self {
        case .draft: [.design, .form, .airfoils]
        case .flight: [.balance, .performance, .testFlight]
        case .building: [.spar, .wingJoiner]
        case .output: [.reports, .comparison]
        }
    }

    var icon: ImageResource {
        switch self {
        case .draft: .iconDesign
        case .flight: .iconTestFlight
        case .building: .iconSpar
        case .output: .iconReports
        }
    }

    static func of(_ page: ModelPage) -> PageArea {
        allCases.first { $0.pages.contains(page) }!
    }
}

/// The areas as tabs. Each one opens the page that the user saw there last.
struct AreaBar: View {
    @Binding var page: ModelPage
    let isBeside: Bool

    @State private var lastPages: [PageArea: ModelPage] = [:]

    var body: some View {
        let layout = isBeside ? AnyLayout(VStackLayout(spacing: 4)) : AnyLayout(HStackLayout(spacing: 2))
        layout {
            ForEach(PageArea.allCases, id: \.self) { button($0) }
            if isBeside { Spacer(minLength: 0) }
        }
        .padding(.horizontal, 8)
        .padding(.vertical, 6)
        .background { Color(.rail).ignoresSafeArea() }
        .onChange(of: page, initial: true) { lastPages[.of(page)] = page }
    }

    private func button(_ area: PageArea) -> some View {
        let isSelected = area == .of(page)
        return Button {
            page = lastPages[area] ?? area.pages[0]
        } label: {
            VStack(spacing: 3) {
                Image(area.icon)
                Text(area.name).font(.caption2).fontWeight(isSelected ? .semibold : .regular).lineLimit(1)
            }
            .foregroundStyle(.white.opacity(isSelected ? 1 : 0.7))
            .frame(maxWidth: .infinity, minHeight: 50)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(isSelected ? .isSelected : [])
    }
}

/// The pages of the shown area.
struct PagePicker: View {
    @Binding var page: ModelPage

    var body: some View {
        HStack(spacing: 2) {
            ForEach(PageArea.of(page).pages, id: \.self) { shown in
                let isSelected = shown == page
                Button { page = shown } label: {
                    Text(shown.name)
                        .font(.subheadline)
                        .fontWeight(isSelected ? .semibold : .medium)
                        .lineLimit(1)
                        .minimumScaleFactor(0.75)
                        .foregroundStyle(isSelected ? Color(.rail) : .white)
                        .padding(.horizontal, 6)
                        .frame(maxWidth: .infinity, minHeight: 32)
                        .background(.white.opacity(isSelected ? 1 : 0), in: .rect(cornerRadius: 7))
                        .padding(.vertical, 6)
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityAddTraits(isSelected ? .isSelected : [])
                .tourTarget(.button(shown))
            }
        }
        .padding(.horizontal, 2)
        .background { RoundedRectangle(cornerRadius: 9).fill(.white.opacity(0.15)).padding(.vertical, 4) }
        .padding(.horizontal, 14)
        .padding(.bottom, 4)
        .background(Color(.rail))
    }
}

struct SidebarActions {
    let showModels: () -> Void
    let rename: (String) -> Void
    let showVariant: (String) -> Void
}

/// The same as in the desktop app, in the same order.
struct ModelSidebar: View {
    let model: ModelContext
    @Binding var page: ModelPage
    let actions: SidebarActions

    @State private var name = ""
    @FocusState private var isNaming: Bool

    /// Without the airfoils, which stay at the bottom.
    static let sections: [(area: PageArea, pages: [ModelPage])] = [
        (.draft, [.design, .form]), (.flight, [.balance, .performance, .testFlight]), (.building, [.spar, .wingJoiner]), (.output, [.comparison, .reports]),
    ]

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            button("Models", icon: .iconModels, isSelected: false, action: actions.showModels)
            line
            ScrollViewReader { scroll in
                ScrollView(showsIndicators: false) {
                    VStack(alignment: .leading, spacing: 2) {
                        nameField
                        variantRow
                        ForEach(Self.sections, id: \.area) { section in
                            heading(section.area)
                            ForEach(section.pages, id: \.self) { pageButton($0).id($0) }
                        }
                    }
                }
                .scrollBounceBehavior(.basedOnSize)
                .onChange(of: page) { withAnimation { scroll.scrollTo(page) } }
            }
            modeNote
            line
            pageButton(.airfoils)
        }
        .padding(.horizontal, 10)
        .padding(.top, 6)
        .padding(.bottom, 10)
        .foregroundStyle(.white)
        .background { Color(.rail).ignoresSafeArea() }
    }

    private var line: some View {
        Rectangle().fill(.white.opacity(0.18)).frame(height: 1).padding(.vertical, 8)
    }

    private func heading(_ area: PageArea) -> some View {
        Text(area.name)
            .font(.caption)
            .fontWeight(.semibold)
            .opacity(0.7)
            .padding(.horizontal, 8)
            .padding(.top, 6)
            .accessibilityAddTraits(.isHeader)
    }

    private var nameField: some View {
        TextField("Name", text: $name)
            .font(.headline)
            .tint(.white)
            .focused($isNaming)
            .submitLabel(.done)
            .accessibilityLabel("Name of the model")
            .padding(.leading, 8)
            .padding(.trailing, 28)
            .frame(minHeight: 40)
            .background(.white.opacity(isNaming ? 0.15 : 0), in: .rect(cornerRadius: 7))
            .overlay(alignment: .trailing) {
                Image(systemName: "pencil").font(.footnote).opacity(0.7).padding(.trailing, 8).accessibilityHidden(true).allowsHitTesting(false)
            }
            .tourTarget(.name)
            .onChange(of: model.inputs.name, initial: true) { name = model.inputs.name }
            .onChange(of: isNaming) {
                guard !isNaming else { return }
                actions.rename(name)
                // An empty name or one that does not work leaves the old one.
                name = model.inputs.name
            }
    }

    private var variantRow: some View {
        HStack(spacing: 6) {
            Menu {
                Picker("Variant", selection: Binding { model.variant.id } set: { actions.showVariant($0) }) {
                    ForEach(model.inputs.variants, id: \.id) { Text(model.inputs.label(of: $0)).tag($0.id) }
                }
            } label: {
                HStack(spacing: 4) {
                    Text(model.inputs.label(of: model.variant)).lineLimit(1)
                    Spacer(minLength: 0)
                    Image(systemName: "chevron.up.chevron.down").font(.caption2)
                }
                .sidebarBox()
            }
            .accessibilityLabel("Variant")
            .accessibilityValue(model.inputs.label(of: model.variant))
            Button(action: model.editVariants) { Image(systemName: "ellipsis").sidebarBox() }
                .accessibilityLabel("Model and Variants…")
        }
        .font(.subheadline)
        .buttonStyle(.plain)
        .padding(.horizontal, 8)
    }

    private var modeNote: some View {
        Button(action: model.editVariants) {
            Text(model.mode == .classic ? "Calculation mode: Classic" : "Calculation mode: New")
                .font(.caption)
                .fontWeight(model.mode == .classic ? .semibold : .regular)
                .opacity(model.mode == .classic ? 1 : 0.7)
                .padding(.horizontal, 8)
                .frame(maxWidth: .infinity, minHeight: 36, alignment: .leading)
                .contentShape(.rect)
        }
        .buttonStyle(.plain)
    }

    private func pageButton(_ shown: ModelPage) -> some View {
        button(shown.name, icon: shown.icon, isSelected: shown == page) { page = shown }.tourTarget(.button(shown))
    }

    private func button(_ name: LocalizedStringKey, icon: ImageResource, isSelected: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            HStack(spacing: 10) {
                Image(icon)
                Text(name).font(.subheadline).fontWeight(isSelected ? .semibold : .regular).lineLimit(1).minimumScaleFactor(0.75)
            }
            .padding(.horizontal, 8)
            .frame(maxWidth: .infinity, minHeight: 40, alignment: .leading)
            .background(.white.opacity(isSelected ? 0.2 : 0), in: .rect(cornerRadius: 7))
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(isSelected ? .isSelected : [])
    }
}

private extension View {
    func sidebarBox() -> some View {
        padding(.horizontal, 10).frame(minHeight: 34).foregroundStyle(.white).background(.white.opacity(0.15), in: .rect(cornerRadius: 7))
    }
}
