package ch.idev.liftoff

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import ch.idev.liftoff.core.Calculation
import ch.idev.liftoff.core.CalculationMode
import ch.idev.liftoff.core.DesignInputs
import ch.idev.liftoff.core.DesignResult
import ch.idev.liftoff.core.ModelInputs
import ch.idev.liftoff.core.OpenModel
import ch.idev.liftoff.core.Solid
import ch.idev.liftoff.core.Variant
import ch.idev.liftoff.core.solidOf
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.conflate
import kotlinx.coroutines.withContext

/** What Liftoff calculates for the shown variant. */
class Results(private val calculation: Calculation, val solid: Solid, val missingAirfoils: List<String>) {
    val result: DesignResult get() = calculation.result
    /** With all suggestions filled in. */
    val complete: Variant get() = calculation.complete
}

/** What the pages of a model share. */
@Stable
class ModelEditor(val open: OpenFile, val settings: Settings) {
    enum class Sheet { DETAILS, ABOUT, START, FEEDBACK, HELP }

    private data class Question(val file: OpenModel, val variant: Variant, val mode: CalculationMode)

    var sheet by mutableStateOf<Sheet?>(null)
    var level by mutableStateOf(StabilityLevel.SAFE)
    /** Shown while a finger still drags. It becomes the variant at the end, as one step to undo. */
    var draft by mutableStateOf<Variant?>(null)
    var variantId by mutableStateOf<String?>(null)

    /** `null` for a moment after opening. */
    var firstResults by mutableStateOf<Results?>(null)
        private set
    val results: Results get() = firstResults!!
    val result: DesignResult get() = results.result

    var file: OpenModel
        get() = open.model.file
        set(value) = open.change(open.model.copy(file = value))

    /** With all variants, as they are in the document. */
    var inputs: ModelInputs
        get() = open.model.inputs
        set(value) = open.change(open.model.copy(inputs = value))

    private val variantIndex: Int get() = inputs.variants.indexOfFirst { it.id == variantId }.coerceAtLeast(0)

    /** As it is in the document. */
    val savedVariant: Variant get() = inputs.variants[variantIndex]

    var variant: Variant
        get() = draft ?: savedVariant
        set(value) {
            draft = null
            val index = variantIndex
            inputs = inputs.copy(variants = inputs.variants.mapIndexed { position, variant -> if (position == index) value else variant })
        }

    val mode: CalculationMode get() = inputs.calculationMode ?: settings.calculationMode

    /** Runs as long as the model is open. While one calculation runs, only the newest question waits. */
    suspend fun calculate() {
        snapshotFlow { Question(file, variant, mode) }.conflate().collect { (file, variant, mode) ->
            firstResults = withContext(Dispatchers.Default) {
                val calculation = file.calculate(variant, mode)
                Results(calculation, solidOf(calculation.complete), file.missingAirfoils(listOf(variant)))
            }
        }
    }

    data class PageQuestion(val file: OpenModel, val variants: List<Variant>, val shown: String, val mode: CalculationMode)

    /** The results for the pages depend on this. */
    val pageQuestion: PageQuestion get() = PageQuestion(file, inputs.variants, variant.id, mode)
}

suspend fun resultsForPages(question: ModelEditor.PageQuestion): String = withContext(Dispatchers.Default) {
    val shown = question.variants.indexOfFirst { it.id == question.shown }.coerceAtLeast(0)
    question.file.resultsForPages(question.variants, shown.toUInt(), question.mode)
}

/** A new model has a variant without a name. */
fun ModelInputs.label(variant: Variant): String {
    val number = variants.indexOfFirst { it.id == variant.id }.coerceAtLeast(0) + 1
    return variant.name.ifEmpty { t("Variant %lld", number) }
}

fun ModelEditor.changeDesign(change: DesignInputs.() -> DesignInputs) {
    variant = variant.copy(design = variant.design.change())
}
