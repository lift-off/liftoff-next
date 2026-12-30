import Charts
import SwiftUI

/// The spar.
struct SparView: View {
    let model: ModelContext

    /// The station that the user looks at.
    @State private var positionMm = 0.0
    @State private var isBuilding = false

    private var isCarbon: Bool { model.variant.sparConstruction == .carbon }

    var body: some View {
        DrawingAndValues {
            PlanDrawing(model: model, content: .spar(positionMm: positionMm), selection: .constant(nil))
        } values: {
            Cards {
                if let spar = model.result.spar, let station = spar.station(at: positionMm) {
                    chart(spar, station)
                    if let build = spar.rovingBuild { buildButton(build) }
                    cut(station)
                } else if let problem = model.result.sparProblem {
                    ProblemRow(problem)
                }
                LoadCard(model: model)
                widths
                StrengthNote()
            }
        }
        .sheet(isPresented: $isBuilding) {
            if let spar = model.result.spar, let build = spar.rovingBuild {
                SparBuildView(model: model, stations: spar.stations, build: build).presentationSizing(.page)
            }
        }
    }

    private func buildButton(_ build: RovingBuild) -> some View {
        Section {
            Button("Build the spar") { isBuilding = true }.wideButton(isPrimary: true)
        } footer: {
            if build.isChanged {
                Text("The model has changed. The spar needs other rovings.").foregroundStyle(Color(.problem))
            } else if build.laidInAllCaps > 0 {
                Text("\(build.laidInAllCaps) of \(build.caps.count * Int(build.countPerCap))")
            } else {
                Text("Rovings to cut and a list to check off")
            }
        }
    }

    private func amount(_ station: SparStation) -> Double {
        isCarbon ? Double(station.rovingCount) : station.sparCapHeightMm
    }

    private func chart(_ spar: Spar, _ selected: SparStation) -> some View {
        Section {
            VStack(alignment: .leading, spacing: 8) {
                TermLabel(
                    term: .rovings,
                    name: isCarbon ? String(localized: "Rovings per cap, every 100 mm from the center") : String(localized: "Height of the pine caps in mm, every 100 mm from the center")
                )
                .fontWeight(.semibold)
                Chart(spar.stations, id: \.positionMm) { station in
                    RectangleMark(
                        xStart: .value("Position", station.positionMm - 35),
                        xEnd: .value("Position", station.positionMm + 35),
                        yStart: .value("Amount", 0),
                        yEnd: .value("Amount", amount(station))
                    )
                        .foregroundStyle(station == selected ? Color(.mark) : Color.accentColor)
                        .annotation(position: .top) {
                            if station == selected { Text(amount(station).text(isCarbon ? 0 : 1)).font(.caption).bold() }
                        }
                }
                .chartOverlay { selection(in: $0) }
                .chartXScale(domain: -50...(spar.stations.last?.positionMm ?? 0) + 50)
                .chartXAxisLabel("mm")
                .frame(height: 170)
            }
            .padding(.vertical, 4)
        } footer: {
            Text("Calculated with \(spar.maxLiftN.text()) N of lift, spread evenly over the wingspan, and 1.6 mm sheeting.")
        }
    }

    /// A tap or a finger that moves sideways selects a station. `chartXSelection` ignores a short tap.
    private func selection(in chart: ChartProxy) -> some View {
        GeometryReader { geometry in
            let select = { (location: CGPoint) in
                guard let plot = chart.plotFrame, let touched: Double = chart.value(atX: location.x - geometry[plot].minX) else { return }
                positionMm = touched
            }
            Color.clear.contentShape(.rect)
                .onTapGesture(perform: select)
                .gesture(SidewaysPan(onMove: select))
        }
    }

    private func cut(_ station: SparStation) -> some View {
        Section("Cut at \(station.positionMm.text()) mm") {
            CrossSection(station: station, rod: nil).frame(height: 110).frame(maxWidth: .infinity)
            ResultRow(term: .sparWidth, value: station.sparWidthMm.text(1, unit: "mm"))
            ResultRow(term: .sparCap, value: station.sparCapHeightMm.text(2, unit: "mm"))
            ResultRow(term: .shearWeb, value: station.shearWebHeightMm.text(1, unit: "mm"))
            ResultRow(term: .shearWebThickness, value: station.shearWebThicknessMm.text(2, unit: "mm"))
            ResultRow(term: .bendingMoment, value: station.bendingMomentNm.text(1, unit: "Nm"))
            ResultRow(term: .shearForce, value: station.shearForceN.text(unit: "N"))
            ResultRow(term: .coreShearCapacity, value: station.coreShearCapacityN.text(unit: "N"))
        }
    }

    private var widths: some View {
        Section("Spar width") {
            let sections = model.variant.wing.sections
            ForEach(sections.indices, id: \.self) { index in
                NumberRow(term: .sparWidth, name: sectionName(index, of: sections.count), unit: "mm", decimals: 1, range: Limits.sparWidthMm, value: sections[index].sparWidthMm) {
                    model.variant.wing.sections[index].sparWidthMm = $0
                }
            }
        }
    }
}

/// A finger that moves sideways. Unlike `DragGesture`, it lets the page scroll up and down.
private struct SidewaysPan: UIGestureRecognizerRepresentable {
    let onMove: (CGPoint) -> Void

    func makeCoordinator(converter: CoordinateSpaceConverter) -> Coordinator { Coordinator() }

    func makeUIGestureRecognizer(context: Context) -> UIPanGestureRecognizer {
        let pan = UIPanGestureRecognizer()
        pan.delegate = context.coordinator
        return pan
    }

    func handleUIGestureRecognizerAction(_ pan: UIPanGestureRecognizer, context: Context) {
        if pan.state == .began || pan.state == .changed { onMove(context.converter.localLocation) }
    }

    final class Coordinator: NSObject, UIGestureRecognizerDelegate {
        func gestureRecognizerShouldBegin(_ recognizer: UIGestureRecognizer) -> Bool {
            guard let pan = recognizer as? UIPanGestureRecognizer else { return false }
            let velocity = pan.velocity(in: pan.view)
            return abs(velocity.x) > abs(velocity.y)
        }
    }
}

/// The load that the spar and the wing joiner must carry.
struct LoadCard: View {
    let model: ModelContext

    var body: some View {
        Section("Load") {
            ChoiceRow(
                name: "Material", selection: Binding { model.variant.sparConstruction } set: { value in model.variant.changeSpar { $0.construction = value } },
                options: [(.carbon, "Carbon"), (.pine, "Pine")]
            )
            Menu {
                ForEach(LoadCase.all(for: model.variant.sparConstruction)) { load in
                    Button("\(load.name): \(load.speedMPerS.text()) m/s") {
                        model.variant.changeSpar {
                            $0.maxLiftCoefficient = load.liftCoefficient
                            $0.maxSpeedMPerS = load.speedMPerS
                        }
                    }
                }
            } label: {
                OpenRow(title: String(localized: "Usual loads"), value: loadName)
            }
            NumberRow(term: .sparLiftCoefficient, step: 0.1, decimals: 2, range: Limits.sparLiftCoefficient, value: liftCoefficient) { value in
                model.variant.changeSpar { $0.maxLiftCoefficient = value }
            }
            NumberRow(term: .sparSpeed, unit: "m/s", step: 5, decimals: 1, range: Limits.sparSpeedMPerS, value: speedMPerS) { value in
                model.variant.changeSpar { $0.maxSpeedMPerS = value }
            }
        }
    }

    private var liftCoefficient: Double { model.variant.spar?.maxLiftCoefficient ?? Usual.sparLiftCoefficient }
    private var speedMPerS: Double { model.variant.spar?.maxSpeedMPerS ?? Usual.sparSpeedMPerS }

    private var loadName: String {
        let cases = LoadCase.all(for: model.variant.sparConstruction)
        return cases.first { $0.speedMPerS == speedMPerS && $0.liftCoefficient == liftCoefficient }?.name ?? String(localized: "own")
    }
}

struct StrengthNote: View {
    var body: some View {
        Section {} footer: {
            Text("The calculation follows the proven formulas of the classic Liftoff. A safety margin is not included. Liftoff calculates, but how strong the model is in the end depends a lot on how carefully you build and which material you use. So plan a reserve.")
        }
    }
}

extension Spar {
    /// The nearest one that Liftoff calculated.
    func station(at positionMm: Double) -> SparStation? {
        stations.min { abs($0.positionMm - positionMm) < abs($1.positionMm - positionMm) }
    }
}

/// Spar caps, web and the joiner between them, to scale.
struct CrossSection: View {
    struct Rod {
        let size: CGSize
        let isRound: Bool
    }

    let station: SparStation
    let rod: Rod?

    var body: some View {
        Canvas { context, size in
            let (width, cap, web) = (station.sparWidthMm, station.sparCapHeightMm, station.shearWebHeightMm)
            let height = web + 2 * cap
            let scale = min(size.width / max(width, rod?.size.width ?? 0), size.height / max(height, rod?.size.height ?? 0)) * 0.95
            let box = { (boxWidth: Double, boxHeight: Double, top: Double) in
                CGRect(x: size.width / 2 - boxWidth / 2 * scale, y: size.height / 2 + top * scale, width: boxWidth * scale, height: boxHeight * scale)
            }
            context.fill(Path(box(width, web, -web / 2)), with: .color(Color(.surface)))
            context.fill(Path(box(width, cap, -height / 2)), with: .color(Color(.mutedInk)))
            context.fill(Path(box(width, cap, web / 2)), with: .color(Color(.mutedInk)))
            if let rod {
                let frame = box(rod.size.width, rod.size.height, -rod.size.height / 2)
                context.fill(rod.isRound ? Path(ellipseIn: frame) : Path(frame), with: .color(Color(.mark)))
            }
        }
        .accessibilityHidden(true)
    }
}
