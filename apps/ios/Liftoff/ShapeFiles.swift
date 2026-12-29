import SwiftUI

/// Exchanges the shape of the wing or the tail with the Wing Designer.
struct ShapeFiles: View {
    let model: ModelContext
    let surface: PlanSurface

    @State private var isImporting = false
    @State private var shared: SharedFile?
    @State private var message: String?

    private var rustSurface: Surface { surface == .wing ? .wing : .horizontalTail }

    var body: some View {
        Section("Wing Designer (.s4w)") {
            Button("Import Shape…", systemImage: "square.and.arrow.down") { isImporting = true }.wideButton()
            Button("Export Shape…", systemImage: "square.and.arrow.up", action: export).wideButton()
        }
        .fileImporter(isPresented: $isImporting, allowedContentTypes: [.data]) { result in
            if let url = try? result.get() { importShape(from: url) }
        }
        .sheet(item: $shared) { ShareSheet(file: $0) }
        .alert(message ?? "", isPresented: .init { message != nil } set: { if !$0 { message = nil } }) {}
    }

    private func importShape(from url: URL) {
        let isScoped = url.startAccessingSecurityScopedResource()
        defer { if isScoped { url.stopAccessingSecurityScopedResource() } }
        do {
            let shape = try model.file.importShape(variant: model.variant, surface: rustSurface, content: Data(contentsOf: url))
            model.variant = shape.variant
            var notes: [String] = []
            if surface == .tail {
                notes.append(String(localized: "The tail is imported. The file does not have its distance from the wing. Check it here."))
            }
            if !shape.unknownAirfoils.isEmpty {
                notes.append(String(localized: "Liftoff does not know the airfoil in the file: \(shape.unknownAirfoils.formatted()). The present airfoil stays."))
            }
            if !notes.isEmpty { message = notes.joined(separator: "\n\n") }
        } catch let error as FileError {
            message = ReadProblem(error: error).errorDescription
        } catch {
            message = error.localizedDescription
        }
    }

    /// Also a tail that is only suggested.
    private func export() {
        guard let content = exportedShape(variant: model.results.complete, surface: rustSurface) else { return }
        let part = surface == .wing ? String(localized: "Wing") : String(localized: "Horizontal tail")
        shared = SharedFile(content: content, name: "\(model.inputs.name) \(part)", type: "s4w")
    }
}
