package ch.idev.liftoff

import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.FileException
import ch.idev.liftoff.core.Surface
import ch.idev.liftoff.core.exportedShape
import ch.idev.liftoff.core.withPanelBreak
import kotlinx.coroutines.launch
import java.io.IOException

/** The plan of wing and tail. Fingers drag its points, and the values stand beside it. */
@Composable
fun FormPage(model: ModelEditor) {
    var selection by remember { mutableStateOf(PlanSelection(PlanSurface.WING, 0)) }
    val sections = model.variant.wing.sections
    val focusManager = LocalFocusManager.current
    val index = minOf(selection.index, sections.size - 1)
    DrawingAndValues(
        drawing = { modifier -> PlanDrawing(model, PlanContent.Shape(insertsBreaks = true), modifier, selection) { selection = it } },
        values = { modifier ->
            Cards(modifier) {
                Segments(t("Surface"), selection.surface, listOf(Choice(PlanSurface.WING, t("Wing")), Choice(PlanSurface.TAIL, model.variant.tailName))) {
                    selection = PlanSelection(it, 0)
                }
                if (selection.surface == PlanSurface.WING) {
                    ChoiceBar(sections.indices.map { Choice(it, sectionName(it, sections.size)) }, index, PaddingValues(0.dp)) {
                        selection = PlanSelection(PlanSurface.WING, it)
                    }
                    // A number that the user still types belongs to the section before the change.
                    key(index) { WingSectionCards(model, index) { selection = PlanSelection(PlanSurface.WING, index - 1) } }
                    WideButton(t("Insert Break"), icon = Icons.add) {
                        focusManager.clearFocus()
                        model.variant = withPanelBreak(model.variant)
                    }
                } else {
                    TailCards(model)
                }
                ShapeFiles(model, selection.surface)
            }
        },
    )
}

/** Exchanges the shape of the wing or the tail with the Wing Designer. */
@Composable
private fun ShapeFiles(model: ModelEditor, surface: PlanSurface) {
    val picker = rememberFilePicker()
    val scope = rememberCoroutineScope()
    val share = rememberShare()
    var message by remember { mutableStateOf<String?>(null) }
    val rustSurface = if (surface == PlanSurface.WING) Surface.WING else Surface.HORIZONTAL_TAIL

    suspend fun import() {
        val file = picker.pickFiles().firstOrNull() ?: return
        message = try {
            val shape = model.file.importShape(model.variant, rustSurface, inBackground { file.read() }.direct())
            model.variant = shape.variant
            listOfNotNull(
                if (surface == PlanSurface.TAIL) t("The tail is imported. The file does not have its distance from the wing. Check it here.") else null,
                if (shape.unknownAirfoils.isEmpty()) null
                else t("Liftoff does not know the airfoil in the file: %@. The present airfoil stays.", shape.unknownAirfoils.joinToString()),
            ).joinToString("\n\n").ifEmpty { null }
        } catch (problem: FileException) {
            problem.text
        } catch (problem: IOException) {
            problem.explanation
        }
    }

    CardSection(t("Wing Designer (.s4w)"), below = {
        WideButton(t("Import Shape…"), icon = Icons.import) { scope.launch { import() } }
        WideButton(t("Export Shape…"), icon = Icons.share) {
            // Also a tail that is only suggested.
            val part = if (surface == PlanSurface.WING) t("Wing") else model.variant.tailName
            exportedShape(model.results.complete, rustSurface)?.let { share(it, "${model.inputs.name} $part", "s4w") }
        }
    })
    message?.let { Message(it) { message = null } }
}
