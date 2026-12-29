import SwiftUI

/// The views of a model, in the order of the desktop app.
enum ModelPage: CaseIterable {
    case design, form, balance, performance, testFlight, airfoils, spar, wingJoiner, comparison, reports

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
        }
    }

    /// The first page of the help, for everything outside a model.
    static let firstHelpSubject = "first-steps"

    /// These keep their state while the user looks at another page.
    fileprivate static let lasting: [ModelPage] = [.design, .testFlight]
}

/// Where the user changes the page.
enum PageNavigation {
    /// The areas in a bar below, the pages of the area above. For a phone.
    case tabs
    /// The same with the areas at the side. For a phone on its side.
    case tabsBeside
    /// The sidebar of the desktop app.
    case sidebar

    init(for size: CGSize) {
        self = size.width <= min(700, size.height) ? .tabs : size.height < 500 ? .tabsBeside : .sidebar
    }

    var barWidth: CGFloat {
        switch self {
        case .tabs: 0
        case .tabsBeside: 96
        case .sidebar: 200
        }
    }
}

/// The pages with their bars in the blue of a blueprint. The bars of the system would be made of glass.
struct ModelPages: View {
    let model: ModelContext
    @Binding var page: ModelPage
    @Binding var navigation: PageNavigation
    let tour: Tour
    let sidebar: SidebarActions

    @State private var isKeyboardShown = false
    /// On an iPad, digits come from a small window that is not a keyboard to the system.
    @State private var isTyping = false
    /// Without a keyboard, so that typing does not move the pages.
    @State private var wholeSize: CGSize?
    @State private var visited: Set<ModelPage> = []

    var body: some View {
        GeometryReader { area in
            let size = wholeSize ?? area.size
            let navigation = PageNavigation(for: size)
            let layout = navigation == .tabs ? AnyLayout(VStackLayout(spacing: 0)) : AnyLayout(HStackLayout(spacing: 0))
            layout {
                switch navigation {
                case .tabs: EmptyView()
                case .tabsBeside: AreaBar(page: $page, isBeside: true).frame(width: navigation.barWidth)
                case .sidebar: ModelSidebar(model: model, page: $page, actions: sidebar).frame(width: navigation.barWidth).ignoresSafeArea(.keyboard)
                }
                if navigation != .tabs { edge.frame(width: 1) }
                VStack(spacing: 0) {
                    if navigation != .sidebar { PagePicker(page: $page) }
                    pages.frame(maxWidth: .infinity, maxHeight: .infinity)
                }
                .environment(\.isDrawingBeside, size.width - navigation.barWidth > size.height)
                if navigation == .tabs {
                    edge.frame(height: 1)
                    AreaBar(page: $page, isBeside: false)
                }
            }
            .onChange(of: navigation, initial: true) { self.navigation = navigation }
        }
        .environment(\.shownTourTarget, tour.step?.target)
        .overlayPreferenceValue(TourTargets.self) { TourHint(tour: tour, targets: $0, isHidden: isKeyboardShown || isTyping) { page = .design } }
        .onGeometryChange(for: CGSize.self, of: \.size) { size in
            // The keyboard takes its room before the system says that it is there.
            let isForKeyboard = (isTyping || isKeyboardShown) && size.width == wholeSize?.width && size.height < wholeSize?.height ?? 0
            if !isForKeyboard { wholeSize = size }
        }
        .onReceive(NotificationCenter.default.publisher(for: UIResponder.keyboardWillShowNotification)) { _ in isKeyboardShown = true }
        .onReceive(NotificationCenter.default.publisher(for: UIResponder.keyboardWillHideNotification)) { _ in isKeyboardShown = false }
        .onReceive(NotificationCenter.default.publisher(for: UITextField.textDidBeginEditingNotification)) { _ in isTyping = true }
        .onReceive(NotificationCenter.default.publisher(for: UITextField.textDidEndEditingNotification)) { _ in isTyping = false }
        .onChange(of: tour.step?.page) { if let page = tour.step?.page { self.page = page } }
        .onChange(of: page, initial: true) {
            visited.insert(page)
            tour.follow(to: page)
        }
    }

    /// In the dark, the drawing is as blue as the bars.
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
        }
    }
}
