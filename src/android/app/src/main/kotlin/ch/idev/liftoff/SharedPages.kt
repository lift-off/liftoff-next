package ch.idev.liftoff

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.webkit.WebView
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableDoubleStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.core.net.toUri
import ch.idev.liftoff.core.CalculationMode
import ch.idev.liftoff.core.OldLiftoffImport
import ch.idev.liftoff.core.PlanException
import ch.idev.liftoff.core.PlanFormat
import ch.idev.liftoff.core.PlanLanguage
import ch.idev.liftoff.core.Variant
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.io.File

/** The help in a sheet. The subject can have the anchor of a heading. */
@Composable
fun HelpSheet(subject: String, close: () -> Unit) = SheetStack(t("Help"), close, isLarge = true) { modifier ->
    WebPageView(WebPage.HELP, PageContent(subject = subject), modifier.background(palette.row).navigationBarsPadding())
}

/** `null` until the results are there. The old ones stay while Liftoff calculates. */
@Composable
private fun pageResults(model: ModelEditor): String? {
    var results by remember { mutableStateOf<String?>(null) }
    val question = model.pageQuestion
    LaunchedEffect(question) { results = resultsForPages(question) }
    return results
}

/** The variants of the model side by side. */
@Composable
fun ComparisonPage(model: ModelEditor) {
    val results = pageResults(model)
    Box(Modifier.fillMaxSize().background(palette.row), Alignment.Center) {
        if (results == null) {
            CircularProgressIndicator()
        } else {
            WebPageView(WebPage.COMPARISON, PageContent(model.inputs.name, model.mode, results = results), Modifier.fillMaxSize().navigationBarsPadding()) {
                if (it == "editVariants") model.sheet = ModelEditor.Sheet.DETAILS
            }
        }
    }
}

private enum class Report(val subject: String) {
    DESIGN("design"), POLARS("polars"), NEUTRAL_POINT("neutralPoint"), SPAR("spar"), WING_JOINER("wingJoiner"), COMPARISON("comparison"), PLAN("plan"), ALL("all");

    val label: String
        get() = when (this) {
            DESIGN -> t("Design data")
            POLARS -> t("Performance")
            NEUTRAL_POINT -> t("Neutral point")
            SPAR -> t("Spar")
            WING_JOINER -> t("Joiner")
            COMPARISON -> t("Compare")
            PLAN -> t("Plan")
            ALL -> t("All")
        }
}

/** The reports as they look on paper. */
@Composable
fun ReportsPage(model: ModelEditor) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val share = rememberShare()
    val page = remember { WebPageHandle() }
    var report by remember { mutableStateOf(Report.DESIGN) }
    var isIn3D by remember { mutableStateOf(false) }
    var isPlanShown by remember { mutableStateOf(false) }
    val results = pageResults(model)
    val name = "${model.inputs.name} ${t("Report")}"

    suspend fun sharePdf(view: WebView) {
        val file = share.file(name, "pdf")
        // The dialog for printing can save a PDF too.
        if (view.writePdf(file)) share.send(file) else view.print(context, name)
    }
    Column(Modifier.fillMaxSize().background(palette.row)) {
        ChoiceBar(Report.entries.map { Choice(it, it.label) }, report) { report = it }
        Separator()
        if (report == Report.DESIGN || report == Report.ALL) {
            Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(t("Display"), Modifier.weight(1f))
                Segments(t("Display"), isIn3D, listOf(Choice(false, t("Plan")), Choice(true, "3D")), Modifier.width(150.dp)) { isIn3D = it }
            }
            Separator()
        }
        Box(Modifier.fillMaxWidth().weight(1f).background(palette.page), Alignment.Center) {
            if (results == null) {
                CircularProgressIndicator()
            } else {
                WebPageView(WebPage.REPORTS, PageContent(model.inputs.name, model.mode, report.subject, isIn3D, results), Modifier.fillMaxSize(), handle = page)
            }
        }
        Separator()
        Row(Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 14.dp, vertical = 10.dp), Arrangement.spacedBy(8.dp)) {
            WideButton(t("Share PDF"), Modifier.weight(1f), isEnabled = results != null) { page.view?.let { scope.launch { sharePdf(it) } } }
            WideButton(t("Print"), Modifier.weight(1f), isEnabled = results != null) { page.view?.print(context, name) }
            WideButton(t("Full Size…"), Modifier.weight(1f)) { isPlanShown = true }
        }
    }
    if (isPlanShown) FullSizePlanSheet(model) { isPlanShown = false }
}

/** The files to build from. */
@Composable
private fun FullSizePlanSheet(model: ModelEditor, close: () -> Unit) {
    val scope = rememberCoroutineScope()
    val share = rememberShare()
    var sheetingMm by remember { mutableDoubleStateOf(0.0) }
    var problem by remember { mutableStateOf<String?>(null) }

    suspend fun share(format: PlanFormat, name: String) {
        problem = null
        val language = if (Texts.language == "de") PlanLanguage.GERMAN else PlanLanguage.ENGLISH
        val (file, variant, modelName) = Triple(model.file, model.variant, model.inputs.name)
        try {
            val content = inBackground { file.fullSizePlan(variant, format, sheetingMm, language, modelName) }
            share(content, "$modelName $name", if (format == PlanFormat.DXF) "dxf" else "pdf")
        } catch (reason: PlanException) {
            problem = reason.text
        }
    }
    LowSheet(t("Plan in full size"), close) { modifier ->
        Cards(modifier) {
            CardSection { row { NumberRow(Term.SHEETING, sheetingMm, 0.0..20.0, unit = "mm", step = 0.5, decimals = 1) { sheetingMm = it } } }
            CardSection(footer = t("The right half in its real size, to build from."), below = {
                WideButton(t("PDF for a Plotter or Copy Shop")) { scope.launch { share(PlanFormat.PAGE, t("Plan full size")) } }
                WideButton(t("PDF on A4 Sheets")) { scope.launch { share(PlanFormat.SHEETS, t("Plan full size A4")) } }
                WideButton(t("Airfoil Templates as PDF")) { scope.launch { share(PlanFormat.AIRFOIL_TEMPLATES, t("Airfoil templates")) } }
                WideButton(t("DXF for CAD, Laser and Mill")) { scope.launch { share(PlanFormat.DXF, t("Plan")) } }
                problem?.let { ProblemRow(it) }
            })
        }
    }
}

private val PlanException.text: String
    get() = when (this) {
        is PlanException.MissingAirfoil -> t("An airfoil of the wing is missing. Check the root, the breaks and the tip: Liftoff needs at least one airfoil and must know each one you chose.")
        is PlanException.SheetingTooThick -> t("The sheeting is too thick. Nothing is left of the thinnest rib.")
        is PlanException.TooLarge -> t("The wing is too long for a single PDF page. Use the A4 sheets or DXF.")
    }

/** Where the chosen airfoil goes. The page knows the same names. */
class AirfoilPlace private constructor(
    /** Of the wing section. For the whole wing, this is the root. */
    val index: Int,
    variant: Variant,
    val isWholeWing: Boolean,
    /** The choice replaces this airfoil in all variants. */
    val missing: String?,
) {
    val json: String = variant.wing.sections[index].let { section ->
        JSONObject()
            .put("index", index)
            .put("sectionCount", variant.wing.sections.size)
            .put("chordMm", section.chordMm)
            .putOpt("current", section.airfoil.takeIf { missing == null })
            .putOpt("missing", missing)
            .put("isWholeWing", isWholeWing)
            .put("canBlend", !isWholeWing && section.airfoil != null && variant.isPanelBreak(index))
            .toString()
    }

    companion object {
        fun wholeWing(variant: Variant) = AirfoilPlace(0, variant, isWholeWing = true, missing = null)

        fun section(index: Int, variant: Variant) = AirfoilPlace(index, variant, isWholeWing = false, missing = null)

        fun missing(name: String, variant: Variant) =
            AirfoilPlace(variant.wing.sections.indexOfFirst { it.airfoil == name }.coerceAtLeast(0), variant, isWholeWing = false, missing = name)
    }
}

/** Search, polars, wind tunnel and the airfoils of the user, as in the desktop app. Without a model, the page shows only the library. */
@Composable
fun AirfoilsPage(modifier: Modifier, model: ModelEditor? = null, place: AirfoilPlace? = null, onChoose: () -> Unit = {}) {
    val picker = rememberFilePicker()
    val share = rememberShare()
    val context = LocalContext.current
    val settings = context.session.settings
    var helpSubject by remember { mutableStateOf<String?>(null) }

    suspend fun ask(json: String): String {
        if (model == null) return inBackground { Library.airfoils.answerPage(json, settings.calculationMode) }
        val (file, variants, mode) = Triple(model.file, model.inputs.variants, model.mode)
        val answer = inBackground { file.answerAirfoilPage(json, variants, mode) }
        answer.model?.let { model.file = it }
        return answer.json
    }

    suspend fun answer(question: PageQuestion): String {
        val files: List<File> = when (question.command) {
            "open_link" -> {
                context.openLink(question.text("url").toUri())
                return PageQuestion.CANCELED
            }
            "export_airfoil" -> {
                val (name, type) = question.text("name") to question.text("extension")
                val content = if (model == null) Library.airfoils.file(name, type) else model.file.airfoilFile(name, type)
                share(content ?: return """{"problem":"inaccessible"}""", name, type)
                return PageQuestion.CANCELED
            }
            "read_airfoil_file" -> picker.copies(picker.pickFiles())
            "import_airfoils" ->
                if (question.flag("fromFolder")) listOfNotNull(picker.pickFolder()?.let { picker.copyOfFolder(it) }) else picker.copies(picker.pickFiles(allowsSeveral = true))
            else -> return ask(question.json)
        }
        return if (files.isEmpty()) PageQuestion.CANCELED else ask(question.with(files))
    }

    val content = PageContent(modelName = model?.inputs?.name.orEmpty(), results = place?.json ?: "null")
    WebPageView(WebPage.AIRFOILS, content, modifier.background(palette.row).navigationBarsPadding().imePadding(), onQuestion = ::answer) { message ->
        val value = message.substringAfter(':')
        when (message.substringBefore(':')) {
            "help" -> helpSubject = value
            "choose" -> if (model != null && place != null) {
                model.choose(value.ifEmpty { null }, place)
                onChoose()
            }
        }
    }
    helpSubject?.let { subject -> HelpSheet(subject) { helpSubject = null } }
}

/** The airfoil page for one place of the model. */
@Composable
fun AirfoilSheet(model: ModelEditor, place: AirfoilPlace, close: () -> Unit) =
    SheetStack(t("Airfoils"), close, isLarge = true, closing = t("Cancel")) { AirfoilsPage(it, model, place, close) }

/** `null` blends the airfoil between the neighbors. */
private fun ModelEditor.choose(airfoil: String?, place: AirfoilPlace) {
    val thickness = airfoil?.let { file.airfoilThicknessPercent(it) }?.rounded(1)
    if (place.missing != null && airfoil != null) {
        inputs = inputs.copy(variants = inputs.variants.map { it.withReplacedAirfoil(place.missing, airfoil) })
    } else if (place.isWholeWing && airfoil != null) {
        variant = variant.withAirfoil(airfoil, thickness)
    } else if (place.index in variant.wing.sections.indices) {
        variant = variant.withSectionAirfoil(place.index, airfoil, thickness)
    }
}

/** The page of the first start, and the import from the old Liftoff. `close` gets the model for a tour. */
@Composable
fun WelcomeSheet(session: Session, startsWithImport: Boolean, close: (ModelDocument?) -> Unit) {
    val picker = rememberFilePicker()
    val context = LocalContext.current
    /** Rust copies the models into this folder, and Kotlin from there into the storage. */
    val target = remember { File(context.cacheDir, "imported").apply { deleteRecursively(); mkdirs() } }
    var oldLiftoff by remember { mutableStateOf<OldLiftoffImport?>(null) }
    var picture by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(Unit) {
        session.shelf.refresh()
        picture = inBackground {
            val model = ModelDocument.sample("Nimbus")
            model.file.resultsForPages(model.inputs.variants, 0u, CalculationMode.MODERN)
        }
    }

    suspend fun answer(question: PageQuestion): String {
        val import = oldLiftoff ?: OldLiftoffImport(Library.airfoils, (session.storage.folder?.root as? DiskNode)?.file?.path ?: target.path).also { oldLiftoff = it }
        if (question.command != "choose_old_liftoff") return inBackground { import.answer(question.json) }
        val folder = picker.pickFolder()?.let { picker.copyOfFolder(it) } ?: return PageQuestion.CANCELED
        return inBackground { import.answer(question.with(listOf(folder))) }
    }
    DisposableEffect(Unit) { onDispose { session.takeOver(target) } }

    Sheet({ close(null) }, isLarge = true) {
        val shown = picture
        if (shown == null) {
            Box(Modifier.fillMaxSize(), Alignment.Center) { CircularProgressIndicator() }
        } else {
            val content = PageContent(calculationMode = session.settings.calculationMode, subject = if (startsWithImport) "import" else "", results = shown)
            WebPageView(WebPage.WELCOME, content, Modifier.fillMaxWidth().weight(1f).background(palette.row).navigationBarsPadding(), onQuestion = ::answer) {
                when (it) {
                    "create" -> close(ModelDocument.new())
                    "sample" -> close(ModelDocument.sample("Quasar"))
                    "finish" -> close(null)
                }
            }
        }
    }
}

/** The page of the about window in the desktop app. */
@Composable
fun AboutSheet(close: () -> Unit) {
    val context = LocalContext.current
    SheetStack(t("About Liftoff"), close, isLarge = true) { modifier ->
        WebPageView(WebPage.ABOUT, PageContent(), modifier.background(palette.paper).navigationBarsPadding(), onQuestion = { question ->
            if (question.command == "about") return@WebPageView aboutContent(context)
            if (question.command == "open_link") context.openLink(question.text("url").toUri())
            PageQuestion.CANCELED
        })
    }
}

/** The answer for `loadAbout` in `backend.ts`. */
private fun aboutContent(context: Context): String {
    fun text(file: String) = context.assets.open(file).use { it.readBytes().decodeToString() }
    val about = JSONObject()
        .put("version", BuildConfig.VERSION_NAME)
        .put("isBeta", BuildConfig.VERSION_NAME.startsWith("0."))
        .put("system", "android")
        .put("neuralFoilLicense", text("LICENSE-NeuralFoil.txt"))
        .put("libraries", text("THIRD-PARTY.txt"))
    return JSONObject().put("value", about).toString()
}

/** False if no app can open it. */
private fun Context.openLink(link: Uri): Boolean = try {
    startActivity(Intent(if (link.scheme == "mailto") Intent.ACTION_SENDTO else Intent.ACTION_VIEW, link))
    true
} catch (_: ActivityNotFoundException) {
    false
}

/** Where feedback goes. The addresses are those of the desktop app. `system` is such as "Android 16, Pixel 9". */
class Feedback(val version: String, system: String) {
    /** The files in .github/ISSUE_TEMPLATE. */
    enum class Form(val file: String) {
        BUG("1-bug.yml"), WRONG_RESULT("2-wrong-result.yml"), WISH_OR_QUESTION("3-wish-or-question.yml");

        val label: String
            get() = when (this) {
                BUG -> t("Bug")
                WRONG_RESULT -> t("Wrong result")
                WISH_OR_QUESTION -> t("Wish or question")
            }
    }

    private val build = "Liftoff $version, $system"

    fun issueLink(form: Form): String =
        "https://github.com/lift-off/liftoff-next/issues/new?template=${Uri.encode(form.file)}&version=${Uri.encode(build)}"

    fun mailLink(subject: String, question: String): String =
        "mailto:$ADDRESS?subject=${Uri.encode(subject)}&body=${Uri.encode("$question\r\n\r\n\r\n\r\n--\r\n$build")}"

    companion object {
        const val ADDRESS = "liftoff@idev.ch"

        val current get() = Feedback(BuildConfig.VERSION_NAME, "Android ${Build.VERSION.RELEASE}, ${Build.MODEL}")
    }
}

@Composable
fun FeedbackSheet(close: () -> Unit) {
    val context = LocalContext.current
    var hasNoMail by remember { mutableStateOf(false) }
    val feedback = Feedback.current
    SheetStack(t("Give Feedback"), close) { modifier ->
        Cards(modifier) {
            CardSection(t("What would you like to report?"), t("GitHub opens in your browser. You need a free account there, and everyone can read along.")) {
                for (form in Feedback.Form.entries) {
                    row {
                        Row(
                            Modifier.fillMaxWidth().clickable(role = Role.Button) { context.openLink(feedback.issueLink(form).toUri()) }.padding(vertical = 8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(form.label, Modifier.weight(1f))
                            Icon(Icons.external, null, Modifier.size(16.dp), tint = palette.muted)
                        }
                    }
                }
            }
            CardSection(below = {
                WideButton(t("Use E-Mail Instead"), icon = Icons.mail) {
                    hasNoMail = !context.openLink(feedback.mailLink(t("Feedback on Liftoff %@", feedback.version), t("What did you notice?")).toUri())
                }
                if (hasNoMail) SelectionContainer { Note(t("No mail app is set up on this device. The address is %@.", Feedback.ADDRESS)) }
            })
        }
    }
}
