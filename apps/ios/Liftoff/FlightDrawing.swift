import SwiftUI

/// The flight from the side. The model flies along its path.
struct FlightDrawing: View {
    let solid: Solid
    let centerOfGravityMm: Double
    let result: TestFlightResult?
    /// From `resultsForPages`, after a crash.
    let crashedModel: String?
    /// Every new number starts the flight again.
    let flightNumber: Int
    let isShown: Bool

    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var begin = Date.distantPast
    @State private var hasLanded = true
    /// A new flight starts a moment after its number changed.
    @State private var landedFlight = 0
    /// Made only once. A default value would make a web view for every change of this view.
    @State private var crashPage: WebPage?
    /// The page then shows the model, too.
    @State private var isCrashShown = false

    /// Nobody wants to wait for a real glide.
    private static let speedUp = 2.0
    private static let ghostEveryS = 3.0
    /// Nearly from the side, so that the wing stays visible.
    private static let camera = Camera(turn: .pi / 2 - 0.3, tilt: 0.22)

    private var points: [FlightPoint] { result?.flight?.points ?? [] }

    var body: some View {
        let glider = ModelDrawing(solid, camera: Self.camera)
        GeometryReader { area in
            let topInset = area.safeAreaInsets.top
            TimelineView(.animation(paused: hasLanded || !isShown)) { timeline in
                Canvas { context, fullSize in
                    let size = CGSize(width: fullSize.width, height: fullSize.height - topInset)
                    context.translateBy(x: 0, y: topInset)
                    let scale = scale(for: size)
                    drawGround(in: context, scale, above: topInset)
                    drawPaths(in: context, scale)
                    guard let first = points.first, let last = points.last else { return }
                    var next = first.timeS
                    for point in points where point.timeS >= next {
                        draw(glider, at: point, in: context, scale, opacity: 0.22)
                        next += Self.ghostEveryS
                    }
                    let time = hasLanded ? last.timeS : timeline.date.timeIntervalSince(begin) * Self.speedUp
                    if !isCrashShown { draw(glider, at: points.position(atS: time), in: context, scale, opacity: 1) }
                }
            }
            .ignoresSafeArea(edges: .top)
            if let crashPage {
                WebPageView(page: crashPage, content: crash(in: area.size)).allowsHitTesting(false)
            }
        }
        .overlay(alignment: .topTrailing) { legend }
        .task(id: flightNumber) { await fly() }
        .onAppear {
            guard crashPage == nil else { return }
            let page = WebPage(.crash)
            page.onMessage = { if $0 == "crash" { isCrashShown = hasLanded } }
            crashPage = page
        }
        .accessibilityElement()
        .accessibilityLabel("Test flight from the side")
        .accessibilityValue(result?.flight?.verdict.name ?? "")
    }

    private func scale(for size: CGSize) -> FlightScale {
        FlightScale(size: size, points: points + (result?.fitting?.points ?? []))
    }

    private func crash(in size: CGSize) -> WebPage.Content {
        guard hasLanded, landedFlight == flightNumber, let crashedModel, let last = points.last else { return .init() }
        let scale = scale(for: size)
        let place = scale.point(last.distanceM, 0)
        let landing = Landing(
            flight: flightNumber, x: place.x, groundY: place.y, startX: scale.point(0, 0).x, distanceM: last.distanceM, gliderLength: scale.gliderLength
        )
        return .init(subject: landing.json, results: crashedModel)
    }

    private func fly() async {
        isCrashShown = false
        guard let last = points.last, !reduceMotion else {
            hasLanded = true
            landedFlight = flightNumber
            return
        }
        begin = .now
        hasLanded = false
        try? await Task.sleep(for: .seconds(last.timeS / Self.speedUp))
        if Task.isCancelled { return }
        hasLanded = true
        landedFlight = flightNumber
    }

    private var isFitting: Bool {
        result?.fitting?.decalageDegrees == result?.flight?.decalageDegrees
    }

    private var legend: some View {
        VStack(alignment: .trailing, spacing: 2) {
            if let fitting = result?.fitting, !isFitting {
                legendRow(Text("with fitting decalage \(fitting.decalageDegrees.text(1, unit: "°"))"), Color(.mutedInk), .init(lineWidth: 1.4, dash: [6, 5]))
            }
            if points.contains(where: \.isStalled) {
                legendRow(Text("stalled"), Color(.mark), .init(lineWidth: 3))
            }
        }
        .font(.caption)
        .padding(8)
    }

    private func legendRow(_ name: Text, _ color: Color, _ style: StrokeStyle) -> some View {
        HStack(spacing: 6) {
            name.foregroundStyle(Color(.ink))
            Path { $0.addLines([CGPoint(x: 0, y: 2), CGPoint(x: 28, y: 2)]) }.stroke(color, style: style).frame(width: 28, height: 4)
        }
    }

    private func drawGround(in context: GraphicsContext, _ scale: FlightScale, above topInset: Double) {
        let ground = scale.point(0, 0).y
        let top = -topInset
        for isMajor in [false, true] {
            for step in -20...80 where step.isMultiple(of: 5) == isMajor {
                let (x, y) = (scale.point(5 * Double(step), 0).x, scale.point(0, 5 * Double(step)).y)
                let color = isMajor ? Color(.grid) : Color(.gridMinor)
                line(in: context, CGPoint(x: x, y: top), CGPoint(x: x, y: ground), color)
                if step > 0 { line(in: context, CGPoint(x: 0, y: y), CGPoint(x: scale.size.width, y: y), color) }
            }
        }
        for meters in stride(from: 10.0, through: 40, by: 10) {
            let y = scale.point(0, meters).y
            context.draw(label(meters), at: CGPoint(x: 6, y: y - 7), anchor: .leading)
        }
        for meters in stride(from: 0.0, through: 150, by: 50) {
            let x = scale.point(meters, 0).x
            context.draw(label(meters), at: CGPoint(x: x, y: ground + 11))
        }
        line(in: context, CGPoint(x: 0, y: ground), CGPoint(x: scale.size.width, y: ground), Color(.ink), width: 1.6)
    }

    private func label(_ meters: Double) -> Text {
        Text(meters.text(unit: "m")).font(.caption2).foregroundStyle(Color(.mutedInk))
    }

    private func line(in context: GraphicsContext, _ from: CGPoint, _ to: CGPoint, _ color: Color, width: Double = 1) {
        context.stroke(Path { $0.addLines([from, to]) }, with: .color(color), lineWidth: width)
    }

    private func drawPaths(in context: GraphicsContext, _ scale: FlightScale) {
        if let fitting = result?.fitting, !isFitting {
            context.stroke(path(fitting.points, scale), with: .color(Color(.mutedInk)), style: .init(lineWidth: 1.4, dash: [6, 5]))
        }
        context.stroke(path(points, scale), with: .color(Color(.ink)), lineWidth: 1.8)
        for (from, to) in zip(points, points.dropFirst()) where from.isStalled || to.isStalled {
            context.stroke(path([from, to], scale), with: .color(Color(.mark)), lineWidth: 3)
        }
    }

    private func path(_ points: [FlightPoint], _ scale: FlightScale) -> Path {
        Path { $0.addLines(points.map { scale.point($0.distanceM, $0.heightM) }) }
    }

    /// The center of gravity follows the path.
    private func draw(_ glider: ModelDrawing, at point: FlightPoint, in context: GraphicsContext, _ scale: FlightScale, opacity: Double) {
        var context = context
        context.opacity = opacity
        let place = scale.point(point.distanceM, point.heightM)
        let center = glider.point(behindRootMm: centerOfGravityMm)
        let size = scale.gliderLength / glider.bounds.width
        let placement = CGAffineTransform(translationX: place.x, y: place.y)
            .rotated(by: -point.pitchDegrees * .pi / 180)
            .scaledBy(x: size, y: size)
            .translatedBy(x: -center.x, y: -center.y)
        glider.draw(in: context, placement)
    }
}

/// The same as in `crashpage.ts`.
struct Landing: Encodable {
    let flight: Int
    let x: Double
    let groundY: Double
    let startX: Double
    let distanceM: Double
    let gliderLength: Double

    var json: String { (try? JSONEncoder().encode(self)).map { String(decoding: $0, as: UTF8.self) } ?? "" }
}

extension [FlightPoint] {
    /// Where the model is at a time. The list must not be empty.
    func position(atS timeS: Double) -> FlightPoint {
        guard let next = firstIndex(where: { $0.timeS > timeS }) else { return self[count - 1] }
        guard next > 0 else { return self[0] }
        let (from, to) = (self[next - 1], self[next])
        let share = (timeS - from.timeS) / (to.timeS - from.timeS)
        let mix = { (value: KeyPath<FlightPoint, Double>) in from[keyPath: value] + (to[keyPath: value] - from[keyPath: value]) * share }
        return FlightPoint(timeS: timeS, distanceM: mix(\.distanceM), heightM: mix(\.heightM), pitchDegrees: mix(\.pitchDegrees), isStalled: from.isStalled)
    }
}

/// The same scale for both axes. It shows at least the usual range and height.
private struct FlightScale {
    private static let rangeM = 170.0
    private static let usualHeightM = 44.0

    let size: CGSize
    let gliderLength: Double
    private let pointsPerM: Double
    private let origin: CGPoint

    init(size: CGSize, points: [FlightPoint]) {
        self.size = size
        gliderLength = min(92, max(44, size.width * 0.12))
        let margin = EdgeInsets(top: 20, leading: gliderLength / 2 + 14, bottom: 24, trailing: 16)
        let firstM = min(0, points.map(\.distanceM).min() ?? 0)
        let highestM = max(Self.usualHeightM, (points.map(\.heightM).max() ?? 0) + 2)
        let width = size.width - margin.leading - margin.trailing
        pointsPerM = max(0.1, min(width / (Self.rangeM - firstM), (size.height - margin.top - margin.bottom) / highestM))
        let spare = max(0, width - (Self.rangeM - firstM) * pointsPerM)
        origin = CGPoint(x: margin.leading + spare / 2 - firstM * pointsPerM, y: size.height - margin.bottom)
    }

    func point(_ distanceM: Double, _ heightM: Double) -> CGPoint {
        CGPoint(x: origin.x + distanceM * pointsPerM, y: origin.y - heightM * pointsPerM)
    }
}
