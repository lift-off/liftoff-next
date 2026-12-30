import ARKit
import QuickLook
import SceneKit
import SwiftUI

/// Shows the model in its real size in the room, with the viewer of the system.
struct RealSizeButton: View {
    static let isAvailable = ARWorldTrackingConfiguration.isSupported

    let solid: Solid
    let name: String

    @State private var file: URL?
    @State private var isWriting = false

    var body: some View {
        Button {
            isWriting = true
            Task {
                file = await Self.write(solid, name: name)
                isWriting = false
            }
        } label: {
            Label("In Real Size", systemImage: "arkit").controlBox()
        }
        .buttonStyle(.plain)
        .liftoffText()
        .disabled(isWriting)
        .quickLookPreview($file)
    }

    nonisolated private static func write(_ solid: Solid, name: String) async -> URL? {
        let safeName = name.replacing("/", with: "-")
        let url = URL.temporaryDirectory.appending(path: "\(safeName.isEmpty ? "Liftoff" : safeName).usdz")
        try? FileManager.default.removeItem(at: url)
        return solid.scene.write(to: url, options: nil, delegate: nil, progressHandler: nil) ? url : nil
    }
}

extension Solid {
    /// In meters, with the lowest point on the ground.
    var scene: SCNScene {
        let scene = SCNScene()
        let lowestMm = parts.flatMap(\.faces).flatMap(\.corners).map(\.upMm).min() ?? 0
        for part in parts {
            for isCanopy in [false, true] {
                let faces = part.faces.filter { $0.isCanopy == isCanopy }
                guard !faces.isEmpty else { continue }
                let node = SCNNode(geometry: Self.geometry(faces, smoothedWith: part.faces, lowestMm: lowestMm))
                node.geometry?.materials = [Self.material(isCanopy: isCanopy)]
                scene.rootNode.addChildNode(node)
            }
        }
        return scene
    }

    private static func material(isCanopy: Bool) -> SCNMaterial {
        let material = SCNMaterial()
        material.lightingModel = .physicallyBased
        material.diffuse.contents = isCanopy ? UIColor(red: 0.08, green: 0.15, blue: 0.29, alpha: 1) : UIColor(white: 0.95, alpha: 1)
        material.roughness.contents = isCanopy ? 0.08 : 0.3
        material.metalness.contents = 0.0
        return material
    }

    private static func geometry(_ faces: [SolidFace], smoothedWith neighbors: [SolidFace], lowestMm: Double) -> SCNGeometry {
        let place = { (corner: Corner) in SIMD3<Float>(Float(corner.rightMm), Float(corner.upMm - lowestMm), Float(corner.backMm)) / 1000 }
        // Right, up and back turn the other way round than right, back and up.
        let outlines = { (faces: [SolidFace]) in faces.map { $0.corners.reversed().map(place) } }
        var normalsAt: [SIMD3<Int32>: [SIMD3<Float>]] = [:]
        let key = { (point: SIMD3<Float>) in SIMD3<Int32>((point * 100_000).rounded(.toNearestOrEven)) }
        for outline in outlines(neighbors) {
            for point in outline { normalsAt[key(point), default: []].append(normal(of: outline)) }
        }

        var points: [SCNVector3] = []
        var normals: [SCNVector3] = []
        var triangles: [Int32] = []
        for outline in outlines(faces) {
            let own = normal(of: outline)
            guard own != .zero else { continue }
            let first = Int32(points.count)
            for point in outline {
                // Sharp edges stay sharp.
                let sum = (normalsAt[key(point)] ?? []).filter { ($0 * own).sum() > 0.7 }.reduce(own, +)
                points.append(SCNVector3(point))
                normals.append(SCNVector3(sum / (sum * sum).sum().squareRoot()))
            }
            for corner in 1..<Int32(outline.count - 1) { triangles += [first, first + corner, first + corner + 1] }
        }
        return SCNGeometry(
            sources: [SCNGeometrySource(vertices: points), SCNGeometrySource(normals: normals)],
            elements: [SCNGeometryElement(indices: triangles, primitiveType: .triangles)]
        )
    }

    /// Newell's method, with length 1.
    private static func normal(of outline: [SIMD3<Float>]) -> SIMD3<Float> {
        let sum = zip(outline, outline.dropFirst() + outline.prefix(1)).reduce(into: SIMD3<Float>()) { sum, edge in
            let (a, b) = edge
            sum += SIMD3((a.y - b.y) * (a.z + b.z), (a.z - b.z) * (a.x + b.x), (a.x - b.x) * (a.y + b.y))
        }
        let length = (sum * sum).sum().squareRoot()
        return length > 0 ? sum / length : .zero
    }
}
