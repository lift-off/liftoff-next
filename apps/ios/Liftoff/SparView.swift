import Charts
import SwiftUI

/// The spar and the wing joiner.
struct SparView: View {
    let model: ModelContext

    /// The station that the user looks at.
    @State private var positionMm: Double? = 0

    private var isCarbon: Bool { model.variant.sparConstruction == .carbon }

    var body: some View {
        ColoredForm {
            if let spar = model.result.spar, let station = station(in: spar) {
                chart(spar, station)
                cut(station)
                joiner(spar, station)
            } else if let problem = model.result.sparProblem {
                ProblemRow(problem)
            }
            load
            widths
            Section {} footer: {
                Text("The calculation follows the proven formulas of the classic Liftoff. A safety margin is not included. Liftoff calculates, but how strong the model is in the end depends a lot on how carefully you build and which material you use. So plan a reserve.")
            }
        }
    }

    private func station(in spar: Spar) -> SparStation? {
        spar.stations.min { abs($0.positionMm - (positionMm ?? 0)) < abs($1.positionMm - (positionMm ?? 0)) }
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
                .font(.headline)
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
                .chartXSelection(value: Binding { positionMm } set: { if let touched = $0 { positionMm = touched } })
                .chartXScale(domain: -50...(spar.stations.last?.positionMm ?? 0) + 50)
                .chartXAxisLabel("mm")
                .frame(height: 170)
            }
            .padding(.vertical, 4)
        } footer: {
            Text("Calculated with \(spar.maxLiftN.text()) N of lift, spread evenly over the wingspan, and 1.6 mm sheeting.")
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

    private func joiner(_ spar: Spar, _ station: SparStation) -> some View {
        Section {
            Picker("Shape", selection: model.$variant.joinerShape) {
                Text("Round").tag(JoinerShape.round)
                Text("Rectangular").tag(JoinerShape.rectangular)
            }
            .pickerStyle(.segmented)
            if let last = spar.stations.last, last.positionMm > 0 {
                VStack(alignment: .leading) {
                    HStack {
                        Text("Position of the joiner from the center")
                        Spacer()
                        Text(station.positionMm.text(unit: "mm")).monospacedDigit().foregroundStyle(.secondary)
                    }
                    Slider(value: Binding { station.positionMm } set: { positionMm = $0 }, in: 0...last.positionMm)
                        .accessibilityLabel("Position of the joiner from the center")
                }
            }
            rod(String(localized: "Carbon"), station.wingJoiner.carbon, station)
            rod(String(localized: "Glass"), station.wingJoiner.glass, station)
            rod(String(localized: "Steel"), station.wingJoiner.steel, station)
        } header: {
            TermLabel(term: .joiner)
        }
    }

    private func rod(_ material: String, _ rod: JoinerRod, _ station: SparStation) -> some View {
        let isRound = model.variant.joinerShape == .round
        let sizes = station.wingJoiner
        let room = max(0, isRound ? min(sizes.maxWidthMm, sizes.maxHeightMm) : sizes.maxWidthMm)
        let size = rod.sizeMm.map { (width: $0, height: isRound ? $0 : max(0, sizes.maxHeightMm)) }
        return HStack(spacing: 12) {
            CrossSection(station: station, rod: size.map { .init(size: CGSize(width: $0.width, height: $0.height), isRound: isRound) }).frame(width: 56, height: 56)
            VStack(alignment: .leading) {
                Text(material)
                Text(rod.fits ? "fits, max. \(room.text(1)) mm" : "too big, max. \(room.text(1)) mm")
                    .font(.footnote)
                    .foregroundStyle(rod.fits ? AnyShapeStyle(.secondary) : AnyShapeStyle(.red))
            }
            Spacer()
            if let size {
                Text(isRound ? "ø \(size.width.text(1, unit: "mm"))" : "\(size.width.text(1)) × \(size.height.text(1, unit: "mm"))").monospacedDigit().bold()
            } else {
                Text("–")
            }
        }
        .accessibilityElement(children: .combine)
    }

    private var load: some View {
        Section("Load") {
            Picker("Material", selection: Binding { model.variant.sparConstruction } set: { value in model.variant.changeSpar { $0.construction = value } }) {
                Text("Carbon").tag(SparConstruction.carbon)
                Text("Pine").tag(SparConstruction.pine)
            }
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

/// Spar caps, web and the joiner between them, to scale.
private struct CrossSection: View {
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
            context.fill(Path(box(width, cap, -height / 2)), with: .color(Color(.canopyLight)))
            context.fill(Path(box(width, cap, web / 2)), with: .color(Color(.canopyLight)))
            if let rod {
                let frame = box(rod.size.width, rod.size.height, -rod.size.height / 2)
                context.fill(rod.isRound ? Path(ellipseIn: frame) : Path(frame), with: .color(Color(.mark)))
            }
        }
        .accessibilityHidden(true)
    }
}
