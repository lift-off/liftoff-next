import Foundation
import Testing
@testable import Liftoff

private let model = ModelDocument.samples[0]
private let sample = model.inputs.variants[0]

struct DocumentTests {
    @Test func aModelSurvivesSaving() throws {
        var document = model
        document.inputs.variants[0].design.liftCoefficient = 0.7
        let again = try ModelDocument(content: document.content(fileName: nil))
        #expect(again.inputs == document.inputs)
    }

    @Test func theModelIsNamedAfterItsFile() throws {
        let content = try ModelDocument.new().content(fileName: "Amsel 2.5.liftoff")
        #expect(try ModelDocument(content: content).inputs.name == "Amsel 2.5")
    }

    @Test func onlyAnUntouchedModelOffersAnotherStart() throws {
        var document = try ModelDocument(content: ModelDocument.new().content(fileName: "Untitled"))
        #expect(document.isUntouched)
        document.inputs.variants[0] = withWingspan(variant: document.inputs.variants[0], wingspanMm: 3000)
        #expect(!document.isUntouched)
        #expect(ModelDocument.samples.allSatisfy { !$0.isUntouched })
    }

    @Test func somethingElseIsNoModel() {
        #expect(throws: ReadProblem.self) { try ModelDocument(content: Data("Hello".utf8)) }
    }

    @Test func theAppShipsAirfoils() {
        #expect(Airfoils.shipped.search(text: "", maxHits: 1).total > 2000)
    }
}

struct VariantTests {
    @Test func massAndWingLoadingReplaceEachOther() {
        var variant = sample
        variant.enterMassWithoutWing(900)
        #expect(variant.design.wingLoadingGPerDm2 == nil)
        variant.enterWingLoading(40)
        #expect(variant.design.massWithoutWingG == nil)
    }

    @Test func oneAirfoilForTheWholeWing() {
        var variant = withPanelBreak(variant: sample)
        variant.useAirfoil("AG 35", thicknessPercent: 8.7)
        #expect(variant.airfoilNames == ["AG 35"])
        #expect(variant.wing.sections[1].airfoil == nil)
        #expect(variant.wing.sections.last?.thicknessPercent == 8.7)
    }

    @Test func aCopyIsAVariantOfItsOwn() {
        let copy = sample.copy(named: "Copy")
        #expect(copy.id != sample.id)
        #expect(copy.wing == sample.wing)
    }

    @Test func zeroHasNoSign() {
        #expect((-0.04).text(1) == 0.0.text(1))
    }

    @Test(arguments: [("12,5", 12.5), ("12.5", 12.5), ("−3", -3), ("2’500", 2500), (".5", 0.5)])
    func readsTypedNumbers(text: String, value: Double) {
        #expect(Double(typed: text) == value)
    }

    @Test(arguments: ["", "abc", "1.2.3", "1e5", "nan"])
    func refusesOtherText(text: String) {
        #expect(Double(typed: text) == nil)
    }

    /// The field would read its own text wrongly otherwise.
    @Test(arguments: [2500.0, 0.55, -12.5])
    func aFieldReadsItsOwnText(value: Double) {
        #expect(Double(typed: value.inputText(2)) == value)
    }
}

struct TrialTests {
    private let result = model.file.calculate(variant: sample, mode: .modern).result

    @Test func aTrialWithoutChangesLeavesTheModel() throws {
        var settings = try #require(Trial.first(for: sample, result, level: .safe, start: .glide))
        #expect(Trial.adopted(settings, in: sample, result) == sample)
        settings.decalageDegrees = 2
        settings.massG += 100
        let adopted = Trial.adopted(settings, in: sample, result)
        #expect(adopted.design.decalageDegrees == 2)
        let massG = model.file.calculate(variant: adopted, mode: .modern).result.overview?.massG
        #expect(abs((massG ?? 0) - settings.massG) < 0.5)
        #expect(Trial.first(for: adopted, result, level: .speed, start: .glide)?.centerOfGravityMm == settings.centerOfGravityMm)
    }

    @Test func theFittingDecalageGivesACalmFlight() throws {
        let settings = try #require(Trial.first(for: sample, result, level: .safe, start: .glide))
        let flown = model.file.fly(variant: sample, mode: .modern, settings: settings)
        let flight = try #require(flown.flight)
        #expect(flight.verdict == .calm)
        #expect(Trial.advice(for: flight, fitting: flown.fitting).first == .verdict(.calm))
        let middle = flight.points[1]
        #expect(flight.points.position(atS: middle.timeS).distanceM == middle.distanceM)
        #expect(flight.points.position(atS: 1e6) == flight.points.last)
    }

    @Test func anUnstableModelNeedsItsCenterOfGravityFurtherForward() throws {
        var settings = try #require(Trial.first(for: sample, result, level: .safe, start: .glide))
        settings.centerOfGravityMm = try #require(result.stability).neutralPointMm + 20
        let flight = try #require(model.file.fly(variant: sample, mode: .modern, settings: settings).flight)
        #expect(Trial.advice(for: flight, fitting: nil).contains(.moveForward))
    }
}

struct TextTests {
    @Test(arguments: ["en", "de"])
    func everyTermIsExplained(language: String) throws {
        let path = try #require(Bundle.main.path(forResource: language, ofType: "lproj"))
        let bundle = try #require(Bundle(path: path))
        for term in Term.allCases {
            for key in ["term.\(term.rawValue)", "term.\(term.rawValue).explanation"] {
                #expect(bundle.localizedString(forKey: key, value: "missing", table: nil) != "missing", "\(key)")
            }
        }
    }
}
