package ch.idev.liftoff

import ch.idev.liftoff.core.CalculationMode
import ch.idev.liftoff.core.PlanException
import ch.idev.liftoff.core.PlanFormat
import ch.idev.liftoff.core.PlanLanguage
import ch.idev.liftoff.core.StartMode
import ch.idev.liftoff.core.Variant
import ch.idev.liftoff.core.Verdict
import ch.idev.liftoff.core.WingSparCap
import ch.idev.liftoff.core.withPanelBreak
import ch.idev.liftoff.core.withWingspan
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class VariantTest {
    init {
        Core
    }

    private val model = Core.sample
    private val sample = model.inputs.variants[0]

    private fun result(variant: Variant) = model.file.calculate(variant, CalculationMode.MODERN).result
    private fun build(variant: Variant) = result(variant).spar!!.rovingBuild!!
    private fun ModelDocument.with(variant: Variant) = copy(inputs = inputs.copy(variants = listOf(variant) + inputs.variants.drop(1)))

    @Test
    fun aModelSurvivesSaving() {
        val document = model.with(sample.copy(design = sample.design.copy(liftCoefficient = 0.7)))
        assertEquals(document.inputs, ModelDocument.read(document.content("${document.inputs.name}.liftoff")).inputs)
    }

    @Test
    fun theModelIsNamedAfterItsFile() =
        assertEquals("Amsel 2.5", ModelDocument.read(ModelDocument.new().content("Amsel 2.5.liftoff")).inputs.name)

    @Test
    fun onlyAnUntouchedModelOffersAnotherStart() {
        val document = ModelDocument.read(ModelDocument.new().content("Untitled"))
        assertTrue(document.isUntouched)
        assertFalse(document.with(withWingspan(document.inputs.variants[0], 3000.0)).isUntouched)
        assertTrue(ModelDocument.samples.none { it.isUntouched })
    }

    @Test
    fun somethingElseIsNoModel() {
        assertThrows(UserProblem::class.java) { ModelDocument.read("Hello".toByteArray()) }
    }

    @Test
    fun massAndWingLoadingReplaceEachOther() {
        val light = sample.withMassWithoutWing(900.0)
        assertNull(light.design.wingLoadingGPerDm2)
        assertNull(light.withWingLoading(40.0).design.massWithoutWingG)
    }

    @Test
    fun oneAirfoilForTheWholeWing() {
        val variant = withPanelBreak(sample).withAirfoil("AG 35", 8.7)
        assertEquals(listOf("AG 35"), variant.airfoilNames)
        assertNull(variant.wing.sections[1].airfoil)
        assertEquals(8.7, variant.wing.sections.last().thicknessPercent)
    }

    @Test
    fun theAirfoilOfOneSectionBringsItsThickness() {
        val before = withPanelBreak(sample)
        val variant = before.withSectionAirfoil(1, "AG 24", 8.4)
        assertEquals("AG 24", variant.wing.sections[1].airfoil)
        assertEquals(8.4, variant.wing.sections[1].thicknessPercent)
        assertEquals(before.wing.sections[0], variant.wing.sections[0])
        assertNull(variant.withSectionAirfoil(1, null, null).wing.sections[1].thicknessPercent)
    }

    @Test
    fun aMissingAirfoilIsReplacedEverywhere() {
        val variant = sample.withSection(0) { copy(airfoil = "Missing") }
        val place = AirfoilPlace.missing("Missing", variant)
        assertEquals(0, place.index)
        assertFalse(JSONObject(place.json).has("current"))
        assertEquals("MH 32", variant.withReplacedAirfoil("Missing", "MH 32").wing.sections[0].airfoil)
    }

    @Test
    fun aVTailKeepsTheSizeOfTheTail() {
        val tail = sample.withTailKind(TailKind.V)
        assertEquals(105.0, tail.vTailOpeningAngleDegrees)
        assertEquals(sample.horizontalTail, tail.horizontalTail)
        val changed = tail.copy(vTailOpeningAngleDegrees = 100.0)
        assertEquals(changed, changed.withTailKind(TailKind.V))
        assertEquals(sample, changed.withTailKind(TailKind.HORIZONTAL))
    }

    @Test
    fun aCopyIsAVariantOfItsOwn() {
        val copy = sample.withRoving(100.0, WingSparCap.LEFT_UPPER, build(sample).cuts).copyNamed("Copy")
        assertNotEquals(sample.id, copy.id)
        assertEquals(sample.wing, copy.wing)
        assertNull(copy.sparBuild)
    }

    @Test
    fun numbersAreReadAsTyped() {
        assertEquals(0.0.text(1), (-0.04).text(1))
        for ((text, value) in listOf("12,5" to 12.5, "12.5" to 12.5, "−3" to -3.0, "2’500" to 2500.0, ".5" to 0.5)) assertEquals(text, value, numberFrom(text))
        for (text in listOf("", "abc", "1.2.3", "1e5", "nan")) assertNull(text, numberFrom(text))
        // A field must read its own text.
        for (value in listOf(2500.0, 0.55, -12.5)) assertEquals(value, numberFrom(value.inputText(2)))
    }

    @Test
    fun aTrialWithoutChangesLeavesTheModel() {
        val result = result(sample)
        val settings = Trial.first(sample, result, StabilityLevel.SAFE, StartMode.GLIDE)!!
        assertEquals(sample, Trial.adopted(settings, sample, result))
        val changed = settings.copy(decalageDegrees = 2.0, massG = settings.massG + 100)
        val adopted = Trial.adopted(changed, sample, result)
        assertEquals(2.0, adopted.design.decalageDegrees)
        assertEquals(changed.massG, result(adopted).overview!!.massG!!, 0.5)
        assertEquals(changed.centerOfGravityMm, Trial.first(adopted, result, StabilityLevel.SPEED, StartMode.GLIDE)!!.centerOfGravityMm, 0.0)
    }

    @Test
    fun theFittingDecalageGivesACalmFlight() {
        val settings = Trial.first(sample, result(sample), StabilityLevel.SAFE, StartMode.GLIDE)!!
        val flown = model.file.fly(sample, CalculationMode.MODERN, settings)
        assertEquals(Verdict.CALM, flown.flight!!.verdict)
        assertEquals(Trial.Advice.OfVerdict(Verdict.CALM), Trial.advice(flown.flight!!, flown.fitting).first())
    }

    @Test
    fun anUnstableModelNeedsItsCenterOfGravityFurtherForward() {
        val result = result(sample)
        val settings = Trial.first(sample, result, StabilityLevel.SAFE, StartMode.GLIDE)!!.copy(centerOfGravityMm = result.stability!!.neutralPointMm + 20)
        val flight = model.file.fly(sample, CalculationMode.MODERN, settings).flight!!
        assertTrue(Trial.Advice.MoveForward in Trial.advice(flight, null))
    }

    @Test
    fun laidRovingsAreCountedAndSaved() {
        val cuts = build(sample).cuts
        val document = model.with(sample.withRoving(cuts[0].lengthMm, WingSparCap.RIGHT_LOWER, cuts))
        val after = build(ModelDocument.read(document.content("Test.liftoff")).inputs.variants[0])
        assertEquals(1, after.laidInAllCaps.toInt())
        assertEquals(listOf(cuts[0].lengthMm), after.caps.first { it.cap == WingSparCap.RIGHT_LOWER }.laidMm[0])
        assertFalse(after.isChanged)
    }

    @Test
    fun aWrongTapCanBeTakenBack() {
        val cuts = build(sample).cuts
        val laid = sample.withRoving(cuts[0].lengthMm, WingSparCap.LEFT_UPPER, cuts).withRoving(cuts[1].lengthMm, WingSparCap.LEFT_UPPER, cuts)
        val back = laid.withoutLastRoving(WingSparCap.LEFT_UPPER)
        assertEquals(listOf(cuts[0].lengthMm), back.laidMm(WingSparCap.LEFT_UPPER))
        assertEquals(back, back.withoutLastRoving(WingSparCap.LEFT_LOWER))
    }

    @Test
    fun otherRovingsAreAWarning() {
        val cuts = build(sample).cuts
        val faster = sample.withRoving(cuts[0].lengthMm, WingSparCap.LEFT_UPPER, cuts).withSpar { copy(maxSpeedMPerS = 60.0) }
        assertTrue(build(faster).isChanged)
        assertFalse(build(faster.withConfirmedCuts(build(faster).cuts)).isChanged)
    }

    @Test
    fun fullSizePlanIsAFile() {
        for (format in PlanFormat.entries) {
            val content = model.file.fullSizePlan(sample, format, 1.5, PlanLanguage.GERMAN, "Test")
            assertTrue("$format", content.size > 1000)
            assertEquals("$format", format != PlanFormat.DXF, content.decodeToString(0, 4) == "%PDF")
        }
        assertThrows(PlanException.SheetingTooThick::class.java) { model.file.fullSizePlan(sample, PlanFormat.DXF, 20.0, PlanLanguage.ENGLISH, "Test") }
    }
}
