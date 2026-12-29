import SwiftUI

/// Flies the model. Nothing here changes it until the user adopts the values.
struct TestFlightView: View {
    let model: ModelContext
    let isShown: Bool

    @State private var settings: FlightSettings?
    @State private var start = StartMode.glide
    @State private var flown: Flown?
    @State private var flightNumber = 0

    /// A result with the settings that it belongs to.
    private struct Flown {
        let question: Question
        let result: TestFlightResult
    }

    private struct Question: Equatable {
        let variant: Variant
        let mode: CalculationMode
        var settings: FlightSettings?
        let isShown: Bool
    }

    /// What the settings begin with. New values of the model start them again.
    private struct Subject: Equatable {
        let variant: Variant
        let level: StabilityLevel
        let stability: Stability?
        let overview: Overview?
    }

    private var question: Question { Question(variant: model.variant, mode: model.mode, settings: settings, isShown: isShown) }
    private var subject: Subject {
        Subject(variant: model.variant, level: model.level, stability: model.result.stability, overview: model.result.overview)
    }

    var body: some View {
        DrawingAndValues {
            FlightDrawing(
                solid: model.results.solid,
                centerOfGravityMm: settings?.centerOfGravityMm ?? 0,
                result: flown?.result,
                flightNumber: flightNumber,
                isShown: isShown
            )
            .overlay { if settings != nil && flown == nil { ProgressView() } }
        } values: {
            ColoredForm {
                if let result = flown?.result { verdict(result) }
                if let settings {
                    trial(settings)
                } else if let problem = model.result.problem {
                    ProblemRow(problem)
                }
            }
        }
        .onChange(of: subject, initial: true) {
            settings = Trial.first(for: model.variant, model.result, level: model.level, start: start)
            if settings == nil { flown = nil }
        }
        .task(id: question) { await fly() }
    }

    private func fly() async {
        guard isShown, let settings, flown?.question != question else { return }
        // The sliders send many values.
        if flown != nil { try? await Task.sleep(for: .milliseconds(120)) }
        if Task.isCancelled { return }
        var asked = question
        let result = await Self.fly(model.file, model.variant, model.mode, settings)
        if Task.isCancelled { return }
        if let flight = result.flight {
            asked.settings?.decalageDegrees = flight.decalageDegrees
            self.settings = asked.settings
        }
        flown = Flown(question: asked, result: result)
        flightNumber += 1
    }

    nonisolated private static func fly(_ file: OpenModel, _ variant: Variant, _ mode: CalculationMode, _ settings: FlightSettings) async -> TestFlightResult {
        file.fly(variant: variant, mode: mode, settings: settings)
    }

    @ViewBuilder private func verdict(_ result: TestFlightResult) -> some View {
        if let problem = result.problem { ProblemRow(problem) }
        if let flight = result.flight {
            Section {
                VStack(alignment: .leading, spacing: 6) {
                    Label(flight.verdict.name, systemImage: flight.verdict.isGood ? "checkmark.circle.fill" : "exclamationmark.triangle.fill")
                        .font(.headline)
                        .foregroundStyle(flight.verdict.isGood ? .green : .red)
                    ForEach(Trial.advice(for: flight, fitting: result.fitting).map(\.text), id: \.self) { Text($0) }
                }
                ResultRow(term: .speed, value: (flight.trim?.speedMPerS).text(1))
                ResultRow(term: .glideRatio, value: (flight.trim?.glideRatio).text(1))
                ResultRow(term: .sinkRate, value: (flight.trim?.sinkRateMPerS).text(2))
                ResultRow(term: .trimLift, value: (flight.trim?.liftCoefficient).text(2))
                ResultRow(term: .flightMargin, value: flight.staticMarginPercent.text(1, unit: "%"))
            } footer: {
                Text("This is an approximation. It does not replace a careful first flight and does not guarantee that it succeeds.")
            }
        }
    }

    @ViewBuilder private func trial(_ settings: FlightSettings) -> some View {
        let ranges = Trial.Ranges(settings, model.result)
        Section {
            Picker("Start", selection: Binding { start } set: { start = $0; self.settings?.start = $0 }) {
                Text("Glide").tag(StartMode.glide)
                Text("Nose down").tag(StartMode.noseDown)
            }
            .pickerStyle(.segmented)
            Button("Start Again", systemImage: "arrow.counterclockwise") { flightNumber += 1 }
                .disabled(flown?.result.flight == nil)
        } header: {
            TermLabel(term: .startMode)
        }
        Section {
            TrialSlider(term: .trialCenterOfGravity, unit: "mm", step: 0.5, decimals: 1, range: ranges.centerOfGravityMm, value: settings.centerOfGravityMm) {
                self.settings?.centerOfGravityMm = $0
            }
            TrialSlider(term: .decalage, unit: "°", step: 0.1, decimals: 1, range: ranges.decalageDegrees, value: settings.decalageDegrees ?? 0) {
                self.settings?.decalageDegrees = $0
            }
            if let fitting = flown?.result.fitting?.decalageDegrees {
                Button("Set Fitting Decalage") { self.settings?.decalageDegrees = fitting }
                    .disabled(fitting == settings.decalageDegrees)
            }
            TrialSlider(term: .mass, unit: "g", step: 10, decimals: 0, range: ranges.massG, value: settings.massG) {
                self.settings?.massG = $0
            }
        } header: {
            Text("Settings to try out")
        }
        Section {
            let adopted = Trial.adopted(settings, in: model.variant, model.result)
            Button("Adopt in the Model") { model.variant = adopted }.disabled(adopted == model.variant)
        } footer: {
            Text("Trying out does not change your model. Only “Adopt in the Model” writes center of gravity, decalage and weight into it. “Undo” takes it back.")
        }
    }
}

private struct TrialSlider: View {
    let term: Term
    let unit: String
    let step: Double
    let decimals: Int
    let range: ClosedRange<Double>
    let value: Double
    let change: (Double) -> Void

    /// The scale must not move under the finger.
    @State private var heldRange: ClosedRange<Double>?

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            HStack {
                TermLabel(term: term)
                Spacer()
                Text(value.text(decimals, unit: unit)).monospacedDigit().foregroundStyle(.tint)
                Stepper(term.name) { move(by: step) } onDecrement: { move(by: -step) }.labelsHidden()
            }
            Slider(value: Binding { value } set: { set($0) }, in: heldRange ?? range) {
                Text(term.name)
            } onEditingChanged: { isHeld in
                heldRange = isHeld ? range : nil
            }
        }
    }

    private func move(by step: Double) {
        set(min(range.upperBound, max(range.lowerBound, value + step)))
    }

    private func set(_ new: Double) {
        let stepped = ((new / step).rounded() * step).rounded(toDecimals: decimals)
        if stepped != value { change(stepped) }
    }
}
