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
