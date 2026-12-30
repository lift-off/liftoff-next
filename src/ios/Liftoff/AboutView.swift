import SwiftUI

/// The page of the about window in the desktop app.
struct AboutView: View {
    static let version = Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? ""

    @Environment(\.dismiss) private var dismiss
    @Environment(\.openURL) private var openURL
    @State private var page = WebPage(.about)

    var body: some View {
        WebPageView(page: page, content: .init())
            .ignoresSafeArea(edges: .bottom)
            .background(Color(.paper))
            .overlay(alignment: .topTrailing) {
                Button("Done") { dismiss() }
                    .bold()
                    .padding(.horizontal, 20)
                    .padding(.top, 22)
            }
            .liftoffText()
            .onAppear { page.onQuestion = answer }
    }

    private func answer(_ json: String) async -> String {
        guard let question = PageQuestion(json) else { return PageQuestion.canceled }
        if question.command == "about" { return Self.content }
        if question.command == "open_link", let link: String = question["url"], let url = URL(string: link) { openURL(url) }
        return PageQuestion.canceled
    }

    /// The answer for `loadAbout` in `backend.ts`.
    static var content: String {
        struct Answer: Encodable {
            let value: About
        }
        struct About: Encodable {
            let version: String
            let isBeta: Bool
            let system: String
            let neuralFoilLicense: String
            let libraries: String
        }
        let about = About(
            version: version, isBeta: version.hasPrefix("0."), system: "ios", neuralFoilLicense: text(of: "LICENSE-NeuralFoil.txt"), libraries: text(of: "THIRD-PARTY.txt")
        )
        return (try? JSONEncoder().encode(Answer(value: about))).map { String(decoding: $0, as: UTF8.self) } ?? PageQuestion.canceled
    }

    private static func text(of file: String) -> String {
        Bundle.main.url(forResource: file, withExtension: nil).flatMap { try? String(contentsOf: $0, encoding: .utf8) } ?? ""
    }
}
