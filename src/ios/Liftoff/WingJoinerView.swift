import SwiftUI

/// The rod that connects the parts of the wing.
struct WingJoinerView: View {
    let model: ModelContext

    @State private var positionMm = 0.0

    var body: some View {
        DrawingAndValues {
            PlanDrawing(model: model, content: .wingJoiner(positionMm: positionMm), selection: .constant(nil))
        } values: {
            Cards {
                if let spar = model.result.spar, let station = spar.station(at: positionMm) {
                    joiner(spar, station)
                } else if let problem = model.result.sparProblem {
                    ProblemRow(problem)
                }
                LoadCard(model: model)
                StrengthNote()
            }
        }
    }

    private func joiner(_ spar: Spar, _ station: SparStation) -> some View {
        Section {
            ChoiceRow(name: "Shape", selection: model.$variant.joinerShape, options: [(.round, "Round"), (.rectangular, "Rectangular")])
            if let last = spar.stations.last, last.positionMm > 0 {
                VStack(alignment: .leading) {
                    HStack {
                        Text("Position of the joiner from the center")
                        Spacer()
                        Text(station.positionMm.text(unit: "mm")).monospacedDigit().fontWeight(.semibold)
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
                    .foregroundStyle(rod.fits ? AnyShapeStyle(Color(.muted)) : AnyShapeStyle(Color(.problem)))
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
}
