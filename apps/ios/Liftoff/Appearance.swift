import SwiftUI

/// Light like paper or dark like a blueprint, as in the desktop app.
enum Appearance: String, CaseIterable {
    case automatic, light, dark

    static let key = "appearance"

    var name: LocalizedStringKey {
        switch self {
        case .automatic: "Automatic"
        case .light: "Light"
        case .dark: "Dark"
        }
    }

    /// Sets the windows, because the first screen and the document browser belong to the system.
    @MainActor
    func show() {
        let style: UIUserInterfaceStyle = switch self {
        case .automatic: .unspecified
        case .light: .light
        case .dark: .dark
        }
        for case let scene as UIWindowScene in UIApplication.shared.connectedScenes {
            for window in scene.windows { window.overrideUserInterfaceStyle = style }
        }
    }
}

private struct ShowsAppearance: ViewModifier {
    @AppStorage(Appearance.key) private var appearance = Appearance.automatic

    func body(content: Content) -> some View {
        content.onAppear { appearance.show() }.onChange(of: appearance) { appearance.show() }
    }
}

extension View {
    func showsAppearance() -> some View {
        modifier(ShowsAppearance())
    }
}

/// A form in the colors of the desktop app.
struct ColoredForm<Content: View>: View {
    @ViewBuilder let content: Content

    var body: some View {
        Form {
            Group { content }.listRowBackground(Color(.row))
        }
        .scrollContentBackground(.hidden)
        .background(Color(.page))
    }
}

/// The grid paper behind a drawing.
struct GridPaper: View {
    var body: some View {
        Canvas { context, size in
            let step = 14.0
            for isMajor in [false, true] {
                let grid = Path { path in
                    for (length, isVertical) in [(size.width, true), (size.height, false)] {
                        for index in 0...Int(length / step) where (index % 5 == 0) == isMajor {
                            let place = Double(index) * step
                            path.move(to: isVertical ? CGPoint(x: place, y: 0) : CGPoint(x: 0, y: place))
                            path.addLine(to: isVertical ? CGPoint(x: place, y: size.height) : CGPoint(x: size.width, y: place))
                        }
                    }
                }
                context.stroke(grid, with: .color(isMajor ? Color(.grid) : Color(.gridMinor)), lineWidth: 1)
            }
        }
        .background(Color(.paper))
        .ignoresSafeArea()
        .accessibilityHidden(true)
    }
}
