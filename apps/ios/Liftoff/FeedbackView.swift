import SwiftUI

/// Where feedback goes. The addresses are those of the desktop app.
struct Feedback {
    /// The files in .github/ISSUE_TEMPLATE.
    enum Form: String, CaseIterable {
        case bug = "1-bug.yml"
        case wrongResult = "2-wrong-result.yml"
        case wishOrQuestion = "3-wish-or-question.yml"

        var name: LocalizedStringKey {
            switch self {
            case .bug: "Bug"
            case .wrongResult: "Wrong result"
            case .wishOrQuestion: "Wish or question"
            }
        }
    }

    static let address = "liftoff@idev.ch"

    let version: String
    /// Such as "iOS 18.2, iPhone".
    let system: String

    private var build: String { "Liftoff \(version), \(system)" }

    func issueLink(_ form: Form) -> URL {
        URL(string: "https://github.com/lift-off/liftoff-next/issues/new")!
            .appending(queryItems: [.init(name: "template", value: form.rawValue), .init(name: "version", value: build)])
    }

    func mailLink(subject: String, question: String) -> URL {
        URL(string: "mailto:\(Self.address)")!
            .appending(queryItems: [.init(name: "subject", value: subject), .init(name: "body", value: "\(question)\r\n\r\n\r\n\r\n--\r\n\(build)")])
    }
}

extension Feedback {
    @MainActor static var current: Feedback {
        let device = UIDevice.current
        return .init(version: AboutView.version, system: "\(device.systemName) \(device.systemVersion), \(device.model)")
    }
}

struct FeedbackView: View {
    @Environment(\.openURL) private var openURL
    @State private var hasNoMail = false

    var body: some View {
        SheetStack(Text("Give Feedback")) {
            Cards {
                Section {
                    ForEach(Feedback.Form.allCases, id: \.self) { form in
                        Button { openURL(Feedback.current.issueLink(form)) } label: {
                            HStack {
                                Text(form.name)
                                Spacer()
                                Image(systemName: "arrow.up.right").font(.footnote).foregroundStyle(Color(.muted))
                            }
                            .contentShape(.rect)
                        }
                        .buttonStyle(.plain)
                    }
                } header: {
                    Text("What would you like to report?")
                } footer: {
                    Text("GitHub opens in your browser. You need a free account there, and everyone can read along.")
                }
                Section {
                    Button("Use E-Mail Instead", systemImage: "envelope", action: writeMail).wideButton()
                } footer: {
                    if hasNoMail { Text("No mail app is set up on this device. The address is \(Feedback.address).").textSelection(.enabled) }
                }
            }
        }
    }

    private func writeMail() {
        let feedback = Feedback.current
        let link = feedback.mailLink(subject: String(localized: "Feedback on Liftoff \(feedback.version)"), question: String(localized: "What did you notice?"))
        openURL(link) { hasNoMail = !$0 }
    }
}
