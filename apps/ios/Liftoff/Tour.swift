import SwiftUI

/// What a hint of the tour can point to.
enum TourTarget: Hashable {
    case results, wingspan
    /// Everything beside the drawing.
    case values
    /// In the bar with the pages.
    case button(ModelPage)
}

/// Hints beside the real controls, on every page of a model. The app stays usable all the time.
@MainActor @Observable
final class Tour {
    struct Step {
        /// The step belongs to this page. Without one, it fits every page.
        var page: ModelPage?
        var target: TourTarget?
        let title: LocalizedStringKey
        let text: LocalizedStringKey
    }

    static let steps: [Step] = [
        .init(page: .design, target: .button(.design), title: "This is the design", text: "It is the first step for every model. You only set the rough sizes, Liftoff suggests the rest. Then you refine everything on the other pages in the blue bar."),
        .init(page: .design, title: "Give your model a name", text: "Tap the name at the very top and choose “Rename”. You can change it at any time."),
        .init(page: .design, target: .wingspan, title: "Change the wingspan", text: "For example, type 3000 and tap “Done”. The model grows with it."),
        .init(page: .design, target: .results, title: "The results are here", text: "They follow every change. Measure the center of gravity from the leading edge at the wing root."),
        .init(page: .form, target: .values, title: "Shape: wing and tail", text: "Drag the points in the drawing or type the sizes here. This is where breaks and sweep come in."),
        .init(page: .balance, target: .values, title: "Balance: where the center of gravity belongs", text: "Choose a level here. “Safe” is good-natured, “Speed” is for experienced pilots."),
        .init(page: .performance, title: "Performance: how well it glides", text: "The curves show how fast the model sinks and how far it gets."),
        .init(page: .testFlight, target: .values, title: "Test flight: fly before you build", text: "Move the center of gravity, the decalage and the weight and see what happens. Your model does not change. It may even crash."),
        .init(page: .spar, target: .values, title: "Spar: what carries the wing", text: "Enter the spar width for each section and choose the material. Liftoff calculates how much of it the spar needs."),
        .init(page: .wingJoiner, target: .values, title: "Joiner: if the wing comes apart", text: "A rod connects the wing halves. Choose round or rectangular, Liftoff calculates the size it needs."),
        .init(target: .button(.reports), title: "Reports", text: "“Reports” prints the plan and the numbers for your workshop."),
        .init(target: .button(.airfoils), title: "Airfoils", text: "“Airfoils” lets you search and compare airfoils. The first screen has them too, without a model."),
        .init(target: .button(.help), title: "If something is new to you", text: "“i” next to a number explains it. “Help” opens the page about what you see. You can start this tour again in the menu “…”."),
    ]

    private(set) var index: Int?

    var step: Step? { index.map { Self.steps[$0] } }

    /// The hint points to this button of the bar.
    var shownButton: ModelPage? {
        if case .button(let page) = step?.target { page } else { nil }
    }

    func start() {
        index = 0
    }

    func stop() {
        index = nil
    }

    func move(by count: Int) {
        guard let next = index.map({ $0 + count }) else { return }
        index = Self.steps.indices.contains(next) ? next : nil
    }

    /// Goes along when the user opens another page.
    func follow(to page: ModelPage) {
        guard let step, step.page != nil, step.page != page else { return }
        if let next = Self.steps.firstIndex(where: { $0.page == page || $0.target == .button(page) }) { index = next }
    }

    /// The user did what the hint asks for.
    func wingspanChanged() {
        guard step?.target == .wingspan else { return }
        let index = index
        Task {
            try? await Task.sleep(for: .milliseconds(500))
            if self.index == index { move(by: 1) }
        }
    }

    private static var isRequested = false

    /// The next model that opens starts the tour.
    static func request() {
        isRequested = true
    }

    static func takeRequest() -> Bool {
        defer { isRequested = false }
        return isRequested
    }
}

struct TourTargets: PreferenceKey {
    static let defaultValue: [TourTarget: Anchor<CGRect>] = [:]

    static func reduce(value: inout [TourTarget: Anchor<CGRect>], nextValue: () -> [TourTarget: Anchor<CGRect>]) {
        value.merge(nextValue()) { $1 }
    }
}

extension EnvironmentValues {
    /// Lists scroll to it.
    @Entry var shownTourTarget: TourTarget?
}

extension View {
    func tourTarget(_ target: TourTarget) -> some View {
        // Keeps the targets inside this view.
        transformAnchorPreference(key: TourTargets.self, value: .bounds) { $0[target] = $1 }
            .id(target)
    }
}

/// The card and the ring of the current step.
struct TourHint: View {
    let tour: Tour
    let targets: [TourTarget: Anchor<CGRect>]
    /// The hint waits while the user types.
    let isHidden: Bool
    /// After the last hint.
    let finish: () -> Void

    @Environment(\.accessibilityReduceMotion) private var reducesMotion
    @State private var cardSize = CGSize.zero

    var body: some View {
        GeometryReader { area in
            if let index = tour.index, !isHidden {
                let step = Tour.steps[index]
                let ring = step.target.flatMap { targets[$0] }.map { area[$0].insetBy(dx: -4, dy: -3).intersection(CGRect(origin: .zero, size: area.size).insetBy(dx: 2, dy: 2)) }
                if let ring, !ring.isEmpty {
                    RoundedRectangle(cornerRadius: 11)
                        .strokeBorder(ringColor(of: step), lineWidth: 3)
                        .frame(width: ring.width, height: ring.height)
                        .position(x: ring.midX, y: ring.midY)
                        .allowsHitTesting(false)
                }
                let origin = Self.origin(of: cardSize, beside: ring, in: area.size)
                card(step, index: index)
                    .frame(width: min(320, area.size.width - 24))
                    .onGeometryChange(for: CGSize.self, of: \.size) { cardSize = $0 }
                    .offset(x: origin.x, y: origin.y)
            }
        }
        .animation(reducesMotion ? nil : .snappy, value: tour.index)
    }

    /// The bar is as blue as the ring.
    private func ringColor(of step: Tour.Step) -> Color {
        if case .button = step.target { .white } else { .accentColor }
    }

    private func card(_ step: Tour.Step, index: Int) -> some View {
        let isLast = index == Tour.steps.count - 1
        return VStack(alignment: .leading, spacing: 4) {
            Text("\(index + 1) of \(Tour.steps.count)").font(.caption).foregroundStyle(Color(.muted))
            Text(step.title).font(.headline).accessibilityAddTraits(.isHeader)
            Text(step.text).fixedSize(horizontal: false, vertical: true)
            HStack(spacing: 8) {
                if !isLast { Button("End Tour") { tour.stop() }.foregroundStyle(.tint).frame(minHeight: 44) }
                Spacer(minLength: 0)
                if index > 0 { Button { tour.move(by: -1) } label: { Text("Back").controlBox() } }
                Button { next(isLast: isLast) } label: {
                    Text(isLast ? "Done" : "Continue")
                        .fontWeight(.semibold)
                        .foregroundStyle(Color(.row))
                        .padding(.horizontal, 14)
                        .frame(minHeight: 34)
                        .background(Color.accentColor, in: .rect(cornerRadius: 7))
                }
            }
            .buttonStyle(.plain)
            .padding(.top, 6)
        }
        .liftoffText()
        .padding(.horizontal, 16)
        .padding(.top, 14)
        .padding(.bottom, 8)
        .background(Color(.row), in: .rect(cornerRadius: 14))
        .overlay { RoundedRectangle(cornerRadius: 14).strokeBorder(Color(.border)) }
        .compositingGroup()
        .shadow(color: .black.opacity(0.27), radius: 17, y: 12)
        .accessibilityElement(children: .contain)
    }

    private func next(isLast: Bool) {
        tour.move(by: 1)
        if isLast { finish() }
    }

    /// Never on the ring, as long as there is room for both.
    static func origin(of card: CGSize, beside ring: CGRect?, in area: CGSize) -> CGPoint {
        let (margin, gap) = (12.0, 14.0)
        func clamped(_ x: Double, _ y: Double) -> CGPoint {
            CGPoint(x: max(margin, min(x, area.width - card.width - margin)), y: max(margin, min(y, area.height - card.height - margin)))
        }
        guard let ring, !ring.isEmpty else { return clamped((area.width - card.width) / 2, margin) }
        let x = ring.midX - card.width / 2
        let isAtTheSide = ring.maxX + gap + card.width + margin <= area.width
        if isAtTheSide, ring.minX < 40 { return clamped(ring.maxX + gap, ring.minY) }
        if ring.minY - gap - card.height >= margin { return clamped(x, ring.minY - gap - card.height) }
        if ring.maxY + gap + card.height + margin <= area.height { return clamped(x, ring.maxY + gap) }
        if ring.minX - gap - card.width >= margin { return clamped(ring.minX - gap - card.width, ring.minY) }
        return clamped(isAtTheSide ? ring.maxX + gap : x, area.height)
    }
}
