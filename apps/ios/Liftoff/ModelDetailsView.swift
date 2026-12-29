import SwiftUI

/// The model as a whole: description, calculation mode and variants.
struct ModelDetailsView: View {
    @Binding var inputs: ModelInputs
    @Binding var variantId: String?

    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            Form {
                Section("Description of the model") {
                    TextField("Description", text: $inputs.description.orEmpty, axis: .vertical)
                }
                Section {
                    Picker("Calculation mode", selection: Binding { inputs.calculationMode ?? .modern } set: { inputs.calculationMode = $0 }) {
                        Text("New").tag(CalculationMode.modern)
                        Text("Classic").tag(CalculationMode.classic)
                    }
                } footer: {
                    Text("Counts for all variants. “Classic” calculates like the old Liftoff, including its mistakes. With several panel breaks, the spar can become too weak with it.")
                }
                Section("Variants") {
                    ForEach($inputs.variants, id: \.id) { $variant in
                        NavigationLink(variant.name) { VariantDetails(variant: $variant) }
                            .swipeActions {
                                if inputs.variants.count > 1 {
                                    Button("Delete", role: .destructive) { inputs.variants.removeAll { $0.id == variant.id } }
                                }
                                Button("Copy") { add(variant.copy(named: String(localized: "\(variant.name) Copy"))) }.tint(.blue)
                            }
                    }
                    Button("New Variant", systemImage: "plus") { add(.new()) }
                }
            }
            .navigationTitle("Model and Variants")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } }
            }
        }
    }

    private func add(_ variant: Variant) {
        inputs.variants.append(variant)
        variantId = variant.id
    }
}

private struct VariantDetails: View {
    @Binding var variant: Variant

    var body: some View {
        Form {
            Section("Name") { TextField("Name", text: $variant.name) }
            Section("Description") { TextField("Description", text: $variant.description.orEmpty, axis: .vertical) }
        }
        .navigationTitle(variant.name)
    }
}

extension Binding<String?> {
    /// An empty text leaves no trace in the file.
    var orEmpty: Binding<String> {
        Binding<String> { wrappedValue ?? "" } set: { wrappedValue = $0.isEmpty ? nil : $0 }
    }
}
