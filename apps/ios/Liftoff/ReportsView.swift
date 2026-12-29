import SwiftUI

enum Report: String, CaseIterable {
    case design, polars, neutralPoint, spar, wingJoiner, comparison, plan, all

    var name: LocalizedStringKey {
        switch self {
        case .design: "Design data"
        case .polars: "Performance"
        case .neutralPoint: "Neutral point"
        case .spar: "Spar"
        case .wingJoiner: "Joiner"
        case .comparison: "Compare"
        case .plan: "Plan"
        case .all: "All"
        }
    }
}

/// The reports as they look on paper.
struct ReportsView: View {
    let model: ModelContext

    @State private var page = WebPage(.reports)
    @State private var report = Report.design
    @State private var isIn3D = false
    @State private var results: String?
    @State private var file: SharedFile?
    @State private var isPlanShown = false

    private var showsModel: Bool { report == .design || report == .all }

    var body: some View {
        VStack(spacing: 0) {
            ChoiceBar(options: Report.allCases, selection: $report, name: \.name)
            Separator()
            if showsModel {
                HStack {
                    Text("Display")
                    Spacer()
                    Segments(name: "Display", selection: $isIn3D, options: [(false, "Plan"), (true, "3D")]).frame(width: 150)
                }
                .padding(.horizontal, 14)
                .padding(.vertical, 6)
                Separator()
            }
            ZStack {
                Color(.page)
                if let results {
                    WebPageView(page: page, content: .init(modelName: model.inputs.name, calculationMode: model.mode, subject: report.rawValue, isIn3D: isIn3D, results: results))
                } else {
                    ProgressView()
                }
            }
            Separator()
            actions
        }
        .liftoffText()
        .background(Color(.row))
        .task(id: model.pageQuestion) { results = await model.resultsForPages() }
        .sheet(item: $file) { ShareSheet(file: $0) }
        .sheet(isPresented: $isPlanShown) { FullSizePlanView(model: model) }
    }

    private var actions: some View {
        ViewThatFits(in: .horizontal) {
            HStack(spacing: 8) { buttons }.labelStyle(.titleAndIcon)
            HStack(spacing: 8) { buttons }.labelStyle(.titleOnly)
        }
        .lineLimit(1)
        .buttonStyle(WideButtonStyle())
        .padding(.horizontal, 14)
        .padding(.vertical, 10)
    }

    @ViewBuilder private var buttons: some View {
        Group {
            Button("Share PDF", systemImage: "square.and.arrow.up") {
                file = SharedFile(content: page.pdf(), name: "\(model.inputs.name) \(String(localized: "Report"))", type: "pdf")
            }
            Button("Print", systemImage: "printer") { printReport() }
        }
        .disabled(results == nil)
        Button("Full Size…", systemImage: "ruler") { isPlanShown = true }
    }

    private func printReport() {
        let printer = UIPrintInteractionController.shared
        let info = UIPrintInfo.printInfo()
        info.jobName = model.inputs.name
        printer.printInfo = info
        printer.printingItem = page.pdf()
        printer.present(animated: true)
    }
}

/// The files to build from.
private struct FullSizePlanView: View {
    let model: ModelContext

    @State private var sheetingMm = 0.0
    @State private var file: SharedFile?
    @State private var problem: String?

    private static let formats: [(PlanFormat, LocalizedStringKey, String.LocalizationValue)] = [
        (.page, "PDF for a Plotter or Copy Shop", "Plan full size"),
        (.sheets, "PDF on A4 Sheets", "Plan full size A4"),
        (.airfoilTemplates, "Airfoil Templates as PDF", "Airfoil templates"),
        (.dxf, "DXF for CAD, Laser and Mill", "Plan"),
    ]

    var body: some View {
        SheetStack(Text("Plan in full size")) {
            Cards {
                Section {
                    NumberRow(term: .sheeting, unit: "mm", step: 0.5, decimals: 1, range: 0...20, value: sheetingMm) { sheetingMm = $0 }
                }
                Section {
                    ForEach(Self.formats, id: \.0) { format, name, fileName in
                        Button(name) { share(format, String(localized: fileName)) }.wideButton()
                    }
                    if let problem { ProblemRow(text: problem) }
                } footer: {
                    Text("The right half in its real size, to build from.")
                }
            }
        }
        .presentationDetents([.medium, .large])
        .sheet(item: $file) { ShareSheet(file: $0) }
    }

    private func share(_ format: PlanFormat, _ name: String) {
        problem = nil
        do {
            let content = try model.file.fullSizePlan(
                variant: model.variant, format: format, sheetingMm: sheetingMm,
                language: WebPage.language == "de" ? .german : .english, modelName: model.inputs.name
            )
            file = SharedFile(content: content, name: "\(model.inputs.name) \(name)", type: format == .dxf ? "dxf" : "pdf")
        } catch let error as PlanError {
            problem = error.text
        } catch {
            problem = error.localizedDescription
        }
    }
}

private extension PlanError {
    var text: String {
        switch self {
        case .MissingAirfoil: String(localized: "An airfoil of the wing is missing. Check the root, the breaks and the tip: Liftoff needs at least one airfoil and must know each one you chose.")
        case .SheetingTooThick: String(localized: "The sheeting is too thick. Nothing is left of the thinnest rib.")
        case .TooLarge: String(localized: "The wing is too long for a single PDF page. Use the A4 sheets or DXF.")
        }
    }
}
