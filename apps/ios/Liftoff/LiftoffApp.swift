import SwiftUI

@main
struct LiftoffApp: App {
    var body: some Scene {
        DocumentGroup(newDocument: ModelDocument.new()) { file in
            ModelView(document: file.$document)
        }
        DocumentGroupLaunchScene("Liftoff") {
            NewDocumentButton("New Model")
        } background: {
            GridPaper().showsAppearance()
        } overlayAccessoryView: { geometry in
            // The title and the button stand in the middle of their frame.
            let title = geometry.titleViewFrame
            StartDrawing()
                .frame(width: min(title.width, 520), height: title.height * 0.36)
                .position(x: title.midX, y: title.minY + title.height * 0.18)
                .ignoresSafeArea()
        }
    }
}

/// A sample above the title of the first screen.
private struct StartDrawing: View {
    @State private var solid: Solid?

    var body: some View {
        ZStack {
            if let solid { TurnableModel(solid: solid, hasShadow: false) }
        }
        .accessibilityHidden(true)
        .task {
            guard let sample = ModelDocument.samples.first, let variant = sample.inputs.variants.first else { return }
            solid = solidOf(variant: sample.file.calculate(variant: variant, mode: .modern).complete)
        }
    }
}
