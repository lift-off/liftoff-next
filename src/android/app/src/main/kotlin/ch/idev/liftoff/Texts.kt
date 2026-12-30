package ch.idev.liftoff

import android.content.Context
import ch.idev.liftoff.core.ImportNote
import ch.idev.liftoff.core.Problem
import ch.idev.liftoff.core.Verdict
import org.json.JSONObject
import java.util.Locale

/** The texts of all apps, by their English text. `build-assets.mjs` takes them from the iOS app and from `texts.json`. */
object Texts {
    private var catalog: Map<String, String> = emptyMap()

    /** All other languages get English. */
    val language: String get() = if (Locale.getDefault().language == "de") "de" else "en"

    fun load(context: Context) {
        catalog = read(context.assets.open("texts.json").bufferedReader().use { it.readText() }, language)
    }

    fun read(json: String, language: String): Map<String, String> {
        val texts = JSONObject(json)
        val column = if (language == "de") 1 else 0
        return texts.keys().asSequence().associateWith { texts.getJSONArray(it).getString(column) }
    }

    fun find(key: String): String = catalog[key] ?: key
}

private val placeholder = Regex("""%(?:(\d+)\$)?(?:@|lld)""")

/** The text in the language of the user. The values take the places of `%@` and `%lld`. */
fun t(key: String, vararg values: Any): String {
    var next = 0
    return placeholder.replace(Texts.find(key)) { found ->
        val index = found.groupValues[1].toIntOrNull()?.minus(1) ?: next++
        values[index].toString()
    }
}

val StabilityLevel.label: String
    get() = when (this) {
        StabilityLevel.SAFE -> t("Safe")
        StabilityLevel.GLIDE -> t("level.glide")
        StabilityLevel.SPEED -> t("level.speed")
    }

val StabilityLevel.use: String
    get() = when (this) {
        StabilityLevel.SAFE -> t("Stable position after Perseke, for all models and the first flight.")
        StabilityLevel.GLIDE -> t("For the best glide, for example F3J and large gliders. Only for skilled pilots.")
        StabilityLevel.SPEED -> t("For high speed, for example F3B and F3F. Only for experts.")
    }

val Problem.text: String
    get() = when (this) {
        Problem.AspectRatioTooLow -> t("Not possible: aspect ratio too low")
        Problem.TailTooClose -> t("Not possible: tail too close to the wing")
        Problem.UnknownAirfoil -> t("Not possible: airfoil is missing")
        Problem.MissingAirfoil -> t("Not possible: choose an airfoil")
        Problem.MissingWingLoading -> t("Not possible: wing loading is missing")
        Problem.MissingLiftCoefficient -> t("Not possible: lift CL is missing")
        Problem.MissingStaticMargin -> t("Not possible: static margin is missing")
        Problem.MissingHorizontalTail -> t("Not possible: horizontal tail is missing")
        Problem.MissingAirfoilThickness -> t("Not possible: thickness is missing")
        Problem.MissingSparWidth -> t("Not possible: spar width is missing")
        is Problem.SparTooWeak -> t("The wing is too thin for this load (cut at %@ mm)", positionMm.text())
        Problem.Other -> t("Not possible")
    }

val ImportNote.text: String
    get() = when (this) {
        is ImportNote.VariantSkipped -> t("Variant “%@” was incomplete and is missing.", variant)
        is ImportNote.PanelBreakConflict -> t("Variant “%@”: a panel break was entered twice with different values. Please check the shape.", variant)
        is ImportNote.PanelBreakWithoutSweep -> t("Variant “%@”: a panel break had no sweep. Liftoff assumes a straight quarter-chord line.", variant)
        is ImportNote.PanelBreakSkipped -> t("Variant “%@”: an incomplete panel break is missing.", variant)
        is ImportNote.PanelBreakOutOfOrder -> t("Variant “%@”: a panel break does not lie between its neighbors. Please check the positions.", variant)
        is ImportNote.TailSkipped -> t("Variant “%@”: the horizontal tail was incomplete and is missing.", variant)
        is ImportNote.AirfoilUnclear -> t("Airfoil “%@”: the outline is probably damaged. Please check it.", airfoil)
    }

val Verdict.label: String
    get() = when (this) {
        Verdict.UNSTABLE -> t("Unstable")
        Verdict.DIVES_IN -> t("Dives into the ground")
        Verdict.STALLS -> t("Porpoises and stalls")
        Verdict.NO_EQUILIBRIUM -> t("Finds no equilibrium")
        Verdict.BARELY_STABLE -> t("Barely stable")
        Verdict.TOO_FAST -> t("Flies too fast")
        Verdict.TOO_SLOW -> t("Flies too slowly and porpoises")
        Verdict.CALM -> t("Glides calmly")
        Verdict.RECOVERS -> t("Recovers well")
    }

private val Verdict.meaning: String
    get() = when (this) {
        Verdict.UNSTABLE -> t("The center of gravity lies behind the neutral point. Every disturbance grows by itself.")
        Verdict.DIVES_IN -> t("The model does not raise its nose again and flies into the ground.")
        Verdict.STALLS -> t("The model climbs, gets too slow and loses its lift.")
        Verdict.NO_EQUILIBRIUM -> t("There is no steady glide with these values.")
        Verdict.BARELY_STABLE -> t("The center of gravity lies just ahead of the neutral point. Even a small disturbance hardly dies out.")
        Verdict.TOO_FAST -> t("The model glides faster than at the CL that you design it for.")
        Verdict.TOO_SLOW -> t("The model glides more slowly than at the CL that you design it for. It comes closer to the stall.")
        Verdict.CALM -> t("Center of gravity and decalage fit together.")
        Verdict.RECOVERS -> t("The model finds its way from the dive back into the glide by itself.")
    }

val Trial.Advice.text: String
    get() = when (this) {
        is Trial.Advice.OfVerdict -> verdict.meaning
        Trial.Advice.MoveForward -> t("Move the center of gravity forward and then set the fitting decalage.")
        is Trial.Advice.UseFitting -> t("A decalage of %@ fits this center of gravity.", decalageDegrees.text(1, "°"))
        Trial.Advice.LessLift -> t("The decalage fits. A lower CL keeps the model further away from the stall.")
        Trial.Advice.LowMargin -> t("The static margin is small. For the first flight, the center of gravity belongs further forward.")
    }

val LoadCase.label: String
    get() = when (kind) {
        LoadCase.Kind.THERMAL -> t("Thermal glider")
        LoadCase.Kind.ALLROUND -> t("Everyday glider")
        LoadCase.Kind.LARGE -> t("Large glider")
        LoadCase.Kind.COMPETITION -> t("F3B, F3J, F3F")
        LoadCase.Kind.EXTREME -> t("Extreme load")
    }

fun sectionName(index: Int, count: Int): String = when (index) {
    0 -> t("Root")
    count - 1 -> t("Tip")
    else -> t("Panel break %lld", index)
}
