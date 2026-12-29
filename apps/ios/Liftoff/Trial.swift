import Foundation

/// The settings of a test flight. They change the model only when the user adopts them.
enum Trial {
    /// Below this static margin, a first flight needs more.
    private static let lowMarginPercent = 10.0
    /// Nobody can build it more exactly.
    private static let sameDecalageDegrees = 0.15

    /// The adopted values, otherwise the chosen level with the fitting decalage.
    static func first(for variant: Variant, _ result: DesignResult, level: StabilityLevel, start: StartMode) -> FlightSettings? {
        guard let stability = result.stability, let massG = result.overview?.massG else { return nil }
        return FlightSettings(
            centerOfGravityMm: variant.design.centerOfGravityMm ?? stability.centersOfGravityMm[level].rounded(toDecimals: 1),
            decalageDegrees: variant.design.decalageDegrees,
            massG: massG.rounded(),
            start: start
        )
    }

    /// The variant with the values of the trial. The same variant if nothing differs.
    static func adopted(_ settings: FlightSettings, in variant: Variant, _ result: DesignResult) -> Variant {
        guard let decalageDegrees = settings.decalageDegrees, let overview = result.overview, let massG = overview.massG else {
            return variant
        }
        var changed = variant
        changed.design.centerOfGravityMm = settings.centerOfGravityMm
        changed.design.decalageDegrees = decalageDegrees
        if massG.rounded() != settings.massG {
            changed.enterWingLoading((settings.massG / overview.areaDm2).rounded(toDecimals: 3))
        }
        return changed
    }

    /// What the sliders cover. They always reach the present values.
    struct Ranges {
        let centerOfGravityMm: ClosedRange<Double>
        let decalageDegrees: ClosedRange<Double>
        let massG: ClosedRange<Double>

        init(_ settings: FlightSettings, _ result: DesignResult) {
            let chordMm = result.stability?.meanAerodynamicChordMm ?? 0
            let neutralPointMm = result.stability?.neutralPointMm ?? settings.centerOfGravityMm
            let modelMassG = result.overview?.massG ?? settings.massG
            func reach(_ lowest: Double, _ highest: Double, _ value: Double) -> ClosedRange<Double> {
                min(lowest.rounded(.down), value)...max(highest.rounded(.up), value)
            }
            centerOfGravityMm = reach(neutralPointMm - 0.5 * chordMm, neutralPointMm + 0.15 * chordMm, settings.centerOfGravityMm)
            decalageDegrees = reach(-3, 9, settings.decalageDegrees ?? 0)
            massG = reach(modelMassG * 0.5, modelMassG * 2, settings.massG)
        }
    }

    enum Advice: Equatable {
        case verdict(Verdict)
        case moveForward
        case useFitting(decalageDegrees: Double)
        case lessLift
        case lowMargin
    }

    /// What the flight means and what helps.
    static func advice(for flight: Flight, fitting: FittingFlight?) -> [Advice] {
        var advice = [Advice.verdict(flight.verdict)]
        let mustMoveForward = flight.verdict == .unstable || flight.verdict == .barelyStable
        if mustMoveForward {
            advice.append(.moveForward)
        } else if !flight.verdict.isGood {
            if let fitting, abs(fitting.decalageDegrees - flight.decalageDegrees) >= sameDecalageDegrees {
                advice.append(.useFitting(decalageDegrees: fitting.decalageDegrees))
            } else if flight.verdict == .stalls {
                advice.append(.lessLift)
            } else {
                advice.append(.moveForward)
            }
        }
        if !mustMoveForward && flight.staticMarginPercent < lowMarginPercent { advice.append(.lowMargin) }
        return advice
    }
}

extension Verdict {
    var isGood: Bool { self == .calm || self == .recovers }
}

extension Double {
    func rounded(toDecimals decimals: Int) -> Double {
        let factor = pow(10, Double(decimals))
        return (self * factor).rounded() / factor
    }
}
