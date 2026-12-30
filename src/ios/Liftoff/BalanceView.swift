import SwiftUI

/// Center of gravity, neutral point and decalage.
struct BalanceView: View {
    let model: ModelContext

    var body: some View {
        DrawingAndValues {
            if let stability = model.result.stability {
                BalanceFigure(model: model, stability: stability)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .background { GridPaper() }
            } else {
                ContentUnavailableView("No center of gravity yet", systemImage: "scalemass")
            }
        } values: {
            Cards {
                if let stability = model.result.stability {
                    level
                    adopted
                    facts(stability)
                    table(stability)
                } else if let problem = model.result.problem {
                    ProblemRow(problem)
                }
            }
        }
    }

    @ViewBuilder private var level: some View {
        Section {
            NumberRow(term: .liftCoefficient, step: 0.1, decimals: 2, range: Limits.liftCoefficient, value: model.variant.design.liftCoefficient) {
                model.variant.design.liftCoefficient = $0
            }
        }
        Section {
            ForEach(StabilityLevel.allCases) { level in
                let isSelected = level == model.level
                Button {
                    model.level = level
                } label: {
                    HStack {
                        Text(level.name)
                        Spacer()
                        Text((model.result.stability?.centersOfGravityMm[level]).text(unit: "mm")).monospacedDigit().fontWeight(.semibold)
                    }
                    .padding(.horizontal, 10)
                    .frame(minHeight: 40)
                    .background(isSelected ? Color(.selected) : .clear, in: .rect(cornerRadius: 7))
                    .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityAddTraits(isSelected ? .isSelected : [])
                .outsideCard()
            }
        } header: {
            TermLabel(term: .stabilityLevel)
        } footer: {
            Text(model.level.use)
        }
    }

    @ViewBuilder private var adopted: some View {
        if let centerOfGravityMm = model.variant.design.centerOfGravityMm {
            Section {
                ResultRow(term: .adoptedBalance, value: centerOfGravityMm.text(1, unit: "mm"))
                if let decalageDegrees = model.variant.design.decalageDegrees {
                    ResultRow(term: .decalage, value: decalageDegrees.text(1, unit: "°"))
                }
                Button("Remove", role: .destructive) {
                    model.variant.design.centerOfGravityMm = nil
                    model.variant.design.decalageDegrees = nil
                }
                .wideButton()
            }
        }
    }

    private func facts(_ stability: Stability) -> some View {
        Section {
            ResultRow(term: .neutralPoint, value: stability.neutralPointMm.text(unit: "mm"))
            ResultRow(term: .neutralPointMethods, name: "Althaus", value: stability.althausMm.text(unit: "mm"))
            ResultRow(term: .neutralPointMethods, name: "Perseke", value: stability.persekeMm.text(unit: "mm"))
            ResultRow(term: .neutralPointMethods, name: "Schenk", value: stability.schenkMm.text(unit: "mm"))
            ResultRow(term: .meanAerodynamicChord, value: stability.meanAerodynamicChordMm.text(unit: "mm"))
            ResultRow(term: .tailArm, value: stability.tailArmMm.text(unit: "mm"))
        } footer: {
            if stability.vTail != nil { VTailNote(vTail: stability.vTail) }
        }
    }

    private func table(_ stability: Stability) -> some View {
        let range = model.variant.neutralPoint
        let lowest = range?.minLiftCoefficient ?? Usual.lowestLiftCoefficient
        let highest = range?.maxLiftCoefficient ?? Usual.highestLiftCoefficient
        let design = model.variant.design.liftCoefficient ?? 0
        return Section("Center of gravity by lift, in mm") {
            NumberRow(term: .lowestLiftCoefficient, step: 0.1, decimals: 2, range: Limits.liftCoefficient.lowerBound...max(0.1, highest), value: lowest) {
                model.variant.enterLowestLiftCoefficient($0)
            }
            NumberRow(term: .highestLiftCoefficient, step: 0.1, decimals: 2, range: min(1.2, lowest)...Limits.liftCoefficient.upperBound, value: highest) {
                model.variant.enterHighestLiftCoefficient($0)
            }
            ValueTable(
                heads: [String(localized: "CL"), Term.centerOfPressure.name] + StabilityLevel.allCases.map(\.name) + [Term.decalage.name],
                rows: stability.range.map { row in
                    .init(
                        cells: [row.liftCoefficient.text(2), row.centerOfPressureMm.text()]
                            + StabilityLevel.allCases.map { row.centersOfGravityMm[$0].text() }
                            + [row.decalageDegrees.text(1, unit: "°")],
                        isSelected: abs(row.liftCoefficient - design) < 0.01
                    )
                }
            )
        }
    }
}

/// The airfoil of the wing root on a balance, with the center of gravity as a big number.
private struct BalanceFigure: View {
    let model: ModelContext
    let stability: Stability

    @State private var outline: [OutlinePoint] = []

    private var centerOfGravityMm: Double { stability.centersOfGravityMm[model.level] }
    private var chordMm: Double { model.variant.wing.sections[0].chordMm }
    private var isStable: Bool { centerOfGravityMm < stability.neutralPointMm }

    var body: some View {
        VStack(spacing: 4) {
            Text(centerOfGravityMm.text(unit: "mm"))
                .font(.largeTitle.weight(.semibold))
                .monospacedDigit()
                .foregroundStyle(Color(.ink))
                .contentTransition(.numericText())
            Text("behind the leading edge of the wing root").font(.footnote).foregroundStyle(Color(.mutedInk))
            if !isStable {
                Label(String(localized: "Unstable: behind the neutral point"), systemImage: "exclamationmark.triangle").foregroundStyle(Color(.problem))
            }
            figure.frame(maxHeight: 190)
        }
        .padding()
        .animation(.default, value: model.level)
        .task(id: model.variant.wing.sections[0].airfoil) {
            guard let name = model.variant.wing.sections[0].airfoil else { return outline = [] }
            outline = model.file.airfoilOutline(name: name) ?? []
        }
        .accessibilityElement(children: .combine)
    }

    private var figure: some View {
        Canvas { context, size in
            let frontMm = min(0, centerOfGravityMm)
            let backMm = max(chordMm, stability.neutralPointMm, centerOfGravityMm)
            let scale = (size.width - 40) / (backMm - frontMm)
            let x = { (mm: Double) in 20 + (mm - frontMm) * scale }
            let y = size.height * 0.42
            let airfoil = AirfoilShape(outline: outline).path(in: CGRect(x: x(0), y: y - 1, width: chordMm * scale, height: 2))
            context.fill(airfoil, with: .color(Color(.surface)))
            context.stroke(airfoil, with: .color(Color(.ink)), lineWidth: 1.5)
            if outline.isEmpty {
                context.stroke(Path { $0.addLines([CGPoint(x: x(0), y: y), CGPoint(x: x(chordMm), y: y)]) }, with: .color(Color(.ink)), lineWidth: 2)
            }

            let foot = y + size.height * 0.22
            for level in StabilityLevel.allCases where level != model.level {
                mark(in: context, x: x(stability.centersOfGravityMm[level]), from: y - 14, to: foot, Color(.mutedInk))
            }
            let neutralX = x(stability.neutralPointMm)
            mark(in: context, x: neutralX, from: y - 24, to: foot, Color(.ink), dash: [4, 3])
            context.draw(
                Text("NP \(stability.neutralPointMm.text())").font(.caption).foregroundStyle(Color(.ink)),
                at: CGPoint(x: min(neutralX, size.width - 34), y: y - 34)
            )

            let centerX = x(centerOfGravityMm)
            mark(in: context, x: centerX, from: y - 24, to: foot, Color(.mark), width: 2)
            let support = Path {
                $0.addLines([CGPoint(x: centerX, y: foot), CGPoint(x: centerX + 14, y: foot + 24), CGPoint(x: centerX - 14, y: foot + 24)])
                $0.closeSubpath()
            }
            context.fill(support, with: .color(Color(.mark)))
        }
    }

    private func mark(in context: GraphicsContext, x: Double, from top: Double, to bottom: Double, _ color: Color, width: Double = 1, dash: [Double] = []) {
        let line = Path { $0.addLines([CGPoint(x: x, y: top), CGPoint(x: x, y: bottom)]) }
        context.stroke(line, with: .color(color), style: .init(lineWidth: width, dash: dash.map { CGFloat($0) }))
    }
}

/// Numbers in columns. It scrolls sideways where the screen is too narrow.
struct ValueTable: View {
    struct Row {
        let cells: [String]
        var isSelected = false
        var isUncertain = false
    }

    let heads: [String]
    let rows: [Row]

    var body: some View {
        ScrollView(.horizontal) {
            Grid(alignment: .trailing, horizontalSpacing: 0, verticalSpacing: 0) {
                GridRow {
                    ForEach(heads.indices, id: \.self) { cell(heads[$0]).font(.caption).foregroundStyle(Color(.muted)) }
                }
                ForEach(rows.indices, id: \.self) { index in
                    let row = rows[index]
                    Separator().gridCellUnsizedAxes(.horizontal)
                    GridRow {
                        ForEach(row.cells.indices, id: \.self) {
                            cell(row.cells[$0]).background(row.isSelected ? Color(.selected) : .clear)
                        }
                    }
                    .monospacedDigit()
                    .fontWeight(row.isSelected ? .semibold : .regular)
                    .foregroundStyle(row.isUncertain ? Color(.muted) : Color(.text))
                }
            }
            .padding(.vertical, 4)
        }
        .scrollBounceBehavior(.basedOnSize, axes: .horizontal)
    }

    private func cell(_ text: String) -> some View {
        Text(text).padding(.horizontal, 8).padding(.vertical, 5).frame(maxWidth: .infinity, alignment: .trailing)
    }
}

/// The chord fills the width. The chord line lies in the middle.
private struct AirfoilShape: Shape {
    let outline: [OutlinePoint]

    func path(in rect: CGRect) -> Path {
        var path = Path()
        guard !outline.isEmpty else { return path }
        path.addLines(outline.map { CGPoint(x: rect.minX + $0.x * rect.width, y: rect.midY - $0.y * rect.width) })
        path.closeSubpath()
        return path
    }
}
