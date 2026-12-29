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
            LinearGradient(colors: [Color(.surface), Color(.paper)], startPoint: .top, endPoint: .bottom)
                .showsAppearance()
        }
    }
}
