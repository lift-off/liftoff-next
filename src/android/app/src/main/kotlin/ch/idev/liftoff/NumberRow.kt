package ch.idev.liftoff

import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp

/** For a value that Liftoff can suggest. */
class Suggestion(val isUsed: Boolean, val use: () -> Unit)

/** Knows which number the user edits, for the buttons above the keyboard. */
@Stable
class NumberEditor {
    class Editing(val owner: Any, val move: (Int) -> Unit, val end: () -> Unit)

    var editing by mutableStateOf<Editing?>(null)
        private set

    fun begin(editing: Editing) {
        this.editing = editing
    }

    fun end(owner: Any) {
        if (editing?.owner == owner) editing = null
    }
}

val LocalNumberEditor = compositionLocalOf<NumberEditor?> { null }

/**
 * A row where the user types a number. It counts when the user leaves the field, because the
 * numbers in between would change the model on the way.
 */
@Composable
fun NumberRow(
    term: Term,
    value: Double?,
    range: Limit,
    modifier: Modifier = Modifier,
    name: String? = null,
    unit: String = "",
    step: Double = 1.0,
    decimals: Int = 0,
    suggestion: Suggestion? = null,
    change: (Double) -> Unit,
) {
    val shown = value?.inputText(decimals).orEmpty()
    var typed by remember { mutableStateOf(TextFieldValue(shown)) }
    var isOutOfRange by remember { mutableStateOf(false) }
    var isFocused by remember { mutableStateOf(false) }
    val owner = remember { Any() }
    val focus = remember { FocusRequester() }
    val focusManager = LocalFocusManager.current
    val editor = LocalNumberEditor.current

    LaunchedEffect(value) {
        typed = TextFieldValue(shown, if (isFocused) TextRange(shown.length) else TextRange.Zero)
        isOutOfRange = false
    }

    fun enter() {
        if (typed.text == shown) return
        val number = numberFrom(typed.text)
        typed = TextFieldValue(shown)
        if (number == null) return
        if (number !in range) {
            isOutOfRange = true
            return
        }
        typed = TextFieldValue(number.inputText(decimals))
        change(number)
    }
    val currentEnter by rememberUpdatedState(::enter)
    val move by rememberUpdatedState { steps: Int ->
        (numberFrom(typed.text) ?: value)?.let { start ->
            val next = (start + steps * step).rounded(decimals).coerceIn(range)
            val text = next.inputText(decimals)
            typed = TextFieldValue(text, TextRange(text.length))
            change(next)
        }
        Unit
    }
    DisposableEffect(Unit) {
        onDispose {
            if (isFocused) currentEnter()
            editor?.end(owner)
        }
    }

    Column(modifier.fillMaxWidth().clickable(remember { MutableInteractionSource() }, indication = null) { focus.requestFocus() }, Arrangement.spacedBy(2.dp)) {
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            Box(Modifier.weight(1f)) { TermLabel(term, name = name) }
            ControlBox(modifier = Modifier.width(122.dp).then(if (isFocused) Modifier.border(2.dp, palette.accent, controlShape) else Modifier)) {
                BasicTextField(
                    typed,
                    { typed = it },
                    Modifier
                        .weight(1f)
                        .focusRequester(focus)
                        .semantics { contentDescription = name ?: term.label }
                        .onFocusChanged { state ->
                            if (state.isFocused == isFocused) return@onFocusChanged
                            isFocused = state.isFocused
                            if (isFocused) {
                                isOutOfRange = false
                                typed = typed.copy(selection = TextRange(0, typed.text.length))
                                editor?.begin(NumberEditor.Editing(owner, { move(it) }) { focusManager.clearFocus() })
                            } else {
                                currentEnter()
                                editor?.end(owner)
                            }
                        },
                    textStyle = Type.body.copy(
                        color = LocalContentColor.current,
                        textAlign = TextAlign.End,
                        fontFeatureSettings = "tnum",
                        fontStyle = if (suggestion?.isUsed == true) FontStyle.Italic else null,
                    ),
                    keyboardOptions = KeyboardOptions(
                        // Many keyboards for decimal numbers have no minus.
                        keyboardType = if (range.start < 0) KeyboardType.Text else KeyboardType.Decimal,
                        imeAction = ImeAction.Done,
                    ),
                    keyboardActions = KeyboardActions(onDone = { focusManager.clearFocus() }),
                    singleLine = true,
                    cursorBrush = SolidColor(palette.accent),
                    decorationBox = { field ->
                        Box(contentAlignment = Alignment.CenterEnd) {
                            if (typed.text.isEmpty()) Text("–", color = palette.muted)
                            field()
                        }
                    },
                )
                if (unit.isNotEmpty()) Text(unit, color = palette.muted)
            }
        }
        if (isOutOfRange) {
            Note(t("Allowed: %@ to %@", range.start.shortText(decimals), range.endInclusive.shortText(decimals)), color = palette.problem)
        } else if (suggestion != null) {
            if (suggestion.isUsed) Note(t("Suggestion")) else LinkButton(t("Use suggestion"), icon = Icons.reset, isSmall = true, onClick = suggestion.use)
        }
    }
}

/** A line or a paragraph. It counts at once. */
@Composable
fun TextRow(name: String, value: String, isLong: Boolean = false, change: (String) -> Unit) {
    // The field keeps the cursor, also while the model changes.
    var typed by remember { mutableStateOf(value) }
    LaunchedEffect(value) { if (value != typed) typed = value }
    BasicTextField(
        typed,
        {
            typed = it
            change(it)
        },
        Modifier.fillMaxWidth().semantics { contentDescription = name },
        textStyle = Type.body.copy(color = LocalContentColor.current),
        singleLine = !isLong,
        cursorBrush = SolidColor(palette.accent),
        decorationBox = { field ->
            Box {
                if (typed.isEmpty()) Text(name, color = palette.muted)
                field()
            }
        },
    )
}
