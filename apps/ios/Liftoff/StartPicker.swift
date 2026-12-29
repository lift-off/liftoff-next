import SwiftUI

/// Replaces a new model with a sample or a model of the old Liftoff.
struct StartPicker: View {
    let choose: (ModelDocument) -> Void

    @Environment(\.dismiss) private var dismiss
    @State private var isChoosingOldModel = false
    @State private var importProblem: String?

    var body: some View {
        SheetStack(Text("Sample or Old Model"), closing: .cancel) {
            Cards {
                Section {
                    ForEach(ModelDocument.samples, id: \.inputs.name) { sample in
                        Button {
                            choose(sample)
                            dismiss()
                        } label: {
                            OpenRow(title: sample.inputs.name, value: wingspanMm(variant: sample.inputs.variants[0]).text(unit: "mm"))
                        }
                    }
                } header: {
                    Text("Samples")
                } footer: {
                    Text("The samples use JX airfoils by Jochen Guenzel (CC BY-SA 4.0) instead of the original ones.")
                }
                Section {
                    Button("Import from the Old Liftoff…", systemImage: "square.and.arrow.down") { isChoosingOldModel = true }.wideButton()
                } footer: {
                    if let importProblem { Text(importProblem).foregroundStyle(Color(.problem)) }
                }
            }
            .fileImporter(isPresented: $isChoosingOldModel, allowedContentTypes: [.oldLiftoffModel]) { result in
                do {
                    choose(try ModelDocument.imported(from: result.get()))
                    dismiss()
                } catch {
                    importProblem = error.localizedDescription
                }
            }
        }
    }
}
