package ch.idev.liftoff

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.CalculationMode
import ch.idev.liftoff.core.Variant

/** The model as a whole: description, calculation mode and variants. */
@Composable
fun ModelDetailsSheet(model: ModelEditor, close: () -> Unit) {
    var editedId by remember { mutableStateOf<String?>(null) }
    val inputs = model.inputs
    fun add(variant: Variant) {
        model.inputs = model.inputs.copy(variants = model.inputs.variants + variant)
        model.variantId = variant.id
    }
    SheetStack(t("Model and Variants"), close) { modifier ->
        Cards(modifier) {
            CardSection(t("Description of the model")) {
                // An empty text leaves no trace in the file.
                row { TextRow(t("Description"), inputs.description.orEmpty(), isLong = true) { model.inputs = model.inputs.copy(description = it.ifEmpty { null }) } }
            }
            CardSection(
                footer = t("Counts for all variants. The menu of the model has the mode of the app. “Classic” calculates like the old Liftoff, including its mistakes. With several panel breaks, the spar can become too weak with it."),
            ) {
                row {
                    val modes = listOf(Choice<CalculationMode?>(null, t("As in the App")), Choice<CalculationMode?>(CalculationMode.MODERN, t("New")), Choice<CalculationMode?>(CalculationMode.CLASSIC, t("Classic")))
                    ChoiceRow(t("Calculation mode"), inputs.calculationMode, modes) { model.inputs = model.inputs.copy(calculationMode = it) }
                }
            }
            CardSection(t("Variants"), below = { WideButton(t("New Variant"), icon = Icons.add) { add(ModelDocument.new().inputs.variants[0].copyNamed(t("New Variant"))) } }) {
                for (variant in inputs.variants) {
                    row {
                        VariantRow(
                            inputs.label(variant),
                            canDelete = inputs.variants.size > 1,
                            edit = { editedId = variant.id },
                            copy = { add(variant.copyNamed(t("%@ Copy", variant.name))) },
                            delete = { model.inputs = model.inputs.copy(variants = model.inputs.variants.filter { it.id != variant.id }) },
                        )
                    }
                }
            }
        }
    }
    inputs.variants.firstOrNull { it.id == editedId }?.let { variant ->
        VariantSheet(inputs.label(variant), variant, { editedId = null }) { changed ->
            model.inputs = model.inputs.copy(variants = model.inputs.variants.map { if (it.id == changed.id) changed else it })
        }
    }
}

@Composable
private fun VariantRow(name: String, canDelete: Boolean, edit: () -> Unit, copy: () -> Unit, delete: () -> Unit) {
    var isOpen by remember { mutableStateOf(false) }
    Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        Row(Modifier.weight(1f).clickable(role = Role.Button, onClick = edit).heightIn(min = 44.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
            Text(name, Modifier.weight(1f))
            Icon(Icons.forward, null, Modifier.size(14.dp), tint = palette.muted)
        }
        Box {
            IconBox(Icons.more, t("More about “%@”", name)) { isOpen = true }
            LiftoffMenu(isOpen, { isOpen = false }) {
                MenuRow(t("Copy"), Icons.copy) {
                    isOpen = false
                    copy()
                }
                if (canDelete) {
                    MenuRow(t("Delete"), Icons.delete, isDestructive = true) {
                        isOpen = false
                        delete()
                    }
                }
            }
        }
    }
}

@Composable
private fun VariantSheet(title: String, variant: Variant, close: () -> Unit, change: (Variant) -> Unit) {
    SheetStack(title, close) { modifier ->
        Cards(modifier) {
            CardSection(t("Name")) { row { TextRow(t("Name"), variant.name) { change(variant.copy(name = it)) } } }
            CardSection(t("Description")) {
                row { TextRow(t("Description"), variant.description.orEmpty(), isLong = true) { change(variant.copy(description = it.ifEmpty { null })) } }
            }
        }
    }
}
