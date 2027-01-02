import Foundation

/// How far back the center of gravity lies, from docile to fast.
enum StabilityLevel: CaseIterable, Identifiable {
    case safe, glide, speed

    var id: Self { self }
}

extension CentersOfGravity {
    subscript(level: StabilityLevel) -> Double {
        switch level {
        case .safe: safe
        case .glide: glide
        case .speed: speed
        }
    }
}

enum TailKind { case horizontal, v }

/// The same limits as in the desktop app.
enum Limits {
    static let wingspanMm = 500.0...10_000
    static let aspectRatio = 4.0...40
    static let massWithoutWingG = 50.0...50_000
    static let wingLoadingGPerDm2 = 1.0...300
    static let staticMarginPercent = 1.0...30
    static let liftCoefficient = 0.1...1.2
    static let tailArmMm = 100.0...5000
    static let tailDistanceMm = 0.0...5000
    static let openingAngleDegrees = 60.0...170
    static let chordMm = 10.0...1000
    static let sweepOffsetMm = -1000.0...1000
    static let thicknessPercent = 1.0...30
    static let sparWidthMm = 1.0...200
    static let sparLiftCoefficient = 0.1...2
    static let sparSpeedMPerS = 1.0...150

    static func positionMm(of index: Int, in sections: [WingSection]) -> ClosedRange<Double> {
        let smallestPanelMm = 5.0
        let lowest = sections[index - 1].positionMm + smallestPanelMm
        let highest = index + 1 < sections.count ? sections[index + 1].positionMm - smallestPanelMm : 5000
        return lowest...max(lowest, highest)
    }
}

/// What the core uses if nothing is entered.
enum Usual {
    static let lowestLiftCoefficient = 0.5
    static let highestLiftCoefficient = 0.8
    static let sparLiftCoefficient = 1.0
    static let sparSpeedMPerS = 40.0
    static let openingAngleDegrees = 105.0
}

extension Variant {
    static func new() -> Variant {
        let model = OpenModel.newModel(name: "", airfoils: .library)
        return model.inputs().variants[0].copy(named: String(localized: "New Variant"))
    }

    func copy(named name: String) -> Variant {
        var copy = self
        copy.id = UUID().uuidString.lowercased()
        copy.name = name
        copy.description = nil
        copy.sparBuild = nil
        return copy
    }

    var aspectRatio: Double {
        let panels = zip(wing.sections, wing.sections.dropFirst())
        let areaMm2 = panels.reduce(0) { $0 + ($1.1.positionMm - $1.0.positionMm) * ($1.0.chordMm + $1.1.chordMm) }
        return pow(wingspanMm(variant: self), 2) / areaMm2
    }

    /// A change keeps the size of a tail that the user entered.
    var tailKind: TailKind {
        get { vTailOpeningAngleDegrees == nil ? .horizontal : .v }
        set {
            guard newValue != tailKind else { return }
            vTailOpeningAngleDegrees = newValue == .v ? Usual.openingAngleDegrees : nil
        }
    }

    var tailName: String { tailKind == .v ? String(localized: "V-tail") : String(localized: "Horizontal tail") }

    /// Liftoff then suggests the wing loading.
    mutating func enterMassWithoutWing(_ massG: Double) {
        design.massWithoutWingG = massG
        design.wingLoadingGPerDm2 = nil
    }

    mutating func enterWingLoading(_ value: Double) {
        design.wingLoadingGPerDm2 = value
        design.massWithoutWingG = nil
    }

    mutating func enterLowestLiftCoefficient(_ value: Double) {
        neutralPoint = neutralPoint ?? NeutralPointRange(minLiftCoefficient: nil, maxLiftCoefficient: nil, unknown: "{}")
        neutralPoint?.minLiftCoefficient = value
    }

    mutating func enterHighestLiftCoefficient(_ value: Double) {
        neutralPoint = neutralPoint ?? NeutralPointRange(minLiftCoefficient: nil, maxLiftCoefficient: nil, unknown: "{}")
        neutralPoint?.maxLiftCoefficient = value
    }

    mutating func changeSpar(_ change: (inout SparInputs) -> Void) {
        var inputs = spar ?? SparInputs(construction: nil, maxLiftCoefficient: nil, maxSpeedMPerS: nil, unknown: "{}")
        change(&inputs)
        spar = inputs
    }

    var sparConstruction: SparConstruction { spar?.construction ?? .carbon }

    func laidMm(in cap: WingSparCap) -> [Double] { sparBuild?[keyPath: Self.laid(cap)] ?? [] }

    /// The first roving confirms the cuts that the user sees.
    mutating func layRoving(_ lengthMm: Double, in cap: WingSparCap, of cuts: [RovingCut]) {
        if sparBuild == nil { confirmCuts(cuts) }
        sparBuild?[keyPath: Self.laid(cap)].append(lengthMm)
    }

    mutating func takeBackRoving(_ lengthMm: Double, in cap: WingSparCap) {
        guard let index = laidMm(in: cap).lastIndex(of: lengthMm) else { return }
        sparBuild?[keyPath: Self.laid(cap)].remove(at: index)
    }

    mutating func takeBackLastRoving(in cap: WingSparCap) {
        if let last = laidMm(in: cap).last { takeBackRoving(last, in: cap) }
    }

    mutating func confirmCuts(_ cuts: [RovingCut]) {
        sparBuild = sparBuild ?? SparBuild(confirmedCuts: [], leftUpperLaidMm: [], leftLowerLaidMm: [], rightUpperLaidMm: [], rightLowerLaidMm: [], unknown: "{}")
        sparBuild?.confirmedCuts = cuts
    }

    private static func laid(_ cap: WingSparCap) -> WritableKeyPath<SparBuild, [Double]> {
        switch cap {
        case .leftUpper: \.leftUpperLaidMm
        case .leftLower: \.leftLowerLaidMm
        case .rightUpper: \.rightUpperLaidMm
        case .rightLower: \.rightLowerLaidMm
        }
    }

    var joinerShape: JoinerShape {
        get { wingJoiner?.shape ?? .round }
        set {
            wingJoiner = wingJoiner ?? WingJoinerInputs(shape: nil, unknown: "{}")
            wingJoiner?.shape = newValue
        }
    }

    /// The airfoils that the wing names, from the root to the tip.
    var airfoilNames: [String] {
        wing.sections.compactMap(\.airfoil).reduce(into: []) { names, name in
            if !names.contains(name) { names.append(name) }
        }
    }

    /// One airfoil for the whole wing, built as thick as it is.
    mutating func useAirfoil(_ name: String, thicknessPercent: Double?) {
        for index in wing.sections.indices {
            if isPanelBreak(index) {
                wing.sections[index].airfoil = nil
                wing.sections[index].thicknessPercent = nil
            } else {
                wing.sections[index].airfoil = name
                wing.sections[index].thicknessPercent = thicknessPercent ?? wing.sections[index].thicknessPercent
            }
        }
    }

    /// Builds one section as thick as its airfoil. `nil` blends airfoil and thickness between the neighbors.
    mutating func useAirfoil(_ name: String?, thicknessPercent: Double?, at index: Int) {
        wing.sections[index].airfoil = name
        wing.sections[index].thicknessPercent = name == nil ? nil : thicknessPercent ?? wing.sections[index].thicknessPercent
    }

    func isPanelBreak(_ index: Int) -> Bool {
        index > 0 && index < wing.sections.count - 1
    }
}

/// Usual loads, as in the old Liftoff.
struct LoadCase: Identifiable {
    enum Kind { case thermal, allround, large, competition, extreme }

    let kind: Kind
    let speedMPerS: Double
    let liftCoefficient = 0.8

    var id: Kind { kind }

    static func all(for construction: SparConstruction) -> [LoadCase] {
        switch construction {
        case .carbon:
            [.init(kind: .allround, speedMPerS: 30), .init(kind: .large, speedMPerS: 40),
             .init(kind: .competition, speedMPerS: 50), .init(kind: .extreme, speedMPerS: 60)]
        case .pine:
            [.init(kind: .thermal, speedMPerS: 15), .init(kind: .allround, speedMPerS: 20), .init(kind: .large, speedMPerS: 30)]
        }
    }
}
