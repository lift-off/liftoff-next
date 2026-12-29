import SwiftUI

/// Where the viewer stands. The model turns around its vertical axis and tilts towards the viewer.
struct Camera: Equatable {
    var turn: Double
    var tilt: Double

    static let usual = Camera(turn: 2.55, tilt: 0.5)
    static let fromAbove = Camera(turn: 0, tilt: .pi / 2)

    func moved(to other: Camera, by share: Double) -> Camera {
        Camera(turn: turn + (other.turn - turn) * share, tilt: tilt + (other.tilt - tilt) * share)
    }
}

/// The model as shaded faces in millimeters. The leading edge of the wing root is at the origin.
struct ModelDrawing {
    private struct Part {
        let outline: Path
        let shades: [(color: Color, path: Path)]
    }

    private typealias Vector = SIMD3<Double>

    private static let light = Vector(-0.45, -0.5, 0.74)
    private static let ambientLight = 0.3
    private static let shadeCount = 24

    private let parts: [Part]
    private let camera: Camera
    private let axis: Path
    private let shadow: Path
    let bounds: CGRect

    init(_ solid: Solid, camera: Camera) {
        self.camera = camera
        let turned = solid.parts.map { part in
            part.faces.map { face in (corners: face.corners.map { Self.turned($0, by: camera) }, isCanopy: face.isCanopy) }
        }
        let depth = { (faces: [(corners: [Vector], isCanopy: Bool)]) in
            let depths = faces.flatMap { $0.corners.map(\.z) }
            return depths.reduce(0, +) / Double(depths.count)
        }
        let backsMm = solid.parts.flatMap(\.faces).flatMap(\.corners).map(\.backMm)
        let (noseMm, endMm) = (backsMm.min() ?? 0, backsMm.max() ?? 0)
        axis = Path { path in
            path.addLines([noseMm * 1.12, endMm - noseMm * 0.12].map { mm in
                let end = Self.turned(Corner(rightMm: 0, backMm: mm, upMm: 0), by: camera)
                return CGPoint(x: end.x, y: end.y)
            })
        }
        shadow = Self.shadow(of: solid, camera: camera)
        parts = turned.map { (faces: $0, depth: depth($0)) }.sorted { $0.depth < $1.depth }.map { Self.part($0.faces) }
        bounds = parts.reduce(CGRect.null) { $0.union($1.outline.boundingRect) }
    }

    /// As large as fits.
    func placement(in size: CGSize, marginPoints: Double) -> CGAffineTransform {
        let scale = min((size.width - 2 * marginPoints) / bounds.width, (size.height - 2 * marginPoints) / bounds.height)
        return CGAffineTransform(translationX: size.width / 2, y: size.height / 2)
            .scaledBy(x: scale, y: scale)
            .translatedBy(x: -bounds.midX, y: -bounds.midY)
    }

    /// Where a point on the axis of the fuselage appears.
    func point(behindRootMm: Double) -> CGPoint {
        let point = Self.turned(Corner(rightMm: 0, backMm: behindRootMm, upMm: 0), by: camera)
        return CGPoint(x: point.x, y: point.y)
    }

    func drawAxis(in context: GraphicsContext, _ placement: CGAffineTransform) {
        context.stroke(axis.applying(placement), with: .color(Color(.mark)), style: .init(lineWidth: 1, dash: [14, 5, 3, 5]))
    }

    /// The shadow on a table below the model.
    func drawShadow(in context: GraphicsContext, _ placement: CGAffineTransform, opacity: Double) {
        var context = context
        context.addFilter(.blur(radius: 7))
        context.fill(shadow.applying(placement), with: .color(Color(.outline).opacity(opacity)))
    }

    /// All edges as thin lines, of which only the first share is drawn yet.
    func drawEdges(in context: GraphicsContext, _ placement: CGAffineTransform, share: Double, opacity: Double) {
        for part in parts {
            let edges = part.outline.applying(placement)
            context.stroke(share < 1 ? edges.trimmedPath(from: 0, to: share) : edges, with: .color(Color(.ink).opacity(opacity)), lineWidth: 0.7)
        }
    }

    func draw(in context: GraphicsContext, _ placement: CGAffineTransform) {
        for part in parts {
            context.stroke(part.outline.applying(placement), with: .color(Color(.outline)), style: .init(lineWidth: 2, lineJoin: .round))
            for (color, path) in part.shades {
                let placed = path.applying(placement)
                context.fill(placed, with: .color(color))
                // Closes the thin gaps between neighbors.
                context.stroke(placed, with: .color(color), lineWidth: 0.5)
            }
        }
    }

    /// Right, down and towards the eye.
    private static func turned(_ corner: Corner, by camera: Camera) -> Vector {
        let depth = corner.rightMm * sin(camera.turn) + corner.backMm * cos(camera.turn)
        return Vector(
            corner.rightMm * cos(camera.turn) - corner.backMm * sin(camera.turn),
            depth * sin(camera.tilt) - corner.upMm * cos(camera.tilt),
            depth * cos(camera.tilt) + corner.upMm * sin(camera.tilt)
        )
    }

    private static func shadow(of solid: Solid, camera: Camera) -> Path {
        let corners = solid.parts.flatMap(\.faces).flatMap(\.corners)
        let depthMm = (corners.map(\.rightMm).max() ?? 0) * 0.3
        return Path { path in
            for face in solid.parts.flatMap(\.faces) {
                let flat = face.corners.map { turned(Corner(rightMm: $0.rightMm, backMm: $0.backMm, upMm: -depthMm), by: camera) }
                // One side is enough. Both together would cancel out.
                guard normal(of: flat).z > 0 else { continue }
                path.addLines(flat.map { CGPoint(x: $0.x, y: $0.y) })
                path.closeSubpath()
            }
        }
    }

    private static func part(_ faces: [(corners: [Vector], isCanopy: Bool)]) -> Part {
        var outline = Path()
        var shades: [Int: Path] = [:]
        for (corners, isCanopy) in faces {
            let normal = normal(of: corners)
            guard normal.z > 0 else { continue }
            let length = (normal * normal).sum().squareRoot()
            let brightness = min(1, ambientLight + (1 - ambientLight) * max(0, (normal * light).sum() / length))
            let shade = Int((brightness * Double(shadeCount)).rounded()) + (isCanopy ? shadeCount + 1 : 0)
            var face = Path()
            face.addLines(corners.map { CGPoint(x: $0.x, y: $0.y) })
            face.closeSubpath()
            shades[shade, default: Path()].addPath(face)
            outline.addPath(face)
        }
        return Part(outline: outline, shades: shades.sorted { $0.key < $1.key }.map { (colors[$0.key], $0.value) })
    }

    /// First the shades of the model, then the ones of the canopy.
    private static let colors: [Color] = [(Color(.modelDark), Color(.modelLight)), (Color(.canopyDark), Color(.canopyLight))]
        .flatMap { dark, light in (0...shadeCount).map { dark.mix(with: light, by: Double($0) / Double(shadeCount)) } }

    /// Newell's method.
    private static func normal(of corners: [Vector]) -> Vector {
        zip(corners, corners.dropFirst() + corners.prefix(1)).reduce(into: Vector()) { sum, edge in
            let (a, b) = edge
            sum += Vector((a.y - b.y) * (a.z + b.z), (a.z - b.z) * (a.x + b.x), (a.x - b.x) * (a.y + b.y))
        }
    }
}
