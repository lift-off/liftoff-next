package ch.idev.liftoff

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/** Groups of rows on cards, as in the desktop app. */
@Composable
fun Cards(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    val editor = remember { NumberEditor() }
    CompositionLocalProvider(LocalNumberEditor provides editor) {
        Column(modifier.background(palette.page).imePadding(), Arrangement.SpaceBetween) {
            Column(
                Modifier.weight(1f, fill = false).fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 14.dp, vertical = 16.dp),
                verticalArrangement = Arrangement.spacedBy(18.dp),
            ) {
                content()
                // Where a sheet or page reaches the edge of the screen.
                Spacer(Modifier.navigationBarsPadding())
            }
            editor.editing?.let { EditingBar(it) }
        }
    }
}

/** The buttons above the keyboard. */
@Composable
private fun EditingBar(editing: NumberEditor.Editing) {
    Column(Modifier.background(palette.row)) {
        Separator()
        Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 4.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            IconBox(Icons.remove, t("Less")) { editing.move(-1) }
            IconBox(Icons.add, t("More")) { editing.move(1) }
            Spacer(Modifier.weight(1f))
            LinkButton(t("Done"), isBold = true, onClick = editing.end)
        }
    }
}

/** A heading, rows on a card, controls below it and a note. */
@Composable
fun CardSection(
    header: String? = null,
    footer: String? = null,
    modifier: Modifier = Modifier,
    /** Explains the heading. */
    term: Term? = null,
    below: (@Composable ColumnScope.() -> Unit)? = null,
    rows: (CardRows.() -> Unit)? = null,
) {
    Column(modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        if (header != null) Text(header, Modifier.semantics { heading() }, fontWeight = FontWeight.SemiBold)
        if (term != null) TermLabel(term, Modifier.semantics { heading() }, style = Type.body.copy(fontWeight = FontWeight.SemiBold))
        val list = rows?.let { CardRows().apply(it).rows }.orEmpty()
        if (list.isNotEmpty()) {
            val shape = RoundedCornerShape(10.dp)
            Column(Modifier.fillMaxWidth().clip(shape).background(palette.row).border(1.dp, palette.border, shape).padding(horizontal = 12.dp)) {
                list.forEachIndexed { index, row ->
                    if (index > 0) Separator()
                    Box(Modifier.fillMaxWidth().heightIn(min = 48.dp).padding(vertical = 5.dp), Alignment.CenterStart) { row() }
                }
            }
        }
        below?.invoke(this)
        if (footer != null) Note(footer)
    }
}

class CardRows {
    internal val rows = mutableListOf<@Composable () -> Unit>()

    fun row(content: @Composable () -> Unit) {
        rows += content
    }
}

@Composable
fun Note(text: String, modifier: Modifier = Modifier, color: Color = palette.muted) = Text(text, modifier, color = color, style = Type.footnote)

@Composable
fun Separator(modifier: Modifier = Modifier) = HorizontalDivider(modifier, 1.dp, palette.border)

/** The gray box around everything that the user can change. */
@Composable
fun ControlBox(onClick: (() -> Unit)? = null, modifier: Modifier = Modifier, content: @Composable RowScope.() -> Unit) {
    Row(
        modifier
            .clip(controlShape)
            .background(palette.control)
            .then(if (onClick == null) Modifier else Modifier.clickable(role = Role.Button, onClick = onClick))
            .heightIn(min = 36.dp)
            .padding(horizontal = 10.dp),
        Arrangement.spacedBy(6.dp),
        Alignment.CenterVertically,
        content,
    )
}

val controlShape = RoundedCornerShape(7.dp)

@Composable
fun IconBox(icon: ImageVector, name: String, modifier: Modifier = Modifier, onClick: () -> Unit) {
    ControlBox(onClick, modifier.semantics { contentDescription = name }) { Icon(icon, null, Modifier.size(20.dp)) }
}

/** Text in the accent color that does something. */
@Composable
fun LinkButton(text: String, modifier: Modifier = Modifier, isBold: Boolean = false, icon: ImageVector? = null, isSmall: Boolean = false, onClick: () -> Unit) {
    Row(
        modifier.clip(controlShape).clickable(role = Role.Button, onClick = onClick).heightIn(min = if (isSmall) 32.dp else 48.dp).padding(horizontal = if (isSmall) 0.dp else 6.dp),
        Arrangement.spacedBy(5.dp),
        Alignment.CenterVertically,
    ) {
        CompositionLocalProvider(LocalContentColor provides palette.accent) {
            icon?.let { Icon(it, null, Modifier.size(15.dp)) }
            Text(text, fontWeight = if (isBold) FontWeight.SemiBold else null, style = if (isSmall) Type.footnote else Type.body)
        }
    }
}

/** As wide as the cards. */
@Composable
fun WideButton(
    text: String,
    modifier: Modifier = Modifier,
    icon: ImageVector? = null,
    isPrimary: Boolean = false,
    isDestructive: Boolean = false,
    isEnabled: Boolean = true,
    onClick: () -> Unit,
) {
    val color = if (isPrimary) palette.row else if (isDestructive) palette.problem else palette.text
    Row(
        modifier
            .fillMaxWidth()
            .alpha(if (isEnabled) 1f else 0.45f)
            .clip(controlShape)
            .background(if (isPrimary) palette.accent else palette.control)
            .clickable(isEnabled, role = Role.Button, onClick = onClick)
            .heightIn(min = 48.dp)
            .padding(horizontal = 10.dp),
        Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally),
        Alignment.CenterVertically,
    ) {
        icon?.let { Icon(it, null, Modifier.size(20.dp), tint = color) }
        Text(text, color = color, textAlign = TextAlign.Center)
    }
}

class Choice<Value>(val value: Value, val name: String)

/** A choice between a few options that stay visible. */
@Composable
fun <Value> Segments(name: String, selection: Value, options: List<Choice<Value>>, modifier: Modifier = Modifier, onSelect: (Value) -> Unit) {
    Row(modifier.fillMaxWidth().clip(CircleShape).background(palette.control).padding(2.dp).semantics { contentDescription = name }) {
        for (option in options) {
            val isSelected = option.value == selection
            Box(
                Modifier
                    .weight(1f)
                    .then(if (isSelected) Modifier.shadow(1.5.dp, CircleShape).background(palette.raised, CircleShape) else Modifier.clip(CircleShape))
                    .selectable(isSelected, role = Role.RadioButton) { onSelect(option.value) }
                    .heightIn(min = 40.dp)
                    .padding(horizontal = 6.dp),
                Alignment.Center,
            ) {
                Text(option.name, fontWeight = if (isSelected) FontWeight.Medium else null, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
    }
}

/** A row with a menu of options. */
@Composable
fun <Value> ChoiceRow(name: String, selection: Value, options: List<Choice<Value>>, onSelect: (Value) -> Unit) {
    var isOpen by remember { mutableStateOf(false) }
    Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        Text(name, Modifier.weight(1f))
        Box {
            ControlBox({ isOpen = true }, Modifier.semantics { contentDescription = name }) {
                Text(options.firstOrNull { it.value == selection }?.name.orEmpty())
                Icon(Icons.down, null, Modifier.size(14.dp))
            }
            ChoiceMenu(isOpen, selection, options, { isOpen = false }, onSelect)
        }
    }
}

@Composable
fun <Value> ChoiceMenu(isOpen: Boolean, selection: Value, options: List<Choice<Value>>, close: () -> Unit, onSelect: (Value) -> Unit) {
    LiftoffMenu(isOpen, close) {
        for (option in options) {
            MenuRow(option.name, icon = null, isChecked = option.value == selection) {
                close()
                onSelect(option.value)
            }
        }
    }
}

@Composable
fun MenuRow(text: String, icon: ImageVector?, isChecked: Boolean = false, isEnabled: Boolean = true, isDestructive: Boolean = false, onClick: () -> Unit) {
    val color = if (isDestructive) palette.problem else palette.text
    DropdownMenuItem(
        text = { Text(text, color = if (isEnabled) color else color.copy(alpha = 0.4f), style = Type.body) },
        onClick = onClick,
        enabled = isEnabled,
        leadingIcon = icon?.let { { Icon(it, null, Modifier.size(20.dp), tint = if (isEnabled) color else color.copy(alpha = 0.4f)) } },
        trailingIcon = if (isChecked) ({ Icon(Icons.check, null, Modifier.size(18.dp), tint = palette.accent) }) else null,
    )
}

/** A row of choices that scrolls where it is too long. */
@Composable
fun <Value> ChoiceBar(options: List<Choice<Value>>, selection: Value, padding: PaddingValues = PaddingValues(horizontal = 14.dp, vertical = 10.dp), onSelect: (Value) -> Unit) {
    Row(Modifier.horizontalScroll(rememberScrollState()).padding(padding), Arrangement.spacedBy(6.dp)) {
        for (option in options) {
            val isSelected = option.value == selection
            Box(
                Modifier
                    .clip(controlShape)
                    .background(if (isSelected) palette.accent else palette.control)
                    .selectable(isSelected, role = Role.Tab) { onSelect(option.value) }
                    .heightIn(min = 40.dp)
                    .padding(horizontal = 14.dp),
                Alignment.Center,
            ) {
                Text(option.name, color = if (isSelected) palette.row else palette.text, fontWeight = if (isSelected) FontWeight.SemiBold else null, maxLines = 1)
            }
        }
    }
}

class Result(val term: Term, val value: String)

/** The most important numbers side by side. */
@Composable
fun ResultGrid(results: List<Result>) {
    BoxWithConstraints(Modifier.fillMaxWidth().padding(vertical = 6.dp)) {
        val columns = maxOf(1, ((maxWidth + 10.dp) / (96.dp + 10.dp)).toInt())
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            for (line in results.chunked(columns)) {
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.Bottom) {
                    for (result in line) {
                        Column(Modifier.weight(1f).semantics(mergeDescendants = true) {}) {
                            CompositionLocalProvider(LocalContentColor provides palette.muted) { TermLabel(result.term, style = Type.caption) }
                            Text(result.value, style = Type.number, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis)
                        }
                    }
                    repeat(columns - line.size) { Spacer(Modifier.weight(1f)) }
                }
            }
        }
    }
}

/** A row that opens more values. */
@Composable
fun OpenRow(title: String, value: String, onClick: () -> Unit) {
    Row(Modifier.fillMaxWidth().clickable(role = Role.Button, onClick = onClick), Arrangement.SpaceBetween, Alignment.CenterVertically) {
        Text(title, Modifier.weight(1f, fill = false).padding(end = 8.dp))
        ControlBox(modifier = Modifier.weight(1.4f, fill = false)) {
            Text(value, Modifier.weight(1f, fill = false).padding(vertical = 6.dp), textAlign = TextAlign.End)
            Icon(Icons.forward, null, Modifier.size(14.dp))
        }
    }
}

/** Why Liftoff cannot calculate something. */
@Composable
fun ProblemRow(text: String) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        Icon(Icons.warning, null, Modifier.size(20.dp), tint = palette.problem)
        Text(text, color = palette.problem)
    }
}

/** A drawing with its values: above them on a phone, beside them where there is room. */
@Composable
fun DrawingAndValues(drawing: @Composable (Modifier) -> Unit, values: @Composable (Modifier) -> Unit) {
    BoxWithConstraints(Modifier.fillMaxSize().background(palette.paper)) {
        val target = Modifier.tourTarget(TourTarget.Values)
        if (LocalLayout.current.isDrawingBeside) {
            Row(Modifier.fillMaxSize()) {
                drawing(Modifier.weight(1f))
                VerticalLine()
                values(target.fillMaxHeight().width(minOf(380.dp, this@BoxWithConstraints.maxWidth / 2)))
            }
        } else {
            // Typing must not make the drawing smaller.
            val height = LocalLayout.current.height * if (maxWidth > 600.dp) 0.45f else 0.36f
            Column(Modifier.fillMaxSize()) {
                drawing(Modifier.fillMaxWidth().height(minOf(height, this@BoxWithConstraints.maxHeight * 0.6f)))
                Separator()
                values(target.fillMaxWidth().weight(1f))
            }
        }
    }
}

@Composable
private fun VerticalLine() = Surface(Modifier.width(1.dp), color = palette.border) { Box(Modifier.fillMaxSize()) }
