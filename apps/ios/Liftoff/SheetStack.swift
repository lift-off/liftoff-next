import SwiftUI

/// The navigation of a sheet with a header of its own. In the bar of the system, iOS shows the
/// buttons of the document, and one of them closes the model.
struct SheetStack<Content: View>: View {
    enum Closing {
        case done, cancel
    }

    let title: Text
    let closing: Closing
    @ViewBuilder let content: Content

    @Environment(\.dismiss) private var dismiss

    init(_ title: Text, closing: Closing = .done, @ViewBuilder content: () -> Content) {
        self.title = title
        self.closing = closing
        self.content = content()
    }

    var body: some View {
        NavigationStack {
            VStack(spacing: 0) {
                header
                content
            }
            .liftoffText()
            .background(Color(.page))
            .toolbar(.hidden, for: .navigationBar)
        }
    }

    private var header: some View {
        HStack {
            title.font(.headline).accessibilityAddTraits(.isHeader)
            Spacer()
            switch closing {
            case .done: Button("Done") { dismiss() }.bold()
            case .cancel: Button("Cancel", role: .cancel) { dismiss() }
            }
        }
        .padding(.horizontal, 20)
        .padding(.top, 22)
        .padding(.bottom, 8)
    }
}
