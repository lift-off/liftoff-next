import SwiftUI

struct AirfoilPicker: View {
    let model: ModelContext
    let selected: String?
    let choose: (String) -> Void

    @Environment(\.dismiss) private var dismiss
    @State private var text = ""
    @State private var found: AirfoilSearch?

    nonisolated private static let maxHits: UInt32 = 200

    var body: some View {
        NavigationStack {
            List {
                if text.isEmpty, !model.variant.airfoilNames.isEmpty {
                    Section("In the model") {
                        ForEach(model.variant.airfoilNames, id: \.self) { row(name: $0, details: nil) }
                    }
                }
                if let found {
                    Section {
                        ForEach(found.hits, id: \.name) { row(name: $0.name, details: details($0)) }
                    } header: {
                        header(found)
                    }
                }
            }
            .overlay {
                if found == nil {
                    ProgressView()
                } else if found?.hits.isEmpty == true {
                    ContentUnavailableView.search(text: text)
                }
            }
            .searchable(text: $text, placement: .navigationBarDrawer(displayMode: .always), prompt: "Search airfoils")
            .autocorrectionDisabled()
            .textInputAutocapitalization(.never)
            .navigationTitle("Airfoils")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
            }
            .task(id: text) {
                let hits = await Self.search(text)
                if !Task.isCancelled { found = hits }
            }
        }
    }

    @ViewBuilder private func header(_ found: AirfoilSearch) -> some View {
        if found.isSimilar && !found.hits.isEmpty {
            Text("No exact match. Similar names:")
        } else if found.total > found.hits.count {
            Text("\(found.hits.count) of \(Int(found.total)) airfoils. Keep typing to shorten the list.")
        } else {
            Text("\(Int(found.total)) airfoils")
        }
    }

    private func details(_ hit: AirfoilHit) -> String? {
        if hit.isOutlineUnclear { return String(localized: "Check outline") }
        return hit.thicknessPercent.map { String(localized: "\($0.shortText(1))% thick") }
    }

    private func row(name: String, details: String?) -> some View {
        Button {
            choose(name)
            dismiss()
        } label: {
            HStack {
                VStack(alignment: .leading) {
                    Text(name).foregroundStyle(Color.primary)
                    if let details { Text(details).font(.footnote).foregroundStyle(.secondary) }
                }
                Spacer()
                OutlinePreview(file: model.file, name: name).frame(width: 110, height: 24)
                Image(systemName: "checkmark").opacity(name == selected ? 1 : 0)
            }
            .contentShape(.rect)
        }
        .accessibilityAddTraits(name == selected ? .isSelected : [])
    }

    nonisolated private static func search(_ text: String) async -> AirfoilSearch {
        Airfoils.shipped.search(text: text, maxHits: maxHits)
    }
}

/// Reads the outline when the row appears.
private struct OutlinePreview: View {
    let file: OpenModel
    let name: String

    @State private var outline: [OutlinePoint] = []

    var body: some View {
        AirfoilShape(outline: outline)
            .fill(Color(.surface))
            .stroke(Color(.outline), lineWidth: 1)
            .accessibilityHidden(true)
            .task(id: name) { outline = await Self.read(file, name) }
    }

    nonisolated private static func read(_ file: OpenModel, _ name: String) async -> [OutlinePoint] {
        file.airfoilOutline(name: name) ?? []
    }
}

/// The chord fills the width. The chord line lies in the middle.
struct AirfoilShape: Shape {
    let outline: [OutlinePoint]

    func path(in rect: CGRect) -> Path {
        var path = Path()
        guard !outline.isEmpty else { return path }
        path.addLines(outline.map { CGPoint(x: rect.minX + $0.x * rect.width, y: rect.midY - $0.y * rect.width) })
        path.closeSubpath()
        return path
    }
}
