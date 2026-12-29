import Foundation

extension StabilityLevel {
    var name: String {
        switch self {
        case .safe: String(localized: "Safe")
        case .glide: String(localized: "level.glide", defaultValue: "Glide")
        case .speed: String(localized: "level.speed", defaultValue: "Speed")
        }
    }

    var use: String {
        switch self {
        case .safe: String(localized: "Stable position after Perseke, for all models and the first flight.")
        case .glide: String(localized: "For the best glide, for example F3J and large gliders. Only for skilled pilots.")
        case .speed: String(localized: "For high speed, for example F3B and F3F. Only for experts.")
        }
    }
}

extension Problem {
    var text: String {
        switch self {
        case .aspectRatioTooLow: String(localized: "Not possible: aspect ratio too low")
        case .tailTooClose: String(localized: "Not possible: tail too close to the wing")
        case .unknownAirfoil: String(localized: "Not possible: airfoil is missing")
        case .missingAirfoil: String(localized: "Not possible: choose an airfoil")
        case .missingWingLoading: String(localized: "Not possible: wing loading is missing")
        case .missingLiftCoefficient: String(localized: "Not possible: lift CL is missing")
        case .missingStaticMargin: String(localized: "Not possible: static margin is missing")
        case .missingHorizontalTail: String(localized: "Not possible: horizontal tail is missing")
        case .missingAirfoilThickness: String(localized: "Not possible: thickness is missing")
        case .missingSparWidth: String(localized: "Not possible: spar width is missing")
        case .sparTooWeak(let positionMm):
            String(localized: "The wing is too thin for this load (cut at \(positionMm.text()) mm)")
        case .other: String(localized: "Not possible")
        }
    }
}

extension ImportNote {
    var text: String {
        switch self {
        case .variantSkipped(let variant): String(localized: "Variant “\(variant)” was incomplete and is missing.")
        case .panelBreakConflict(let variant):
            String(localized: "Variant “\(variant)”: a panel break was entered twice with different values. Please check the shape.")
        case .panelBreakWithoutSweep(let variant):
            String(localized: "Variant “\(variant)”: a panel break had no sweep. Liftoff assumes a straight quarter-chord line.")
        case .panelBreakSkipped(let variant): String(localized: "Variant “\(variant)”: an incomplete panel break is missing.")
        case .panelBreakOutOfOrder(let variant):
            String(localized: "Variant “\(variant)”: a panel break does not lie between its neighbors. Please check the positions.")
        case .tailSkipped(let variant): String(localized: "Variant “\(variant)”: the horizontal tail was incomplete and is missing.")
        case .airfoilUnclear(let airfoil): String(localized: "Airfoil “\(airfoil)”: the outline is probably damaged. Please check it.")
        }
    }
}

extension Verdict {
    var name: String {
        switch self {
        case .unstable: String(localized: "Unstable")
        case .divesIn: String(localized: "Dives into the ground")
        case .stalls: String(localized: "Porpoises and stalls")
        case .noEquilibrium: String(localized: "Finds no equilibrium")
        case .barelyStable: String(localized: "Barely stable")
        case .tooFast: String(localized: "Flies too fast")
        case .tooSlow: String(localized: "Flies too slowly and porpoises")
        case .calm: String(localized: "Glides calmly")
        case .recovers: String(localized: "Recovers well")
        }
    }

    fileprivate var meaning: String {
        switch self {
        case .unstable: String(localized: "The center of gravity lies behind the neutral point. Every disturbance grows by itself.")
        case .divesIn: String(localized: "The model does not raise its nose again and flies into the ground.")
        case .stalls: String(localized: "The model climbs, gets too slow and loses its lift.")
        case .noEquilibrium: String(localized: "There is no steady glide with these values.")
        case .barelyStable:
            String(localized: "The center of gravity lies just ahead of the neutral point. Even a small disturbance hardly dies out.")
        case .tooFast: String(localized: "The model glides faster than at the CL that you design it for.")
        case .tooSlow:
            String(localized: "The model glides more slowly than at the CL that you design it for. It comes closer to the stall.")
        case .calm: String(localized: "Center of gravity and decalage fit together.")
        case .recovers: String(localized: "The model finds its way from the dive back into the glide by itself.")
        }
    }
}

extension Trial.Advice {
    var text: String {
        switch self {
        case .verdict(let verdict): verdict.meaning
        case .moveForward: String(localized: "Move the center of gravity forward and then set the fitting decalage.")
        case .useFitting(let degrees): String(localized: "A decalage of \(degrees.text(1, unit: "°")) fits this center of gravity.")
        case .lessLift: String(localized: "The decalage fits. A lower CL keeps the model further away from the stall.")
        case .lowMargin:
            String(localized: "The static margin is small. For the first flight, the center of gravity belongs further forward.")
        }
    }
}

extension LoadCase {
    var name: String {
        switch kind {
        case .thermal: String(localized: "Thermal glider")
        case .allround: String(localized: "Everyday glider")
        case .large: String(localized: "Large glider")
        case .competition: String(localized: "F3B, F3J, F3F")
        case .extreme: String(localized: "Extreme load")
        }
    }
}

func sectionName(_ index: Int, of count: Int) -> String {
    switch index {
    case 0: String(localized: "Root")
    case count - 1: String(localized: "Tip")
    default: String(localized: "Panel break \(index)")
    }
}
