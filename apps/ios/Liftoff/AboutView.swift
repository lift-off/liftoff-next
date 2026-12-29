import SwiftUI

struct AboutView: View {
    @Environment(\.dismiss) private var dismiss

    private static let version = Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? ""

    var body: some View {
        NavigationStack {
            List {
                Section {
                    LabeledContent("Version", value: Self.version)
                    Link("Website", destination: URL(string: "https://github.com/lift-off/liftoff-next")!)
                } footer: {
                    Text("Design, calculate, build and fly model gliders.")
                }
                Section {
                    license("Liftoff", "Apache License 2.0", file: "LICENSE")
                    license(String(localized: "Credits"), String(localized: "People and airfoils"), file: "NOTICE")
                    license("NeuralFoil", "Peter Sharpe, MIT", file: "LICENSE-NeuralFoil.txt")
                    license(String(localized: "Rust libraries"), String(localized: "Various licenses"), file: "THIRD-PARTY.txt")
                } footer: {
                    Text("The airfoils of the old Liftoff are not under the license of Liftoff. The rights stay with their authors. The JX airfoils by Jochen Guenzel are under CC BY-SA 4.0. Liftoff changed their file format and added polars.")
                }
            }
            .navigationTitle("About Liftoff")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } }
            }
        }
    }

    private func license(_ title: String, _ details: String, file: String) -> some View {
        NavigationLink {
            LicenseText(file: file).navigationTitle(title)
        } label: {
            LabeledContent(title, value: details)
        }
    }
}

private struct LicenseText: View {
    /// A long text in one piece would take seconds to lay out.
    private let paragraphs: [String]

    init(file: String) {
        let text = Bundle.main.url(forResource: file, withExtension: nil).flatMap { try? String(contentsOf: $0, encoding: .utf8) }
        paragraphs = text?.components(separatedBy: "\n\n") ?? []
    }

    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 10) {
                ForEach(paragraphs.indices, id: \.self) { Text(paragraphs[$0]) }
            }
            .font(.footnote)
            .padding()
        }
    }
}
