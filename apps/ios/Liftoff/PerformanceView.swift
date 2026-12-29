import Charts
import SwiftUI

/// Glide ratio and sink rate over the speed.
struct PerformanceView: View {
    let model: ModelContext

    @State private var touchedSpeed: Double?

    var body: some View {
        if let performance = model.result.performance, !performance.points.isEmpty {
            let points = performance.points
            let selected = selectedIndex(in: points)
            ColoredForm {
                Section {
                    chart(.glideRatio, points, selected, decimals: 1, value: \.glideRatio)
                    chart(.sinkRate, points, selected, decimals: 2, value: \.sinkRateMPerS)
                } footer: {
                    if points.contains(where: \.isUncertain) {
                        Text("Pale rows and dashed lines are uncertain: the airfoil data does not reach that far.")
                    }
                }
                Section { table(points, selected) }
                Section {
                    ResultRow(term: .performanceIndex, name: String(localized: "Allround"), value: performance.allroundIndex.text(2))
                    ResultRow(term: .performanceIndex, name: String(localized: "Thermal"), value: performance.thermalIndex.text(2))
                    ResultRow(term: .performanceIndex, name: String(localized: "Speed"), value: performance.speedIndex.text(2))
                } header: {
                    TermLabel(term: .performanceIndex)
                }
            }
        } else {
            ColoredForm {
                if let problem = model.result.problem {
                    ProblemRow(problem)
                } else {
                    ProblemRow(text: String(localized: "There are no polars for these airfoils."))
                }
            }
        }
    }

    /// The point under the finger, otherwise the one that the model is designed for.
    private func selectedIndex(in points: [PerformancePoint]) -> Int {
        let distance: (PerformancePoint) -> Double = { point in
            if let touchedSpeed { return abs(point.speedMPerS - touchedSpeed) }
            return abs(point.liftCoefficient - (model.variant.design.liftCoefficient ?? 0))
        }
        return points.indices.min { distance(points[$0]) < distance(points[$1]) } ?? 0
    }

    private func chart(_ term: Term, _ points: [PerformancePoint], _ selected: Int, decimals: Int, value: KeyPath<PerformancePoint, Double>) -> some View {
        let point = points[selected]
        return VStack(alignment: .leading, spacing: 8) {
            HStack(alignment: .firstTextBaseline) {
                TermLabel(term: term).font(.headline)
                Spacer()
                Text("\(point[keyPath: value].text(decimals)) at \(point.speedMPerS.text(1)) m/s").monospacedDigit().foregroundStyle(.secondary)
            }
            Chart {
                ForEach(lines(points), id: \.name) { line in
                    ForEach(line.points, id: \.speedMPerS) {
                        LineMark(x: .value("Speed", $0.speedMPerS), y: .value(term.name, $0[keyPath: value]), series: .value("Part", line.name))
                    }
                    .lineStyle(.init(lineWidth: 2, dash: line.isUncertain ? [4, 4] : []))
                    .foregroundStyle(Color.accentColor.opacity(line.isUncertain ? 0.5 : 1))
                }
                RuleMark(x: .value("Speed", point.speedMPerS)).foregroundStyle(Color(.mark).opacity(0.4))
                PointMark(x: .value("Speed", point.speedMPerS), y: .value(term.name, point[keyPath: value])).foregroundStyle(Color(.mark))
            }
            .chartXSelection(value: $touchedSpeed)
            .chartYScale(domain: .automatic(includesZero: true))
            .chartXScale(domain: .automatic(includesZero: false))
            .chartXAxisLabel("m/s")
            .frame(height: 170)
        }
        .padding(.vertical, 4)
    }

    private struct Line {
        let name: String
        let isUncertain: Bool
        var points: [PerformancePoint]
    }

    /// A piece between two points is uncertain if one of them is.
    private func lines(_ points: [PerformancePoint]) -> [Line] {
        var lines: [Line] = []
        for (from, to) in zip(points, points.dropFirst()) {
            let isUncertain = from.isUncertain || to.isUncertain
            if lines.last?.isUncertain == isUncertain {
                lines[lines.count - 1].points.append(to)
            } else {
                lines.append(Line(name: "\(lines.count)", isUncertain: isUncertain, points: [from, to]))
            }
        }
        return lines
    }

    private func table(_ points: [PerformancePoint], _ selected: Int) -> some View {
        ValueTable(
            heads: [String(localized: "CL")] + [Term.speed, .reynolds, .dragCoefficient, .glideRatio, .sinkRate, .decalage].map(\.name),
            rows: points.enumerated().map { index, point in
                .init(
                    cells: [
                        point.liftCoefficient.text(1), point.speedMPerS.text(1), (point.reynolds / 1000).text(), point.dragCoefficient.text(4),
                        point.glideRatio.text(1), point.sinkRateMPerS.text(2), point.decalageDegrees.text(1, unit: "°"),
                    ],
                    isSelected: index == selected,
                    isUncertain: point.isUncertain
                )
            }
        )
    }
}
