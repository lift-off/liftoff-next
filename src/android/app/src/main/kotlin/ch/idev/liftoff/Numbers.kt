package ch.idev.liftoff

import java.text.NumberFormat
import java.util.Locale
import kotlin.math.abs
import kotlin.math.floor
import kotlin.math.pow
import kotlin.math.sign

/** Halves go away from zero. */
fun Double.rounded(decimals: Int = 0): Double {
    val factor = 10.0.pow(decimals)
    return sign * floor(abs(this) * factor + 0.5) / factor
}

private fun format(value: Double, minDecimals: Int, maxDecimals: Int, isGrouped: Boolean): String =
    NumberFormat.getNumberInstance(Locale.getDefault()).run {
        minimumFractionDigits = minDecimals
        maximumFractionDigits = maxDecimals
        isGroupingUsed = isGrouped
        // The sum turns -0 into 0.
        format(value + 0.0)
    }

/** For the eye, in the notation of the user. */
fun Double.text(decimals: Int = 0, unit: String = ""): String {
    val number = format(rounded(decimals), decimals, decimals, isGrouped = true)
    return if (unit.isEmpty()) number else if (unit == "°") number + unit else "$number $unit"
}

@JvmName("textOrDash")
fun Double?.text(decimals: Int = 0, unit: String = ""): String = this?.text(decimals, unit) ?: "–"

/** Without needless zeros. */
fun Double.shortText(decimals: Int): String = format(rounded(decimals), 0, decimals, isGrouped = true)

/** For a text field. A separator between thousands could be read as a decimal point. */
fun Double.inputText(decimals: Int): String = format(rounded(decimals), 0, decimals, isGrouped = false)

private val number = Regex("""[-+]?(\d+\.?\d*|\.\d+)""")

/** Reads a number with a decimal point or comma. */
fun numberFrom(typed: String): Double? {
    val plain = typed.filterNot { it.isWhitespace() || it in "'’" }.replace('−', '-').replace(',', '.')
    return if (number.matches(plain)) plain.toDouble() else null
}
