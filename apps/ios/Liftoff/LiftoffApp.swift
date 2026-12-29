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
            GridPaper().onAppear { Appearance.showBlueprint() }
        } overlayAccessoryView: { geometry in
            StartScreen(geometry: geometry)
        }
    }
}
