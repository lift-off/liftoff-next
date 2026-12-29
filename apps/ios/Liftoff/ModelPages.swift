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
    let tour: Tour

    @State private var isKeyboardShown = false
    /// On an iPad, digits come from a small window that is not a keyboard to the system.
    @State private var isTyping = false
    /// Without a keyboard, so that typing does not move the pages.
    @State private var wholeSize: CGSize?
    @State private var visited: Set<ModelPage> = []
    @State private var helpSubject = ModelPage.help.helpSubject

    var body: some View {
        GeometryReader { area in
            let size = wholeSize ?? area.size
            let isBeside = size.width > min(700, size.height)
            let barStyle = !isBeside ? PageBar.Style.bottom : size.width > 1000 ? .wide : .narrow
            let layout = isBeside ? AnyLayout(HStackLayout(spacing: 0)) : AnyLayout(VStackLayout(spacing: 0))
            layout {
                if isBeside {
                    PageBar(page: $page, style: barStyle, shown: tour.shownButton)
                    edge.frame(width: 1)
                }
                pages
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .environment(\.isDrawingBeside, size.width - (barStyle.width ?? 0) > size.height)
                if !isBeside {
                    edge.frame(height: 1)
                    PageBar(page: $page, style: barStyle, shown: tour.shownButton)
                }
            }
        }
        .environment(\.shownTourTarget, tour.step?.target)
        .overlayPreferenceValue(TourTargets.self) { TourHint(tour: tour, targets: $0, isHidden: isKeyboardShown || isTyping) { page = .design } }
        .onGeometryChange(for: CGSize.self, of: \.size) { if !isKeyboardShown || $0.width != wholeSize?.width { wholeSize = $0 } }
        .onReceive(NotificationCenter.default.publisher(for: UIResponder.keyboardWillShowNotification)) { _ in isKeyboardShown = true }
        .onReceive(NotificationCenter.default.publisher(for: UIResponder.keyboardWillHideNotification)) { _ in isKeyboardShown = false }
        .onReceive(NotificationCenter.default.publisher(for: UITextField.textDidBeginEditingNotification)) { _ in isTyping = true }
        .onReceive(NotificationCenter.default.publisher(for: UITextField.textDidEndEditingNotification)) { _ in isTyping = false }
        .onChange(of: tour.step?.page) { if let page = tour.step?.page { self.page = page } }
        .onChange(of: page, initial: true) { before, _ in
            visited.insert(page)
            tour.follow(to: page)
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
                    .transformPreference(TourTargets.self) { if lasting != page { $0 = [:] } }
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
    enum Style {
        case bottom, narrow, wide

        var width: CGFloat? {
            switch self {
            case .bottom: nil
            case .narrow: 96
            case .wide: 200
            }
        }
    }

    @Binding var page: ModelPage
    let style: Style
    /// The bar scrolls to this button.
    let shown: ModelPage?

    var body: some View {
        ScrollViewReader { scroll in
            ScrollView(style == .bottom ? .horizontal : .vertical, showsIndicators: false) {
                let layout = style == .bottom ? AnyLayout(HStackLayout(spacing: 2)) : AnyLayout(VStackLayout(spacing: 4))
                layout {
                    ForEach(ModelPage.allCases, id: \.self) { button($0).tourTarget(.button($0)).id($0) }
                }
                .padding(.horizontal, 8)
                .padding(.vertical, style == .bottom ? 6 : 14)
            }
            .onChange(of: page) { withAnimation { scroll.scrollTo(page) } }
            .onChange(of: shown) { if let shown { withAnimation { scroll.scrollTo(shown) } } }
        }
        .frame(width: style.width)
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
