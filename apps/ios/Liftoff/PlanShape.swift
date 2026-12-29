import SwiftUI

enum PlanSurface: CaseIterable { case wing, tail }

struct PlanSelection: Equatable {
    var surface: PlanSurface
    var index: Int
}

/// The outline of the right half. Every section has a sweep offset.
struct PlanShape: Equatable {
    enum Part { case leadingEdge, trailingEdge, panel }

    struct Target: Equatable {
        let part: Part
        let surface: PlanSurface
        /// Of the section, or of the outer section of a panel.
        let index: Int
    }

    var wing: [WingSection]
    var tail: HorizontalTail?

    /// `complete` fills in what the user has not entered.
    init(_ variant: Variant, complete: Variant) {
        wing = Self.withOffsets(variant.wing.sections, from: complete.wing.sections)
        tail = variant.horizontalTail ?? complete.horizontalTail
        if let sections = tail?.sections {
            tail?.sections = Self.withOffsets(sections, from: complete.horizontalTail?.sections ?? [])
        }
    }

    private static func withOffsets(_ sections: [WingSection], from complete: [WingSection]) -> [WingSection] {
        sections.enumerated().map { index, section in
            var section = section
            let known = complete.indices.contains(index) ? complete[index].sweepOffsetMm : nil
            section.sweepOffsetMm = section.sweepOffsetMm ?? known ?? 0
            return section
        }
    }

    var surfaces: [PlanSurface] { tail == nil ? [.wing] : [.wing, .tail] }

    func sections(of surface: PlanSurface) -> [WingSection] {
        surface == .wing ? wing : tail?.sections ?? []
    }

    func offsetMm(of surface: PlanSurface) -> Double {
        surface == .wing ? 0 : tail?.distanceFromWingMm ?? 0
    }

    /// Writes only the surface that changed, so that a suggested tail stays a suggestion.
    func applied(to variant: Variant, _ surface: PlanSurface) -> Variant {
        var variant = variant
        switch surface {
        case .wing: variant.wing.sections = wing
        case .tail: variant.horizontalTail = tail
        }
        return variant
    }

    mutating func insertBreak(in surface: PlanSurface, atMm positionMm: Double) {
        guard let sections = insertedBreak(sections: sections(of: surface), positionMm: positionMm) else { return }
        set(sections, of: surface)
    }

    private mutating func set(_ sections: [WingSection], of surface: PlanSurface) {
        switch surface {
        case .wing: wing = sections
        case .tail: tail?.sections = sections
        }
    }

    /// The leading edge of the wing root is the origin, so it cannot move.
    static func hasHandle(_ surface: PlanSurface, _ index: Int, _ part: Part) -> Bool {
        !(surface == .wing && index == 0 && part == .leadingEdge)
    }

    /// Whole millimeters within the limits, as in the desktop app.
    func dragged(_ target: Target, spanwiseMm: Double, chordwiseMm: Double) -> PlanShape {
        var shape = self
        let (across, back) = (spanwiseMm.rounded(), chordwiseMm.rounded())
        guard across != 0 || back != 0 else { return self }
        if target.surface == .tail, target.part == .panel || (target.part == .leadingEdge && target.index == 0) {
            shape.tail?.distanceFromWingMm = Self.moved(offsetMm(of: .tail), back, Limits.tailDistanceMm)
            return shape
        }
        var sections = sections(of: target.surface)
        let index = target.index
        if target.part == .panel {
            // The root is fixed, so the innermost panel moves only its outer section.
            let first = max(1, index - 1)
            let lowest = Limits.positionMm(of: first, in: sections).lowerBound - sections[first].positionMm
            let highest = Limits.positionMm(of: index, in: sections).upperBound - sections[index].positionMm
            let allowed = min(max(across, min(0, lowest)), max(0, highest))
            for moving in first...index {
                sections[moving].positionMm += allowed
                sections[moving].sweepOffsetMm = Self.moved(sections[moving].sweepOffsetMm ?? 0, back, Limits.sweepOffsetMm)
            }
        } else {
            if index > 0 { sections[index].positionMm = Self.moved(sections[index].positionMm, across, Limits.positionMm(of: index, in: sections)) }
            if target.part == .trailingEdge {
                sections[index].chordMm = Self.moved(sections[index].chordMm, back, Limits.chordMm)
            } else if index > 0 {
                sections[index].sweepOffsetMm = Self.moved(sections[index].sweepOffsetMm ?? 0, back, Limits.sweepOffsetMm)
            }
        }
        shape.set(sections, of: target.surface)
        return shape
    }

    private static func moved(_ start: Double, _ by: Double, _ range: ClosedRange<Double>) -> Double {
        by == 0 ? start : min(range.upperBound, max(range.lowerBound, (start + by).rounded()))
    }
}

/// Where the plan lies on the screen. The origin is the leading edge of the wing root.
struct PlanPlacement: Equatable {
    var pointsPerMm: Double
    var origin: CGPoint

    private static let handleReach = 26.0
    private static let lineReach = 10.0

    init(fitting shape: PlanShape, in size: CGSize) {
        let margins = EdgeInsets(top: 58, leading: 46, bottom: 26, trailing: 44)
        var (halfSpanMm, frontMm, backMm) = (1.0, 0.0, 1.0)
        for surface in shape.surfaces {
            for section in shape.sections(of: surface) {
                let front = shape.offsetMm(of: surface) + (section.sweepOffsetMm ?? 0)
                halfSpanMm = max(halfSpanMm, section.positionMm)
                frontMm = min(frontMm, front)
                backMm = max(backMm, front + section.chordMm)
            }
        }
        let width = max(50, size.width - margins.leading - margins.trailing)
        let height = max(50, size.height - margins.top - margins.bottom)
        pointsPerMm = min(width / halfSpanMm, height / (backMm - frontMm))
        let spareHeight = height - (backMm - frontMm) * pointsPerMm
        origin = CGPoint(x: margins.leading, y: margins.top + spareHeight / 2 - frontMm * pointsPerMm)
    }

    func zoomed(by scale: Double, shift: CGSize) -> PlanPlacement {
        var zoomed = self
        zoomed.pointsPerMm *= scale
        zoomed.origin = CGPoint(x: origin.x * scale + shift.width, y: origin.y * scale + shift.height)
        return zoomed
    }

    func point(_ spanwiseMm: Double, _ chordwiseMm: Double) -> CGPoint {
        CGPoint(x: origin.x + spanwiseMm * pointsPerMm, y: origin.y + chordwiseMm * pointsPerMm)
    }

    struct InsertPlace {
        let surface: PlanSurface
        let positionMm: Double
        let center: CGPoint
    }

    /// The plus buttons in the middle of the panels. Narrow panels get none.
    func insertPlaces(in shape: PlanShape) -> [InsertPlace] {
        shape.surfaces.flatMap { surface in
            let sections = shape.sections(of: surface)
            return zip(sections, sections.dropFirst()).enumerated().compactMap { index, panel -> InsertPlace? in
                let (inner, outer) = panel
                let smallest = surface == .wing && index == 0 ? 110.0 : 74
                guard (outer.positionMm - inner.positionMm) * pointsPerMm >= smallest else { return nil }
                let positionMm = ((inner.positionMm + outer.positionMm) / 2).rounded()
                let middleMm = ((inner.sweepOffsetMm ?? 0) + (outer.sweepOffsetMm ?? 0)) / 2 + (inner.chordMm + outer.chordMm) / 4
                return InsertPlace(surface: surface, positionMm: positionMm, center: point(positionMm, shape.offsetMm(of: surface) + middleMm))
            }
        }
    }

    /// The nearest handle first, then a section line, then a panel.
    func target(at touch: CGPoint, in shape: PlanShape) -> PlanShape.Target? {
        var best: (target: PlanShape.Target, distance: Double)?
        for surface in shape.surfaces {
            for (index, section) in shape.sections(of: surface).enumerated() {
                for part in [PlanShape.Part.leadingEdge, .trailingEdge] where PlanShape.hasHandle(surface, index, part) {
                    let depthMm = (section.sweepOffsetMm ?? 0) + (part == .leadingEdge ? 0 : section.chordMm)
                    let handle = point(section.positionMm, shape.offsetMm(of: surface) + depthMm)
                    let distance = hypot(touch.x - handle.x, touch.y - handle.y)
                    if distance < best?.distance ?? Self.handleReach { best = (.init(part: part, surface: surface, index: index), distance) }
                }
            }
        }
        if let best { return best.target }

        let spanwiseMm = (touch.x - origin.x) / pointsPerMm
        for surface in shape.surfaces {
            let sections = shape.sections(of: surface)
            let depthMm = (touch.y - origin.y) / pointsPerMm - shape.offsetMm(of: surface)
            for index in sections.indices.dropFirst() {
                let (inner, outer) = (sections[index - 1], sections[index])
                let isOnLine = abs(outer.positionMm - spanwiseMm) * pointsPerMm < Self.lineReach
                let share = min(1, (spanwiseMm - inner.positionMm) / (outer.positionMm - inner.positionMm))
                guard share >= 0, spanwiseMm <= outer.positionMm || isOnLine else { continue }
                let frontMm = (inner.sweepOffsetMm ?? 0) + ((outer.sweepOffsetMm ?? 0) - (inner.sweepOffsetMm ?? 0)) * share
                let chordMm = inner.chordMm + (outer.chordMm - inner.chordMm) * share
                guard (frontMm...frontMm + chordMm).contains(depthMm) else { continue }
                return .init(part: isOnLine ? .leadingEdge : .panel, surface: surface, index: index)
            }
        }
        return nil
    }
}
