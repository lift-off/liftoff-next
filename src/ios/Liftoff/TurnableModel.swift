import SwiftUI

/// The model in 3D. It begins as a plan from above and rises from the paper. Fingers turn and enlarge it.
struct TurnableModel: View {
    let solid: Solid
    var marginPoints = 16.0
    var hasShadow = true

    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var motion = ModelMotion()
    @State private var isMoving = true

    var body: some View {
        TimelineView(.animation(paused: !isMoving)) { timeline in
            Canvas { context, size in
                draw(motion.pose(at: timeline.date), in: context, size)
            }
            .onChange(of: timeline.date) { _, now in
                if motion.isResting(at: now) { isMoving = false }
            }
        }
        .contentShape(.rect)
        .gesture(turning.simultaneously(with: enlarging))
        .onTapGesture(count: 2) {
            motion.goHome(at: .now, isAnimated: !reduceMotion)
            isMoving = true
        }
        .onAppear {
            motion.begin(with: solid, at: .now, isAnimated: !reduceMotion)
            isMoving = true
        }
        .onChange(of: solid) {
            motion.change(to: solid, at: .now, isAnimated: !reduceMotion)
            isMoving = true
        }
        .accessibilityElement()
        .accessibilityLabel("Model in 3D")
        .accessibilityHint("Fuselage, vertical tail and dihedral of the wing are assumed. The calculation does not use them.")
    }

    private var turning: some Gesture {
        DragGesture()
            .onChanged { drag in
                motion.turn(by: drag.translation, at: .now)
                isMoving = true
            }
            .onEnded { drag in
                motion.release(with: reduceMotion ? .zero : drag.velocity, at: .now)
                isMoving = true
            }
    }

    private var enlarging: some Gesture {
        MagnifyGesture()
            .onChanged { pinch in
                motion.enlarge(by: pinch.magnification)
                isMoving = true
            }
            .onEnded { _ in motion.endEnlarging() }
    }

    private func draw(_ pose: ModelMotion.Pose, in context: GraphicsContext, _ size: CGSize) {
        guard let solid = pose.solid else { return }
        let drawing = ModelDrawing(solid, camera: pose.camera)
        let bounds = drawing.bounds
        let halfSpanMm = solid.parts.flatMap(\.faces).flatMap(\.corners).map(\.rightMm).max() ?? 0
        // The wingspan sets the size, so that the model does not grow and shrink while it turns.
        let scale = min((size.width - 2 * marginPoints) / (2 * halfSpanMm), (size.height - 2 * marginPoints) / bounds.height) * pose.zoom
        guard scale > 0, scale.isFinite else { return }
        let placement = CGAffineTransform(translationX: size.width / 2, y: size.height / 2)
            .scaledBy(x: scale, y: scale)
            .translatedBy(x: -bounds.midX, y: -bounds.midY)

        if pose.solidity > 0 {
            if hasShadow { drawing.drawShadow(in: context, placement, opacity: 0.22 * pose.solidity) }
            var shaded = context
            shaded.opacity = pose.solidity
            shaded.drawLayer { drawing.draw(in: $0, placement) }
        }
        if pose.solidity < 1 {
            drawing.drawEdges(in: context, placement, share: pose.drawnShare, opacity: 1 - pose.solidity)
            drawSpan(of: bounds, halfSpanMm, in: context, placement, opacity: pose.dimensionOpacity)
        }
        var axis = context
        axis.opacity = pose.drawnShare
        drawing.drawAxis(in: axis, placement)
    }

    /// The dimension line of the plan.
    private func drawSpan(of bounds: CGRect, _ halfSpanMm: Double, in context: GraphicsContext, _ placement: CGAffineTransform, opacity: Double) {
        guard opacity > 0 else { return }
        var context = context
        context.opacity = opacity
        let frame = bounds.applying(placement)
        let y = frame.maxY - frame.height * 0.3
        let line = Path { path in
            path.addLines([CGPoint(x: frame.minX, y: y), CGPoint(x: frame.maxX, y: y)])
            for x in [frame.minX, frame.maxX] {
                path.addLines([CGPoint(x: x, y: y - 6), CGPoint(x: x, y: y + 6)])
                path.addLines([CGPoint(x: x - 4, y: y + 4), CGPoint(x: x + 4, y: y - 4)])
            }
        }
        context.stroke(line, with: .color(Color(.mutedInk)), lineWidth: 0.8)
        let text = Text((2 * halfSpanMm).text(unit: "mm")).font(.footnote.weight(.semibold)).foregroundStyle(Color(.ink))
        context.draw(text, at: CGPoint(x: frame.minX + frame.width * 0.25, y: y - 11))
    }
}

/// How the model moves: the beginning, the fingers, the swing after them and changes of its shape.
@MainActor
final class ModelMotion {
    struct Pose {
        var solid: Solid?
        var camera = Camera.usual
        var zoom = 1.0
        /// 0 for lines on paper, 1 for the shaded model.
        var solidity = 1.0
        /// How much of the plan is drawn.
        var drawnShare = 1.0
        var dimensionOpacity = 0.0
    }

    private struct Move {
        let start: Date
        let seconds: Double

        /// Starts and ends softly.
        func share(at now: Date) -> Double {
            let linear = min(1, max(0, now.timeIntervalSince(start) / seconds))
            return linear * linear * (3 - 2 * linear)
        }

        func isOver(at now: Date) -> Bool { now.timeIntervalSince(start) >= seconds }
    }

    private static let radiansPerPoint = 0.01
    private static let swingSeconds = 0.55
    private static let zooms = 1.0...6.0

    private var solid: Solid?
    private var formerSolid: Solid?
    private var camera = Camera.usual
    private var zoom = 1.0

    private var plan: Move?
    private var rise: Move?
    private var reshaping: Move?
    private var homeward: (move: Move, camera: Camera, zoom: Double)?
    private var swing: (start: Date, turn: Double, tilt: Double)?
    private var held: Camera?
    private var heldZoom: Double?

    func begin(with solid: Solid, at now: Date, isAnimated: Bool) {
        guard self.solid == nil else { return }
        self.solid = solid
        guard isAnimated else { return }
        plan = Move(start: now.addingTimeInterval(0.2), seconds: 1.3)
        rise = Move(start: now.addingTimeInterval(1.7), seconds: 1.5)
    }

    func change(to solid: Solid, at now: Date, isAnimated: Bool) {
        formerSolid = isAnimated ? shape(at: now) : nil
        self.solid = solid
        reshaping = isAnimated ? Move(start: now, seconds: 0.45) : nil
    }

    func turn(by translation: CGSize, at now: Date) {
        let from = held ?? pose(at: now).camera
        if held == nil { settle(at: now) }
        held = from
        camera = Self.limited(turn: from.turn - translation.width * Self.radiansPerPoint, tilt: from.tilt + translation.height * Self.radiansPerPoint)
    }

    func release(with velocity: CGSize, at now: Date) {
        held = nil
        swing = (now, -velocity.width * Self.radiansPerPoint, velocity.height * Self.radiansPerPoint)
    }

    func enlarge(by factor: Double) {
        let from = heldZoom ?? zoom
        heldZoom = from
        zoom = min(Self.zooms.upperBound, max(Self.zooms.lowerBound, from * factor))
    }

    func endEnlarging() {
        heldZoom = nil
    }

    func goHome(at now: Date, isAnimated: Bool) {
        settle(at: now)
        let turns = ((camera.turn - Camera.usual.turn) / (2 * .pi)).rounded() * 2 * .pi
        let from = Camera(turn: camera.turn - turns, tilt: camera.tilt)
        homeward = isAnimated ? (Move(start: now, seconds: 0.6), from, zoom) : nil
        camera = .usual
        zoom = 1
    }

    func isResting(at now: Date) -> Bool {
        let isSwinging = swing.map { now.timeIntervalSince($0.start) < 6 * Self.swingSeconds } ?? false
        let moves = [plan, rise, reshaping, homeward?.move].compactMap { $0 }
        return held == nil && heldZoom == nil && !isSwinging && moves.allSatisfy { $0.isOver(at: now) }
    }

    func pose(at now: Date) -> Pose {
        var pose = Pose(solid: shape(at: now), camera: camera, zoom: zoom)
        if let swing {
            // The speed fades out exponentially.
            let way = Self.swingSeconds * (1 - exp(-max(0, now.timeIntervalSince(swing.start)) / Self.swingSeconds))
            pose.camera = Self.limited(turn: camera.turn + swing.turn * way, tilt: camera.tilt + swing.tilt * way)
        }
        if let homeward {
            let share = homeward.move.share(at: now)
            pose.camera = homeward.camera.moved(to: camera, by: share)
            pose.zoom = homeward.zoom + (zoom - homeward.zoom) * share
        }
        if let plan, let rise {
            let risen = rise.share(at: now)
            pose.camera = Camera.fromAbove.moved(to: pose.camera, by: risen)
            pose.solidity = risen
            pose.drawnShare = plan.share(at: now)
            pose.dimensionOpacity = max(0, pose.drawnShare * 2 - 1) * max(0, 1 - 3 * risen)
        }
        return pose
    }

    /// Ends all movements where they are.
    private func settle(at now: Date) {
        let pose = pose(at: now)
        (camera, zoom) = (pose.camera, pose.zoom)
        (plan, rise, homeward, swing) = (nil, nil, nil, nil)
    }

    private func shape(at now: Date) -> Solid? {
        guard let solid, let formerSolid, let reshaping, !reshaping.isOver(at: now) else { return solid }
        return formerSolid.moved(to: solid, by: reshaping.share(at: now)) ?? solid
    }

    private static func limited(turn: Double, tilt: Double) -> Camera {
        Camera(turn: turn, tilt: min(1.5, max(-0.3, tilt)))
    }
}

extension Solid {
    /// A shape in between, or nothing if the two are built differently.
    func moved(to other: Solid, by share: Double) -> Solid? {
        guard parts.map({ $0.faces.map(\.corners.count) }) == other.parts.map({ $0.faces.map(\.corners.count) }) else { return nil }
        var moved = other
        for part in parts.indices {
            for face in parts[part].faces.indices {
                for corner in parts[part].faces[face].corners.indices {
                    let (from, to) = (parts[part].faces[face].corners[corner], other.parts[part].faces[face].corners[corner])
                    moved.parts[part].faces[face].corners[corner] = Corner(
                        rightMm: from.rightMm + (to.rightMm - from.rightMm) * share,
                        backMm: from.backMm + (to.backMm - from.backMm) * share,
                        upMm: from.upMm + (to.upMm - from.upMm) * share
                    )
                }
            }
        }
        return moved
    }
}
