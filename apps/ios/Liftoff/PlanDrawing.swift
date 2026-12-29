import SwiftUI

/// The plan of the right half with its dimensions, as in the desktop app.
struct PlanDrawing: View {
    enum Content: Equatable {
        /// Fingers drag the points.
        case shape(insertsBreaks: Bool)
        case spar(positionMm: Double)
        case wingJoiner(positionMm: Double)
    }

    let model: ModelContext
    let content: Content
    @Binding var selection: PlanSelection?

    @State private var drag: Drag?
    @State private var zoom = Zoom()
    @State private var heldZoom: Zoom?
    @State private var heldShift: CGSize?

    private struct Drag {
        let target: PlanShape.Target
        let start: PlanShape
        let variant: Variant
        let placement: PlanPlacement
    }

    private struct Zoom {
        var scale = 1.0
        var shift = CGSize.zero
    }

    private var isEditable: Bool { if case .shape = content { true } else { false } }
    private var showsInsertButtons: Bool { content == .shape(insertsBreaks: true) && drag == nil }
    private var shape: PlanShape { PlanShape(model.variant, complete: model.results.complete) }

    var body: some View {
        GeometryReader { area in
            // A fixed scale during a drag keeps the point under the finger.
            let placement = drag?.placement ?? PlanPlacement(fitting: shape, in: area.size).zoomed(by: zoom.scale, shift: zoom.shift)
            Canvas { context, size in
                PlanPainter(shape: shape, placement: placement, size: size).draw(in: context, model, content, selection: isEditable ? selection : nil, ghost: drag?.start, showsInsertButtons: showsInsertButtons)
            }
            .contentShape(.rect)
            .gesture(moving(placement, in: area.size).simultaneously(with: enlarging(in: area.size)))
            .simultaneousGesture(TapGesture(count: 2).onEnded { zoom = Zoom() })
        }
        .background(Color(.paper))
        .clipped()
        .accessibilityElement()
        .accessibilityLabel("Plan")
        .accessibilityHint("The values beside the plan change it too.")
    }

    private func moving(_ placement: PlanPlacement, in size: CGSize) -> some Gesture {
        DragGesture(minimumDistance: 0)
            .onChanged { touch in
                guard heldZoom == nil else { return }
                if let drag {
                    let moved = drag.start.dragged(
                        drag.target, spanwiseMm: touch.translation.width / drag.placement.pointsPerMm,
                        chordwiseMm: touch.translation.height / drag.placement.pointsPerMm
                    )
                    model.draft = moved == drag.start ? nil : moved.applied(to: drag.variant, drag.target.surface)
                } else if let heldShift {
                    zoom.shift = CGSize(width: heldShift.width + touch.translation.width, height: heldShift.height + touch.translation.height)
                    keepInside(size)
                } else if isEditable, insertPlace(at: touch.startLocation, placement) == nil, let target = placement.target(at: touch.startLocation, in: shape) {
                    drag = Drag(target: target, start: shape, variant: model.variant, placement: placement)
                    selection = PlanSelection(surface: target.surface, index: target.index)
                } else {
                    heldShift = zoom.shift
                }
            }
            .onEnded { touch in
                if let draft = model.draft, drag != nil { model.variant = draft }
                let isTap = hypot(touch.translation.width, touch.translation.height) < 10
                if drag == nil, isTap, let place = insertPlace(at: touch.startLocation, placement) {
                    var changed = shape
                    changed.insertBreak(in: place.surface, atMm: place.positionMm)
                    model.variant = changed.applied(to: model.variant, place.surface)
                    let index = changed.sections(of: place.surface).firstIndex { $0.positionMm == place.positionMm }
                    selection = PlanSelection(surface: place.surface, index: index ?? 0)
                }
                drag = nil
                heldShift = nil
            }
    }

    private func insertPlace(at touch: CGPoint, _ placement: PlanPlacement) -> PlanPlacement.InsertPlace? {
        guard showsInsertButtons else { return nil }
        return placement.insertPlaces(in: shape).first { hypot(touch.x - $0.center.x, touch.y - $0.center.y) < 22 }
    }

    private func enlarging(in size: CGSize) -> some Gesture {
        MagnifyGesture()
            .onChanged { pinch in
                // The first of the two fingers may have touched a point.
                model.draft = nil
                drag = nil
                let from = heldZoom ?? zoom
                heldZoom = from
                let scale = min(8, max(1, from.scale * pinch.magnification))
                let middle = pinch.startLocation
                zoom.scale = scale
                zoom.shift = CGSize(
                    width: middle.x - (middle.x - from.shift.width) * scale / from.scale,
                    height: middle.y - (middle.y - from.shift.height) * scale / from.scale
                )
                keepInside(size)
            }
            .onEnded { _ in
                heldZoom = nil
                heldShift = nil
            }
    }

    private func keepInside(_ size: CGSize) {
        zoom.shift.width = min(0, max(size.width * (1 - zoom.scale), zoom.shift.width))
        zoom.shift.height = min(0, max(size.height * (1 - zoom.scale), zoom.shift.height))
    }
}

/// Draws the plan with grid, dimensions, marks and handles.
private struct PlanPainter {
    let shape: PlanShape
    let placement: PlanPlacement
    let size: CGSize

    /// For the drawing only. The calculation does not depend on it.
    private static let sparChordShare = 1.0 / 3
    private static let joinerHalfLengthMm = 130.0

    func draw(
        in context: GraphicsContext, _ model: ModelContext, _ content: PlanDrawing.Content, selection: PlanSelection?, ghost: PlanShape?, showsInsertButtons: Bool
    ) {
        drawGrid(in: context)
        let solid = ModelDrawing(model.results.solid, camera: .fromAbove)
        let place = CGAffineTransform(translationX: placement.origin.x, y: placement.origin.y).scaledBy(x: placement.pointsPerMm, y: placement.pointsPerMm)
        solid.drawEdges(in: context, place, share: 1, opacity: 0.16)
        let center = Path { $0.addLines([CGPoint(x: placement.origin.x, y: 10), CGPoint(x: placement.origin.x, y: size.height)]) }
        context.stroke(center, with: .color(Color(.mark)), style: .init(lineWidth: 1, dash: [14, 5, 3, 5]))
        if let ghost {
            for surface in ghost.surfaces { context.stroke(outline(of: ghost, surface), with: .color(Color(.mutedInk).opacity(0.5)), style: .init(lineWidth: 1, dash: [4, 4])) }
        }
        for surface in shape.surfaces { drawSurface(surface, in: context) }
        switch content {
        case .shape:
            drawDimensions(in: context, selection)
            drawBalance(in: context, model)
            if let selection { drawHandles(in: context, selection) }
            if showsInsertButtons { drawInsertButtons(in: context) }
        case .spar(let positionMm):
            drawSpar(in: context, atMm: positionMm, hasJoiner: false)
            drawDimensions(in: context, nil)
        case .wingJoiner(let positionMm):
            drawSpar(in: context, atMm: positionMm, hasJoiner: true)
            drawDimensions(in: context, nil)
        }
    }

    private func drawGrid(in context: GraphicsContext) {
        let stepMm = [5.0, 10, 20, 50, 100, 200, 500].first { $0 * placement.pointsPerMm >= 9 } ?? 1000
        let step = stepMm * placement.pointsPerMm
        for (isMajor, color) in [(false, Color(.gridMinor)), (true, Color(.grid))] {
            let lines = Path { path in
                for (start, length, isVertical) in [(placement.origin.x, size.width, true), (placement.origin.y, size.height, false)] {
                    let first = Int((-start / step).rounded(.up))
                    let last = Int(((length - start) / step).rounded(.down))
                    guard first <= last else { continue }
                    for index in first...last where (index % 5 == 0) == isMajor {
                        let place = start + Double(index) * step
                        path.move(to: isVertical ? CGPoint(x: place, y: 0) : CGPoint(x: 0, y: place))
                        path.addLine(to: isVertical ? CGPoint(x: place, y: size.height) : CGPoint(x: size.width, y: place))
                    }
                }
            }
            context.stroke(lines, with: .color(color), lineWidth: 1)
        }
        drawText(String(localized: "Grid \(stepMm.text()) mm"), at: CGPoint(x: size.width - 10, y: size.height - 12), .trailing, in: context, isSoft: true)
    }

    private func outline(of shape: PlanShape, _ surface: PlanSurface) -> Path {
        let sections = shape.sections(of: surface)
        let line = { (share: Double) in edge(of: sections, share: share, offsetMm: shape.offsetMm(of: surface)) }
        return Path { path in
            path.addLines(line(0) + line(1).reversed())
            path.closeSubpath()
        }
    }

    private func edge(of sections: [WingSection], share: Double, offsetMm: Double) -> [CGPoint] {
        sections.map { placement.point($0.positionMm, offsetMm + ($0.sweepOffsetMm ?? 0) + $0.chordMm * share) }
    }

    private func drawSurface(_ surface: PlanSurface, in context: GraphicsContext) {
        let sections = shape.sections(of: surface)
        let offsetMm = shape.offsetMm(of: surface)
        let path = outline(of: shape, surface)
        context.fill(path, with: .color(Color(.surface).opacity(0.85)))
        context.stroke(path, with: .color(Color(.ink)), style: .init(lineWidth: 1.6, lineJoin: .round))
        let breaks = Path { path in
            for section in sections.dropFirst().dropLast() { path.addLines([0, 1].flatMap { edge(of: [section], share: $0, offsetMm: offsetMm) }) }
        }
        context.stroke(breaks, with: .color(Color(.ink)), lineWidth: 0.8)
        let quarter = Path { $0.addLines(edge(of: sections, share: 0.25, offsetMm: offsetMm)) }
        context.stroke(quarter, with: .color(Color(.mutedInk)), style: .init(lineWidth: 0.8, dash: [8, 4]))
    }

    private func drawSpar(in context: GraphicsContext, atMm positionMm: Double, hasJoiner: Bool) {
        let sections = shape.wing
        let frontMm = { sections.value(atMm: $0) { $0.sweepOffsetMm } ?? 0 }
        let chordMm = { sections.value(atMm: $0) { $0.chordMm } ?? 0 }
        let centerMm = { frontMm($0) + chordMm($0) * Self.sparChordShare }
        let side = { (sign: Double) in
            sections.map { section in
                let widthMm = sections.value(atMm: section.positionMm) { $0.sparWidthMm } ?? 0
                return placement.point(section.positionMm, centerMm(section.positionMm) + sign * widthMm / 2)
            }
        }
        let spar = Path { path in
            path.addLines(side(-1) + side(1).reversed())
            path.closeSubpath()
        }
        context.fill(spar, with: .color(Color(.mutedInk)))
        context.stroke(spar, with: .color(Color(.mutedInk)), lineWidth: 1)
        let tipMm = sections.last?.positionMm ?? 0
        let atMm = min(positionMm, tipMm)
        let cut = Path { $0.addLines([placement.point(atMm, frontMm(atMm)), placement.point(atMm, frontMm(atMm) + chordMm(atMm))]) }
        context.stroke(cut, with: .color(Color(.mark)), lineWidth: 2)
        guard hasJoiner else { return }
        let ends = [max(0, atMm - Self.joinerHalfLengthMm), min(tipMm, atMm + Self.joinerHalfLengthMm)]
        let joiner = Path { $0.addLines(ends.map { placement.point($0, centerMm($0)) }) }
        context.stroke(joiner, with: .color(Color(.mark)), style: .init(lineWidth: 4, lineCap: .round))
    }

    private func drawDimensions(in context: GraphicsContext, _ selection: PlanSelection?) {
        var lines = Path()
        let line = { (points: [CGPoint]) in lines.addLines(points) }
        let tick = { (x: Double, y: Double) in lines.addLines([CGPoint(x: x - 4, y: y + 4), CGPoint(x: x + 4, y: y - 4)]) }
        let frontY = shape.wing.map { placement.point(0, $0.sweepOffsetMm ?? 0).y }.min() ?? 0
        let topY = max(28, frontY - 64)
        var innerX: Double?
        for (index, section) in shape.wing.enumerated() {
            let front = placement.point(section.positionMm, section.sweepOffsetMm ?? 0)
            line([CGPoint(x: front.x, y: max(topY, front.y - 8)), CGPoint(x: front.x, y: topY - 6)])
            tick(front.x, topY)
            if let from = innerX {
                line([CGPoint(x: from, y: topY), CGPoint(x: front.x, y: topY)])
                if front.x - from > 34 {
                    let widthMm = section.positionMm - shape.wing[index - 1].positionMm
                    drawText(widthMm.text(), at: CGPoint(x: (from + front.x) / 2, y: topY - 10), .center, in: context)
                }
            }
            innerX = front.x
        }
        for surface in shape.surfaces {
            let sections = shape.sections(of: surface)
            for index in labeled(sections, selected: selection?.surface == surface ? selection?.index : nil) {
                let section = sections[index]
                let isTip = index == sections.count - 1
                let top = placement.point(section.positionMm, shape.offsetMm(of: surface) + (section.sweepOffsetMm ?? 0))
                let middle = CGPoint(x: top.x + (isTip ? 12 : -8), y: top.y + section.chordMm * placement.pointsPerMm / 2)
                drawText(section.chordMm.text(), at: middle, isTip ? .leading : .trailing, in: context)
                if index > 0, let sweepMm = section.sweepOffsetMm, sweepMm.rounded() != 0 {
                    drawText((sweepMm > 0 ? "+" : "") + sweepMm.text(), at: CGPoint(x: top.x + 11, y: top.y - 12), .leading, in: context, isSoft: true)
                }
            }
        }
        if let tail = shape.tail {
            let x = placement.origin.x - 30
            let (wing, end) = (placement.origin.y, placement.point(0, tail.distanceFromWingMm).y)
            line([CGPoint(x: x, y: wing), CGPoint(x: x, y: end)])
            for y in [wing, end] {
                line([CGPoint(x: x - 5, y: y), CGPoint(x: placement.origin.x - 12, y: y)])
                tick(x, y)
            }
            var turned = context
            turned.translateBy(x: x - 9, y: (wing + end) / 2)
            turned.rotate(by: .degrees(-90))
            drawText(tail.distanceFromWingMm.text(), at: .zero, .center, in: turned)
        }
        context.stroke(lines, with: .color(Color(.mutedInk)), lineWidth: 0.8)
    }

    /// The sections whose labels do not collide. The selected one always gets a label.
    private func labeled(_ sections: [WingSection], selected: Int?) -> [Int] {
        ([selected, 0, sections.count - 1].compactMap { $0 } + sections.indices).reduce(into: []) { chosen, index in
            guard sections.indices.contains(index) else { return }
            let isFree = chosen.allSatisfy { abs(sections[$0].positionMm - sections[index].positionMm) * placement.pointsPerMm >= 48 }
            if isFree { chosen.append(index) }
        }
    }

    private func drawBalance(in context: GraphicsContext, _ model: ModelContext) {
        guard let stability = model.result.stability else { return }
        let gravityMm = stability.centersOfGravityMm[model.level]
        let (gravity, neutral) = (placement.point(0, gravityMm), placement.point(0, stability.neutralPointMm))
        let gap = max(0, 16 - abs(neutral.y - gravity.y)) / 2 * (neutral.y < gravity.y ? -1 : 1)
        let circle = Path(ellipseIn: CGRect(x: gravity.x - 7, y: gravity.y - 7, width: 14, height: 14))
        context.fill(circle, with: .color(Color(.paper)))
        let quarters = Path { path in
            for start in [0.0, 180] {
                path.move(to: gravity)
                path.addArc(center: gravity, radius: 7, startAngle: .degrees(start), endAngle: .degrees(start + 90), clockwise: false)
                path.closeSubpath()
            }
        }
        context.fill(quarters, with: .color(Color(.mark)))
        context.stroke(circle, with: .color(Color(.mark)), lineWidth: 1.5)
        let cross = Path { path in
            path.addLines([CGPoint(x: neutral.x - 6, y: neutral.y), CGPoint(x: neutral.x + 6, y: neutral.y)])
            path.addLines([CGPoint(x: neutral.x, y: neutral.y - 6), CGPoint(x: neutral.x, y: neutral.y + 6)])
        }
        context.stroke(cross, with: .color(Color(.ink)), lineWidth: 1.5)
        drawText(String(localized: "CG \(gravityMm.text())"), at: CGPoint(x: gravity.x + 13, y: gravity.y - gap), .leading, in: context, color: Color(.mark))
        drawText(String(localized: "NP \(stability.neutralPointMm.text())"), at: CGPoint(x: neutral.x + 13, y: neutral.y + gap), .leading, in: context)
    }

    private func drawHandles(in context: GraphicsContext, _ selection: PlanSelection) {
        for surface in shape.surfaces {
            for (index, section) in shape.sections(of: surface).enumerated() {
                let isSelected = selection == PlanSelection(surface: surface, index: index)
                for part in [PlanShape.Part.leadingEdge, .trailingEdge] where PlanShape.hasHandle(surface, index, part) {
                    let depthMm = (section.sweepOffsetMm ?? 0) + (part == .leadingEdge ? 0 : section.chordMm)
                    let center = placement.point(section.positionMm, shape.offsetMm(of: surface) + depthMm)
                    let radius = isSelected ? 7.5 : 5
                    let handle = Path(ellipseIn: CGRect(x: center.x - radius, y: center.y - radius, width: 2 * radius, height: 2 * radius))
                    context.fill(handle, with: .color(isSelected ? .accentColor : Color(.paper)))
                    context.stroke(handle, with: .color(isSelected ? Color(.paper) : .accentColor), lineWidth: 2)
                }
            }
        }
    }

    private func drawInsertButtons(in context: GraphicsContext) {
        for place in placement.insertPlaces(in: shape) {
            let circle = Path(ellipseIn: CGRect(x: place.center.x - 11, y: place.center.y - 11, width: 22, height: 22))
            context.fill(circle, with: .color(Color(.paper)))
            context.stroke(circle, with: .color(.accentColor), lineWidth: 1)
            let plus = Path { path in
                path.addLines([CGPoint(x: place.center.x - 5, y: place.center.y), CGPoint(x: place.center.x + 5, y: place.center.y)])
                path.addLines([CGPoint(x: place.center.x, y: place.center.y - 5), CGPoint(x: place.center.x, y: place.center.y + 5)])
            }
            context.stroke(plus, with: .color(.accentColor), lineWidth: 1.6)
        }
    }

    private func drawText(_ text: String, at point: CGPoint, _ anchor: UnitPoint, in context: GraphicsContext, isSoft: Bool = false, color: Color = Color(.ink)) {
        let label = Text(text).font(.caption.weight(isSoft ? .regular : .semibold)).foregroundStyle(isSoft ? Color(.mutedInk) : color)
        context.draw(label, at: point, anchor: anchor)
    }
}

extension [WingSection] {
    /// On the straight line between the sections that have the value.
    func value(atMm positionMm: Double, _ value: (WingSection) -> Double?) -> Double? {
        var inner: (positionMm: Double, value: Double)?
        for section in self {
            guard let own = value(section) else { continue }
            if section.positionMm >= positionMm {
                guard let inner, inner.positionMm < section.positionMm else { return own }
                return inner.value + (own - inner.value) * (positionMm - inner.positionMm) / (section.positionMm - inner.positionMm)
            }
            inner = (section.positionMm, own)
        }
        return inner?.value
    }
}
