import SwiftUI

/// A value with its name and an explanation. The texts are in the string catalog.
enum Term: String, CaseIterable {
    case wingspan, aspectRatio, massWithoutWing, wingLoading, mass, area, bestGlideRatio
    case airfoil, position, chord, sweepOffset, thickness, sparWidth, distanceFromWing, openingAngle, vTailHorizontalArea, vTailVerticalArea, recommendedVerticalTail
    case staticMargin, liftCoefficient, tailArm, lowestLiftCoefficient, highestLiftCoefficient
    case centerOfGravity, stabilityLevel, neutralPoint, neutralPointMethods, meanAerodynamicChord, centerOfPressure, decalage, adoptedBalance
    case speed, reynolds, dragCoefficient, glideRatio, sinkRate, performanceIndex
    case startMode, trialCenterOfGravity, trimLift, flightMargin
    case sparLiftCoefficient, sparSpeed, rovings, sparCap, shearWeb, shearWebThickness, bendingMoment, shearForce, coreShearCapacity, joiner, sheeting

    var name: String { Bundle.main.localizedString(forKey: "term.\(rawValue)", value: nil, table: nil) }
    var explanation: String { Bundle.main.localizedString(forKey: "term.\(rawValue).explanation", value: nil, table: nil) }
}

/// The name of a value. A tap explains it.
struct TermLabel: View {
    let term: Term
    var name: String?

    @State private var isExplained = false

    var body: some View {
        Button {
            isExplained = true
        } label: {
            HStack(spacing: 4) {
                Text(name ?? term.name).multilineTextAlignment(.leading)
                Image(systemName: "info.circle").font(.footnote).foregroundStyle(Color(.muted))
            }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityHint("Explains this value")
        .popover(isPresented: $isExplained) {
            VStack(alignment: .leading, spacing: 6) {
                Text(name ?? term.name).font(.headline)
                Text(term.explanation).fixedSize(horizontal: false, vertical: true)
            }
            .padding()
            .frame(width: 300, alignment: .leading)
            .liftoffText()
            .presentationCompactAdaptation(.popover)
        }
    }
}

/// A calculated value in a list.
struct ResultRow: View {
    let term: Term
    var name: String?
    let value: String

    var body: some View {
        HStack {
            TermLabel(term: term, name: name).foregroundStyle(Color(.muted))
            Spacer()
            Text(value).monospacedDigit().fontWeight(.semibold)
        }
    }
}

extension Double {
    /// For the eye, in the notation of the user.
    func text(_ decimals: Int = 0, unit: String = "") -> String {
        // The sum turns -0 into 0.
        let number = (rounded(toDecimals: decimals) + 0).formatted(.number.precision(.fractionLength(decimals)))
        return unit.isEmpty ? number : unit == "°" ? number + unit : "\(number) \(unit)"
    }

    /// Without needless zeros.
    func shortText(_ decimals: Int) -> String {
        formatted(.number.precision(.fractionLength(0...decimals)))
    }
}

extension Double {
    /// For a text field. A separator between thousands could be read as a decimal point.
    func inputText(_ decimals: Int) -> String {
        formatted(.number.precision(.fractionLength(0...decimals)).grouping(.never))
    }
}

extension Double? {
    func text(_ decimals: Int = 0, unit: String = "") -> String {
        self?.text(decimals, unit: unit) ?? "–"
    }
}
