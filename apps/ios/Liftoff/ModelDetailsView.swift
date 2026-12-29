import SwiftUI

/// The model as a whole: description, calculation mode and variants.
struct ModelDetailsView: View {
    @Binding var inputs: ModelInputs
    @Binding var variantId: String?

    var body: some View {
        SheetStack(Text("Model and Variants")) {
            Cards {
                Section("Description of the model") {
                    TextField("Description", text: $inputs.description.orEmpty, axis: .vertical)
                }
                Section {
                    ChoiceRow(
                        name: "Calculation mode", selection: $inputs.calculationMode,
                        options: [(nil, "As in the App"), (.modern, "New"), (.classic, "Classic")]
                    )
                } footer: {
                    Text("Counts for all variants. The menu of the model has the mode of the app. “Classic” calculates like the old Liftoff, including its mistakes. With several panel breaks, the spar can become too weak with it.")
                }
                Section("Variants") {
                    ForEach($inputs.variants, id: \.id) { $variant in
                        HStack {
                            NavigationLink { VariantDetails(variant: $variant) } label: {
                                Text(variant.name).foregroundStyle(Color(.text)).frame(maxWidth: .infinity, minHeight: 34, alignment: .leading).contentShape(.rect)
                            }
                            Menu {
                                Button("Copy", systemImage: "plus.square.on.square") { add(variant.copy(named: String(localized: "\(variant.name) Copy"))) }
                                if inputs.variants.count > 1 {
                                    Button("Delete", systemImage: "trash", role: .destructive) { inputs.variants.removeAll { $0.id == variant.id } }
                                }
                            } label: {
                                Image(systemName: "ellipsis").foregroundStyle(Color(.text)).controlBox()
                            }
                            .accessibilityLabel(variant.name)
                        }
                    }
                    Button("New Variant", systemImage: "plus") { add(.new()) }.wideButton()
                }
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
        Cards {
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
