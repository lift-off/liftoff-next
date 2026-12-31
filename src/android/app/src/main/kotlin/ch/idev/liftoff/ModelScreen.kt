package ch.idev.liftoff

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.CalculationMode
import ch.idev.liftoff.core.ImportNote

@Composable
fun ModelScreen(session: Session, open: OpenFile) {
    val model = remember(open) { ModelEditor(open, session.settings) }
    val tour = remember(open) { Tour().apply { if (session.takeTourRequest()) start() } }
    var notes by remember(open) { mutableStateOf(open.notes) }
    /** They wait here until the sheet is gone. */
    var waitingNotes by remember(open) { mutableStateOf(emptyList<ImportNote>()) }

    LaunchedEffect(model) { model.calculate() }
    LaunchedEffect(open.isGone) { if (open.isGone) session.close() }
    val focusManager = LocalFocusManager.current
    val leave = {
        // A number counts when its field loses the focus.
        focusManager.clearFocus()
        session.close()
    }
    BackHandler(onBack = leave)

    if (model.firstResults == null) {
        Box(Modifier.fillMaxSize().background(palette.page), Alignment.Center) { CircularProgressIndicator() }
    } else {
        ModelPages(model, tour, leave, session::rename)
    }
    val close = {
        model.sheet = null
        if (waitingNotes.isNotEmpty()) notes = waitingNotes
        waitingNotes = emptyList()
    }
    when (model.sheet) {
        ModelEditor.Sheet.DETAILS -> ModelDetailsSheet(model, close)
        ModelEditor.Sheet.ABOUT -> AboutSheet(close)
        ModelEditor.Sheet.FEEDBACK -> FeedbackSheet(close)
        ModelEditor.Sheet.START -> StartPicker(close) { start ->
            open.change(start)
            waitingNotes = start.file.notes()
        }
        // The page knows its subject.
        ModelEditor.Sheet.HELP, null -> {}
    }
    if (notes.isNotEmpty()) Message(notes.joinToString("\n\n") { it.text }, t("Please check the imported model")) { notes = emptyList() }
    if (session.isCloseBlocked) {
        Message(
            open.problem.orEmpty(),
            t("The last changes are not saved"),
            Answer(t("Close Without Saving"), isDestructive = true, action = session::closeWithoutSaving),
            refusal = t("Cancel"),
        ) {
            session.isCloseBlocked = false
            open.problem = null
        }
    } else {
        open.problem?.let { Message(it) { open.problem = null } }
    }
    open.otherVersion?.let { OtherVersionMessage(it) { open.otherVersion = null } }
}

@Composable
fun OtherVersionMessage(name: String, close: () -> Unit) = Message(
    t("Two devices changed the same model: %@. Both versions are in the list. The name of the second one also has the name of the device.", name),
    t("Changed on two devices"),
    close = close,
)

@Composable
fun ModelMenu(model: ModelEditor, hasSidebar: Boolean, startTour: () -> Unit) {
    var isOpen by remember { mutableStateOf(false) }
    var isChoosingVariant by remember { mutableStateOf(false) }
    var isChoosingAppearance by remember { mutableStateOf(false) }
    var isChoosingMode by remember { mutableStateOf(false) }
    val settings = model.settings
    fun run(action: () -> Unit) {
        isOpen = false
        action()
    }
    Box {
        BarButton(Icons.more, t("Model")) { isOpen = true }
        LiftoffMenu(isOpen, { isOpen = false }) {
            if (!hasSidebar) {
                MenuRow("${t("Variant")}: ${model.inputs.label(model.savedVariant)}", Icons.unfold) { run { isChoosingVariant = true } }
                MenuRow(t("Model and Variants…"), Icons.variants) { run { model.sheet = ModelEditor.Sheet.DETAILS } }
                Separator()
                // The menu stays open, because one step is often not enough.
                MenuRow(t("Undo"), Icons.undo, isEnabled = model.open.canUndo) { model.open.undo() }
                MenuRow(t("Redo"), Icons.redo, isEnabled = model.open.canRedo) { model.open.redo() }
                Separator()
            }
            MenuRow("${t("Appearance")}: ${settings.appearance.label}", Icons.appearance) { run { isChoosingAppearance = true } }
            ModeRow(settings) { run { isChoosingMode = true } }
            Separator()
            MenuRow(t("Tour"), Icons.tour) { run(startTour) }
            MenuRow(t("Give Feedback…"), Icons.feedback) { run { model.sheet = ModelEditor.Sheet.FEEDBACK } }
            MenuRow(t("About Liftoff"), Icons.info) { run { model.sheet = ModelEditor.Sheet.ABOUT } }
        }
        VariantMenu(model, isChoosingVariant) { isChoosingVariant = false }
        ChoiceMenu(isChoosingAppearance, settings.appearance, Appearance.entries.map { Choice(it, it.label) }, { isChoosingAppearance = false }) { settings.appearance = it }
        ModeMenu(settings, isChoosingMode) { isChoosingMode = false }
    }
}

@Composable
fun LiftoffMenu(isOpen: Boolean, close: () -> Unit, content: @Composable () -> Unit) =
    DropdownMenu(isOpen, close, shape = RoundedCornerShape(12.dp), containerColor = palette.row, border = BorderStroke(1.dp, palette.border)) { content() }

/** The calculation mode for models without one of their own. */
@Composable
fun ModeRow(settings: Settings, onClick: () -> Unit) {
    val name = if (settings.calculationMode == CalculationMode.CLASSIC) t("Classic") else t("New")
    MenuRow("${t("Calculation mode")}: $name", Icons.mode, onClick = onClick)
}

@Composable
fun ModeMenu(settings: Settings, isOpen: Boolean, close: () -> Unit) =
    ChoiceMenu(isOpen, settings.calculationMode, listOf(Choice(CalculationMode.MODERN, t("New")), Choice(CalculationMode.CLASSIC, t("Classic"))), close) {
        settings.calculationMode = it
    }
