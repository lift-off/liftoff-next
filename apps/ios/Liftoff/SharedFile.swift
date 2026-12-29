import SwiftUI

/// A file for other apps. It lies in the temporary folder, which the system empties.
struct SharedFile: Identifiable {
    let id = UUID()
    let url: URL?

    init(content: Data, name: String, type: String) {
        let safeName = name.components(separatedBy: CharacterSet(charactersIn: "/\\:")).joined(separator: "-")
        let folder = URL.temporaryDirectory.appending(path: UUID().uuidString)
        let url = folder.appending(path: "\(safeName).\(type)")
        do {
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            try content.write(to: url)
            self.url = url
        } catch {
            self.url = nil
        }
    }
}

struct ShareSheet: UIViewControllerRepresentable {
    let file: SharedFile

    func makeUIViewController(context: Context) -> UIActivityViewController {
        UIActivityViewController(activityItems: [file.url].compactMap(\.self), applicationActivities: nil)
    }

    func updateUIViewController(_ controller: UIActivityViewController, context: Context) {}
}

/// A row of choices that scrolls where it is too long.
struct ChoiceBar<Option: Hashable>: View {
    let options: [Option]
    @Binding var selection: Option
    let name: (Option) -> LocalizedStringKey

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 6) {
                ForEach(options, id: \.self) { option in
                    ChoiceChip(Text(name(option)), isSelected: option == selection) { selection = option }
                }
            }
            .padding(.horizontal, 14)
            .padding(.vertical, 10)
        }
    }
}

struct ChoiceChip: View {
    let text: Text
    let isSelected: Bool
    let action: () -> Void

    init(_ text: Text, isSelected: Bool, action: @escaping () -> Void) {
        self.text = text
        self.isSelected = isSelected
        self.action = action
    }

    var body: some View {
        Button(action: action) {
            text
                .fontWeight(isSelected ? .semibold : .regular)
                .foregroundStyle(isSelected ? Color(.row) : Color(.text))
                .padding(.horizontal, 14)
                .frame(minHeight: 36)
                .background(isSelected ? Color.accentColor : Color(.control), in: .rect(cornerRadius: 7))
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(isSelected ? .isSelected : [])
    }
}
