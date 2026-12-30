package ch.idev.liftoff

import android.content.Context
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import androidx.core.content.edit
import ch.idev.liftoff.core.CalculationMode

/** The colors of the iOS app: light like paper, dark like a blueprint. */
class Palette(val isDark: Boolean) {
    private fun color(light: Long, dark: Long) = Color(0xFF000000 or if (isDark) dark else light)

    val accent = color(0x0A5BD8, 0x9CC3FF)
    val border = color(0xDFE3E9, 0x3B424D)
    val canopyDark = Color(0xFF14264A)
    val canopyLight = Color(0xFF536FA6)
    val control = color(0xE6EAF0, 0x363D48)
    val grid = color(0xD8E3F1, 0x2154A9)
    val gridMinor = color(0xEDF2F9, 0x134599)
    val ink = color(0x13233F, 0xFFFFFF)
    val mark = color(0xCF2A12, 0xFFB09C)
    val modelDark = color(0x7D95C0, 0x5B86D3)
    val modelLight = Color.White
    val muted = color(0x596273, 0xB4BCC9)
    val mutedInk = color(0x51617E, 0xCAD8F3)
    val outline = color(0x13233F, 0x06225A)
    val page = color(0xF1F3F6, 0x1F2329)
    val paper = color(0xFDFEFF, 0x0B3C90)
    val problem = color(0xB3261E, 0xFFB4A9)
    val raised = color(0xFFFFFF, 0x59647A)
    val row = color(0xFFFFFF, 0x282D35)
    val selected = Color(0x407F8FA9)
    val surface = color(0xDFEAFC, 0x1F55B3)
    val text = color(0x1C2230, 0xF2F4F8)

    companion object {
        /** The bars are blue in both looks. */
        val rail = Color(0xFF0B3C90)
        val light = Palette(isDark = false)
        val dark = Palette(isDark = true)
    }
}

private val LocalPalette = staticCompositionLocalOf { Palette.light }

val palette: Palette
    @Composable @ReadOnlyComposable
    get() = LocalPalette.current

object Type {
    val body = TextStyle(fontSize = 15.sp, lineHeight = 20.sp)
    val footnote = TextStyle(fontSize = 13.sp, lineHeight = 18.sp)
    val caption = TextStyle(fontSize = 12.sp, lineHeight = 16.sp)
    val small = TextStyle(fontSize = 11.sp, lineHeight = 13.sp)
    val headline = TextStyle(fontSize = 17.sp, lineHeight = 22.sp, fontWeight = FontWeight.SemiBold)
    val number = TextStyle(fontSize = 20.sp, lineHeight = 25.sp, fontWeight = FontWeight.SemiBold, fontFeatureSettings = "tnum")
    val largeTitle = TextStyle(fontSize = 34.sp, lineHeight = 41.sp, fontWeight = FontWeight.Bold)
}

@Composable
fun LiftoffTheme(isDark: Boolean, content: @Composable () -> Unit) {
    val palette = if (isDark) Palette.dark else Palette.light
    val scheme = (if (isDark) darkColorScheme() else lightColorScheme()).copy(
        primary = palette.accent,
        onPrimary = palette.row,
        secondaryContainer = palette.control,
        onSecondaryContainer = palette.text,
        background = palette.page,
        onBackground = palette.text,
        surface = palette.row,
        onSurface = palette.text,
        onSurfaceVariant = palette.muted,
        surfaceContainerLow = palette.page,
        surfaceContainer = palette.row,
        surfaceContainerHigh = palette.row,
        surfaceContainerHighest = palette.control,
        outline = palette.border,
        outlineVariant = palette.border,
        error = palette.problem,
    )
    MaterialTheme(colorScheme = scheme) {
        CompositionLocalProvider(
            LocalPalette provides palette,
            LocalContentColor provides palette.text,
            LocalTextStyle provides Type.body,
            content = content,
        )
    }
}

/** Light like paper or dark like a blueprint, as in the desktop app. */
enum class Appearance {
    AUTOMATIC, LIGHT, DARK;

    val label: String
        get() = when (this) {
            AUTOMATIC -> t("Automatic")
            LIGHT -> t("Light")
            DARK -> t("Dark")
        }

    val isDark: Boolean
        @Composable
        get() = when (this) {
            AUTOMATIC -> isSystemInDarkTheme()
            LIGHT -> false
            DARK -> true
        }
}

/** What the user set for the whole app. */
class Settings(context: Context) {
    private val preferences = context.getSharedPreferences("settings", Context.MODE_PRIVATE)
    private var savedAppearance by mutableStateOf(Appearance.entries.firstOrNull { it.name == preferences.getString("appearance", null) } ?: Appearance.AUTOMATIC)
    private var savedMode by mutableStateOf(if (preferences.getBoolean("isClassicMode", false)) CalculationMode.CLASSIC else CalculationMode.MODERN)
    private var savedWelcome by mutableStateOf(preferences.getBoolean("isWelcomed", false))

    var appearance: Appearance
        get() = savedAppearance
        set(value) {
            savedAppearance = value
            preferences.edit { putString("appearance", value.name) }
        }

    /** For models without a mode of their own. */
    var calculationMode: CalculationMode
        get() = savedMode
        set(value) {
            savedMode = value
            preferences.edit { putBoolean("isClassicMode", value == CalculationMode.CLASSIC) }
        }

    var isWelcomed: Boolean
        get() = savedWelcome
        set(value) {
            savedWelcome = value
            preferences.edit { putBoolean("isWelcomed", value) }
        }
}
