import SwiftUI

/// The views of a model, in the order of the desktop app.
enum ModelPage: CaseIterable {
    case design, form, balance, performance, testFlight, airfoils, spar, wingJoiner, comparison, reports, help

    var name: LocalizedStringKey {
        switch self {
        case .design: "Design"
        case .form: "Shape"
        case .balance: "Balance"
        case .performance: "Performance"
        case .testFlight: "Test Flight"
        case .airfoils: "Airfoils"
        case .spar: "Spar"
        case .wingJoiner: "Joiner"
        case .comparison: "Compare"
        case .reports: "Reports"
        case .help: "Help"
        }
    }

    var icon: ImageResource {
        switch self {
        case .design: .iconDesign
        case .form: .iconForm
        case .balance: .iconBalance
        case .performance: .iconPerformance
        case .testFlight: .iconTestFlight
        case .airfoils: .iconAirfoils
        case .spar: .iconSpar
        case .wingJoiner: .iconWingJoiner
        case .comparison: .iconComparison
        case .reports: .iconReports
        case .help: .iconHelp
        }
    }

    /// Its page in the help.
    var helpSubject: String {
        switch self {
        case .design: "quick-design"
        case .form: "shape"
        case .balance: "center-of-gravity"
        case .performance: "performance"
        case .testFlight: "test-flight"
        case .airfoils: "airfoils"
        case .spar: "spar"
        case .wingJoiner: "wing-joiner"
        case .comparison: "files#compare"
        case .reports: "reports"
        case .help: "first-steps"
        }
    }

    /// These keep their state while the user looks at another page.
    fileprivate static let lasting: [ModelPage] = [.design, .testFlight]
}

/// The pages with a bar in the blue of a blueprint. The bar of the system would be made of glass.
struct ModelPages: View {
    let model: ModelContext
    @Binding var page: ModelPage

    @State private var visited: Set<ModelPage> = []
    @State private var helpSubject = ModelPage.help.helpSubject

    var body: some View {
        GeometryReader { area in
            let isBeside = area.size.width > min(700, area.size.height)
            let layout = isBeside ? AnyLayout(HStackLayout(spacing: 0)) : AnyLayout(VStackLayout(spacing: 0))
            layout {
                if isBeside {
                    PageBar(page: $page, style: area.size.width > 1000 ? .wide : .narrow)
                    edge.frame(width: 1)
                }
                pages.frame(maxWidth: .infinity, maxHeight: .infinity)
                if !isBeside {
                    edge.frame(height: 1)
                    PageBar(page: $page, style: .bottom)
                }
            }
        }
        .onChange(of: page, initial: true) { before, _ in
            visited.insert(page)
            if page == .help, before != .help { helpSubject = before.helpSubject }
        }
    }

    /// In the dark, the drawing is as blue as the bar.
    private var edge: some View {
        Color.white.opacity(0.18).background(Color(.rail))
    }

    private var pages: some View {
        ZStack {
            ForEach(ModelPage.lasting.filter(visited.contains), id: \.self) { lasting in
                content(of: lasting)
                    .opacity(lasting == page ? 1 : 0)
                    .allowsHitTesting(lasting == page)
                    .accessibilityHidden(lasting != page)
            }
            if !ModelPage.lasting.contains(page) { content(of: page) }
        }
    }

    @ViewBuilder private func content(of page: ModelPage) -> some View {
        switch page {
        case .design: DesignView(model: model)
        case .form: FormView(model: model)
        case .balance: BalanceView(model: model)
        case .performance: PerformanceView(model: model)
        case .testFlight: TestFlightView(model: model, isShown: self.page == .testFlight)
        case .airfoils: AirfoilsView(model: model, place: .wholeWing(of: model.variant)) { self.page = .design }
        case .spar: SparView(model: model)
        case .wingJoiner: WingJoinerView(model: model)
        case .comparison: ComparisonView(model: model)
        case .reports: ReportsView(model: model)
        case .help: HelpView(subject: helpSubject)
        }
    }
}

private struct PageBar: View {
    enum Style { case bottom, narrow, wide }

    @Binding var page: ModelPage
    let style: Style

    var body: some View {
        ScrollViewReader { scroll in
            ScrollView(style == .bottom ? .horizontal : .vertical, showsIndicators: false) {
                let layout = style == .bottom ? AnyLayout(HStackLayout(spacing: 2)) : AnyLayout(VStackLayout(spacing: 4))
                layout {
                    ForEach(ModelPage.allCases, id: \.self) { button($0).id($0) }
                }
                .padding(.horizontal, 8)
                .padding(.vertical, style == .bottom ? 6 : 14)
            }
            .onChange(of: page) { withAnimation { scroll.scrollTo(page) } }
        }
        .frame(width: style == .wide ? 200 : style == .narrow ? 96 : nil)
        .frame(maxHeight: style == .bottom ? 62 : .infinity)
        .background { Color(.rail).ignoresSafeArea() }
    }

    private func button(_ shown: ModelPage) -> some View {
        let isSelected = shown == page
        let layout = style == .wide ? AnyLayout(HStackLayout(spacing: 12)) : AnyLayout(VStackLayout(spacing: 3))
        return Button {
            page = shown
        } label: {
            layout {
                Image(shown.icon)
                Text(shown.name).font(style == .wide ? .subheadline : .caption2).fontWeight(isSelected ? .semibold : .regular).lineLimit(1).minimumScaleFactor(0.75)
            }
            .foregroundStyle(.white.opacity(isSelected ? 1 : 0.82))
            .padding(.horizontal, style == .wide ? 12 : 6)
            .frame(minWidth: style == .bottom ? 70 : nil, maxWidth: style == .bottom ? nil : .infinity, minHeight: style == .wide ? 44 : 50, alignment: style == .wide ? .leading : .center)
            .background(.white.opacity(isSelected ? 0.2 : 0), in: .rect(cornerRadius: 8))
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(isSelected ? .isSelected : [])
    }
}
