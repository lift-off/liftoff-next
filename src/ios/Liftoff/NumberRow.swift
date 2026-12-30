import SwiftUI

/// A row where the user types a number. It counts when the user leaves the field, because the
/// numbers in between would change the model on the way.
struct NumberRow: View {
    let term: Term
    var name: String?
    var unit = ""
    var step = 1.0
    var decimals = 0
    let range: ClosedRange<Double>
    let value: Double?
    /// Only for values that Liftoff can suggest.
    var suggestion: Suggestion?
    let change: (Double) -> Void

    struct Suggestion {
        let isUsed: Bool
        let use: () -> Void
    }

    @Environment(NumberEditor.self) private var editor: NumberEditor?
    @State private var text = ""
    @State private var isOutOfRange = false
    @FocusState private var isFocused: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            HStack {
                TermLabel(term: term, name: name)
                Spacer(minLength: 8)
                HStack(spacing: 5) {
                    TextField("–", text: $text)
                        .keyboardType(range.lowerBound < 0 ? .numbersAndPunctuation : .decimalPad)
                        .multilineTextAlignment(.trailing)
                        .monospacedDigit()
                        .italic(suggestion?.isUsed == true)
                        .focused($isFocused)
                        .onSubmit(enter)
                        .accessibilityLabel(name ?? term.name)
                    if !unit.isEmpty { Text(unit).foregroundStyle(Color(.muted)) }
                }
                .controlBox()
                .overlay { if isFocused { RoundedRectangle(cornerRadius: 7).strokeBorder(Color.accentColor, lineWidth: 2) } }
                .frame(width: 118)
            }
            if isOutOfRange {
                Text("Allowed: \(range.lowerBound.shortText(decimals)) to \(range.upperBound.shortText(decimals))")
                    .font(.footnote).foregroundStyle(Color(.problem))
            } else if let suggestion {
                if suggestion.isUsed {
                    Text("Suggestion").font(.footnote).foregroundStyle(Color(.muted))
                } else {
                    Button("Use suggestion", systemImage: "arrow.counterclockwise", action: suggestion.use)
                        .font(.footnote).foregroundStyle(.tint).buttonStyle(.borderless)
                }
            }
        }
        .contentShape(.rect)
        .onTapGesture { isFocused = true }
        .onAppear(perform: showValue)
        .onChange(of: value) { showValue() }
        .onChange(of: isFocused) { _, isFocused in
            if isFocused {
                isOutOfRange = false
                editor?.editing = .init(term: term, name: name) { move(by: $0 * step) } end: { self.isFocused = false }
            } else {
                enter()
                if editor?.editing?.term == term, editor?.editing?.name == name { editor?.editing = nil }
            }
        }
    }

    private func showValue() {
        text = value?.inputText(decimals) ?? ""
        isOutOfRange = false
    }

    private func enter() {
        guard text != value?.inputText(decimals) ?? "" else { return }
        guard let number = Double(typed: text) else {
            showValue()
            return
        }
        guard range.contains(number) else {
            showValue()
            isOutOfRange = true
            return
        }
        change(number)
        // A rounded value can be the old one again.
        if number == value { showValue() }
    }

    private func move(by step: Double) {
        guard let start = Double(typed: text) ?? value else { return }
        let next = min(range.upperBound, max(range.lowerBound, (start + step).rounded(toDecimals: decimals)))
        text = next.inputText(decimals)
        change(next)
    }
}

/// Knows which number the user edits, for the buttons above the keyboard.
@Observable
final class NumberEditor {
    struct Editing {
        let term: Term
        let name: String?
        /// Changes the number by some steps.
        let move: (Double) -> Void
        let end: () -> Void
    }

    fileprivate(set) var editing: Editing?
}

extension Double {
    /// Reads a number with a decimal point or comma.
    init?(typed text: String) {
        let plain = text.filter { !$0.isWhitespace && !"'’".contains($0) }
            .replacingOccurrences(of: "−", with: "-")
            .replacingOccurrences(of: ",", with: ".")
        guard plain.wholeMatch(of: /[-+]?(\d+\.?\d*|\.\d+)/) != nil else { return nil }
        self.init(plain)
    }
}
