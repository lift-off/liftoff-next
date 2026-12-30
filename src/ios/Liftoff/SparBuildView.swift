import SwiftUI

/// To check off the rovings while the user lays them.
struct SparBuildView: View {
    let model: ModelContext
    let stations: [SparStation]
    let build: RovingBuild

    @State private var shownCap: Int
    /// Chosen by the user. Otherwise it is the longest one that is missing.
    @State private var chosenCut: Int?
    @State private var isWide = false

    init(model: ModelContext, stations: [SparStation], build: RovingBuild) {
        self.model = model
        self.stations = stations
        self.build = build
        _shownCap = State(initialValue: build.caps.firstIndex { $0.laidCount < build.countPerCap } ?? 0)
    }

    private var cap: CapBuild { build.caps[shownCap] }

    /// `nil` if the cap is complete.
    private var shownCut: Int? {
        if let chosenCut, missing(chosenCut) > 0 { return chosenCut }
        return build.cuts.indices.first { missing($0) > 0 }
    }

    private func missing(_ cut: Int) -> Int {
        guard build.cuts.indices.contains(cut) else { return 0 }
        return build.missingRovings(of: cut, in: cap, laid: model.variant)
    }

    var body: some View {
        SheetStack(Text("Build the spar")) {
            Group {
                if isWide {
                    HStack(spacing: 0) {
                        Cards {
                            warning
                            caps
                            next
                            chart
                        }
                        Cards { cuts }
                    }
                } else {
                    Cards {
                        warning
                        caps
                        chart
                        cuts
                    }
                    .safeAreaInset(edge: .bottom, spacing: 0) {
                        VStack(spacing: 8) { next }
                            .padding(.horizontal, 14)
                            .padding(.vertical, 10)
                            .background(Color(.row))
                            .overlay(alignment: .top) { Separator() }
                    }
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .onGeometryChange(for: Bool.self) { $0.size.width >= 640 } action: { isWide = $0 }
        }
        .sensoryFeedback(.impact, trigger: cap.laidCount)
        .onAppear { UIApplication.shared.isIdleTimerDisabled = true }
        .onDisappear { UIApplication.shared.isIdleTimerDisabled = false }
    }

    private func lay(_ cut: Int) {
        guard missing(cut) > 0 else { return }
        chosenCut = cut
        model.variant.layRoving(build.cuts[cut].lengthMm, in: cap.cap, of: build.cuts)
    }

    @ViewBuilder private var warning: some View {
        if build.isChanged {
            Section {
                VStack(alignment: .leading, spacing: 10) {
                    Text("The model has changed since you started. The spar now needs other rovings, and the list is already new.")
                    let unused = build.caps.reduce(0) { $0 + $1.unusedMm.count }
                    if unused == 1 {
                        Text("1 laid roving no longer counts: it is too short or one too many.")
                    } else if unused > 1 {
                        Text("\(unused) laid rovings no longer count: they are too short or too many.")
                    }
                    Button("Got it") { model.variant.confirmCuts(build.cuts) }.buttonStyle(WideButtonStyle())
                }
                .padding(12)
                .overlay { RoundedRectangle(cornerRadius: 10).strokeBorder(Color(.problem)) }
                .outsideCard()
            }
        }
    }

    private var caps: some View {
        Section {
            LazyVGrid(columns: [GridItem(.flexible(), spacing: 10), GridItem(.flexible())], spacing: 10) {
                ForEach(build.caps.indices, id: \.self) { capButton($0) }
            }
            .outsideCard()
        }
    }

    private func capButton(_ index: Int) -> some View {
        let (cap, isShown) = (build.caps[index], index == shownCap)
        let isComplete = cap.laidCount >= build.countPerCap
        return Button {
            shownCap = index
            chosenCut = nil
        } label: {
            VStack(alignment: .leading, spacing: 8) {
                HStack {
                    Text(cap.cap.name)
                    Spacer(minLength: 4)
                    Text(isComplete ? String(localized: "Done") : progress(cap.laidCount, build.countPerCap))
                        .fontWeight(.semibold).monospacedDigit()
                        .foregroundStyle(isComplete ? Color.accentColor : Color(.text))
                }
                .lineLimit(1).minimumScaleFactor(0.7)
                ProgressView(value: Double(cap.laidCount), total: Double(max(build.countPerCap, 1)))
            }
            .padding(12)
            .background(Color(.row), in: .rect(cornerRadius: 10))
            .overlay { RoundedRectangle(cornerRadius: 10).strokeBorder(isShown ? Color.accentColor : Color(.border), lineWidth: isShown ? 2 : 1) }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(isShown ? [.isButton, .isSelected] : .isButton)
    }

    /// The large button, to hit with sticky fingers.
    @ViewBuilder private var next: some View {
        let cut = shownCut
        Button {
            if let cut { lay(cut) }
        } label: {
            VStack(spacing: 0) {
                if let cut {
                    Text("Next, from the center").font(.footnote)
                    Text("\(build.cuts[cut].lengthMm.text()) mm").font(.largeTitle.bold()).monospacedDigit()
                    Text("Laid").font(.headline)
                } else {
                    Text("This cap is done").font(.title2.bold())
                }
            }
            .frame(minHeight: 108)
        }
        .buttonStyle(WideButtonStyle(isPrimary: true))
        .clipShape(.rect(cornerRadius: 14))
        .disabled(cut == nil)
        .outsideCard()
        HStack {
            let count = Int(build.countPerCap) - Int(cap.laidCount)
            if count == 1 { Text("1 roving is missing") } else if count > 1 { Text("\(count) rovings are missing") }
            Spacer()
            Button("Take back the last one") {
                chosenCut = nil
                model.variant.takeBackLastRoving(in: cap.cap)
            }
            .buttonStyle(TakeBackStyle())
            .disabled(model.variant.laidMm(in: cap.cap).isEmpty)
        }
        .outsideCard()
    }

    /// What each station needs, filled as far as it is laid.
    private var chart: some View {
        Section("Rovings per cap, every 100 mm from the center") {
            let highest = Double(max(stations.map(\.rovingCount).max() ?? 1, 1))
            VStack(spacing: 4) {
                HStack(alignment: .bottom, spacing: 2) {
                    ForEach(stations.indices, id: \.self) { index in
                        let (needed, laid) = (stations[index].rovingCount, cap.laidAtStations[index])
                        ZStack(alignment: .bottom) {
                            bar(needed, of: highest).fill(Color(.control))
                            bar(laid, of: highest).fill(Color.accentColor)
                        }
                        .accessibilityElement()
                        .accessibilityLabel("\(stations[index].positionMm.text()) mm")
                        .accessibilityValue(progress(laid, needed))
                    }
                }
                .frame(height: 110)
                .animation(.easeOut(duration: 0.25), value: cap.laidAtStations)
                HStack {
                    Text("0")
                    Spacer()
                    Text("\((stations.last?.positionMm ?? 0).text()) mm")
                }
                .font(.caption).foregroundStyle(Color(.muted)).accessibilityHidden(true)
            }
            .padding(.vertical, 6)
        }
    }

    private func bar(_ count: UInt32, of highest: Double) -> some Shape {
        Rectangle().scale(x: 1, y: Double(count) / highest, anchor: .bottom)
    }

    private var cuts: some View {
        Section {
            ForEach(build.cuts.indices, id: \.self) { cutRow($0) }
        } header: {
            Text("Rovings to cut per cap")
        } footer: {
            VStack(alignment: .leading, spacing: 6) {
                let meters = Double(build.caps.count) * build.cuts.reduce(0) { $0 + $1.lengthMm * Double($1.count) } / 1000
                Text("For all four caps together: \(build.caps.count * Int(build.countPerCap)) rovings, \(meters.text(1)) m")
                Text("Length from the center for one wing half, without extra. If the spar runs through the center, cut the rovings twice as long. Calculated with 24,000 filaments. With 12,000 you need twice as many.")
            }
        }
    }

    private func cutRow(_ index: Int) -> some View {
        let (cut, laid) = (build.cuts[index], cap.laidMm[index])
        let isComplete = laid.count >= Int(cut.count)
        let length = "\(cut.lengthMm.text()) mm"
        return HStack(spacing: 10) {
            Button { lay(index) } label: {
                HStack(spacing: 10) {
                    Image(systemName: isComplete ? "checkmark.circle.fill" : "circle")
                        .font(.title3)
                        .foregroundStyle(isComplete || index == shownCut ? Color.accentColor : Color(.muted))
                    Text(length).fontWeight(index == shownCut ? .bold : .regular)
                    Spacer()
                    Text(progress(UInt32(laid.count), cut.count)).foregroundStyle(Color(.muted))
                }
                .monospacedDigit()
                .frame(minHeight: 44)
                .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityElement(children: .ignore)
            .accessibilityAddTraits(.isButton)
            .accessibilityLabel(length)
            .accessibilityValue(progress(UInt32(laid.count), cut.count))
            Button {
                chosenCut = index
                if let last = laid.last { model.variant.takeBackRoving(last, in: cap.cap) }
            } label: {
                Image(systemName: "minus").frame(width: 24, height: 24)
            }
            .buttonStyle(TakeBackStyle())
            .disabled(laid.isEmpty)
            .accessibilityLabel("Take back one with \(length)")
        }
    }

    private func progress(_ laid: UInt32, _ count: UInt32) -> String {
        String(localized: "\(Int(laid)) of \(Int(count))")
    }
}

private struct TakeBackStyle: ButtonStyle {
    @Environment(\.isEnabled) private var isEnabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .frame(minHeight: 40)
            .controlBox()
            .opacity(!isEnabled ? 0.45 : configuration.isPressed ? 0.7 : 1)
            .contentShape(.rect)
    }
}

extension WingSparCap {
    var name: String {
        switch self {
        case .leftUpper: String(localized: "Left upper")
        case .leftLower: String(localized: "Left lower")
        case .rightUpper: String(localized: "Right upper")
        case .rightLower: String(localized: "Right lower")
        }
    }
}

extension RovingBuild {
    var laidInAllCaps: Int { caps.reduce(0) { $0 + Int($1.laidCount) } }

    /// How many rovings of this cut may still be laid. Results can be one step behind quick taps.
    func missingRovings(of cut: Int, in cap: CapBuild, laid variant: Variant) -> Int {
        let known = cap.laidMm.reduce(0) { $0 + $1.count } + cap.unusedMm.count
        let pending = variant.laidMm(in: cap.cap).dropFirst(known).filter { $0 == cuts[cut].lengthMm }
        return Int(cuts[cut].count) - cap.laidMm[cut].count - pending.count
    }
}
