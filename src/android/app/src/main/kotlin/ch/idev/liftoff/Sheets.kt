package ch.idev.liftoff

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.DialogWindowProvider
import androidx.core.view.WindowCompat

/** The whole screen on a phone, a panel on a tablet. `isLarge` is for pages with much to see. */
@Composable
fun Sheet(close: () -> Unit, isLarge: Boolean = false, content: @Composable ColumnScope.() -> Unit) {
    Dialog(close, DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false, dismissOnClickOutside = !isLarge)) {
        val view = LocalView.current
        val isDark = palette.isDark
        BoxWithConstraints(Modifier.fillMaxSize(), Alignment.Center) {
            val isPanel = maxWidth > 700.dp && maxHeight > 500.dp
            SideEffect {
                val window = (view.parent as? DialogWindowProvider)?.window ?: return@SideEffect
                // Behind a panel lies the darkened page.
                WindowCompat.getInsetsController(window, view).isAppearanceLightStatusBars = !isDark && !isPanel
                WindowCompat.getInsetsController(window, view).isAppearanceLightNavigationBars = !isDark && !isPanel
            }
            val shape = RoundedCornerShape(14.dp)
            Column(
                if (isPanel) {
                    Modifier
                        .windowInsetsPadding(WindowInsets.safeDrawing)
                        .padding(24.dp)
                        .widthIn(max = if (isLarge) 1100.dp else 560.dp)
                        .fillMaxWidth()
                        .then(if (isLarge) Modifier.fillMaxHeight() else Modifier.height(minOf(700.dp, maxHeight * 0.85f)))
                        .clip(shape)
                        .background(palette.page)
                        .border(1.dp, palette.border, shape)
                } else {
                    Modifier.fillMaxSize().background(palette.page).windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal + WindowInsetsSides.Top))
                },
            ) {
                CompositionLocalProvider(LocalContentColor provides palette.text, LocalTextStyle provides Type.body) { content() }
            }
        }
    }
}

/** A sheet with a title and a button to close it. */
@Composable
fun SheetStack(title: String, close: () -> Unit, isLarge: Boolean = false, closing: String = t("Done"), content: @Composable (Modifier) -> Unit) {
    Sheet(close, isLarge) {
        SheetHeader(title, close, closing)
        content(Modifier.fillMaxWidth().weight(1f))
    }
}

@Composable
fun SheetHeader(title: String, close: () -> Unit, closing: String = t("Done")) {
    Row(Modifier.fillMaxWidth().padding(start = 20.dp, end = 14.dp, top = 8.dp, bottom = 4.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
        Text(title, Modifier.weight(1f).semantics { heading() }, style = Type.headline)
        LinkButton(closing, isBold = true, onClick = close)
    }
}

/** From below, so that the drawing above stays visible. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LowSheet(title: String, close: () -> Unit, content: @Composable (Modifier) -> Unit) {
    ModalBottomSheet(close, containerColor = palette.page, contentColor = palette.text, contentWindowInsets = { WindowInsets.navigationBars }) {
        SheetHeader(title, close)
        content(Modifier.fillMaxWidth())
    }
}

class Answer(val name: String, val isDestructive: Boolean = false, val action: () -> Unit = {})

/** A message, with answers if there is something to decide. */
@Composable
fun Message(text: String, title: String? = null, answer: Answer = Answer(t("OK")), refusal: String? = null, close: () -> Unit) {
    AlertDialog(
        onDismissRequest = close,
        confirmButton = {
            TextButton({
                close()
                answer.action()
            }) { Text(answer.name, color = if (answer.isDestructive) palette.problem else palette.accent, fontWeight = FontWeight.SemiBold) }
        },
        dismissButton = refusal?.let { { TextButton(close) { Text(it, color = palette.accent) } } },
        title = title?.let { { Text(it, style = Type.headline) } },
        text = if (text.isEmpty()) null else ({ Text(text, style = Type.body) }),
        shape = RoundedCornerShape(14.dp),
        containerColor = palette.row,
        titleContentColor = palette.text,
        textContentColor = palette.text,
    )
}

/** Asks for a name. */
@Composable
fun NameQuestion(title: String, name: String, close: () -> Unit, rename: (String) -> Unit) {
    var typed = name
    AlertDialog(
        onDismissRequest = close,
        confirmButton = {
            TextButton({
                close()
                rename(typed)
            }) { Text(t("Rename"), color = palette.accent, fontWeight = FontWeight.SemiBold) }
        },
        dismissButton = { TextButton(close) { Text(t("Cancel"), color = palette.accent) } },
        title = { Text(title, style = Type.headline) },
        text = {
            Box(Modifier.clip(controlShape).background(palette.control).padding(12.dp)) { TextRow(t("Name"), name) { typed = it } }
        },
        shape = RoundedCornerShape(14.dp),
        containerColor = palette.row,
        titleContentColor = palette.text,
        textContentColor = palette.text,
    )
}
