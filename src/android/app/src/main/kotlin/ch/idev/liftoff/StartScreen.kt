package ch.idev.liftoff

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.calculateEndPadding
import androidx.compose.foundation.layout.calculateStartPadding
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyGridScope
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.Solid
import ch.idev.liftoff.core.wingspanMm
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

private enum class StartSheet { WELCOME, IMPORT_OLD, STORAGE, AIRFOILS, HELP, FEEDBACK, ABOUT }

private class Sample(val document: ModelDocument, val picture: ModelPicture) {
    val name: String get() = document.inputs.name
}

private class DeletedModel(val name: String, val content: ByteArray, val folder: Node)

/** The first screen: the last model in large, all models of the user and the samples. */
@Composable
fun StartScreen(session: Session) {
    val shelf = session.shelf
    val scope = rememberCoroutineScope()
    val picker = rememberFilePicker()
    val share = rememberShare()
    var sheet by remember { mutableStateOf<StartSheet?>(null) }
    var renaming by remember { mutableStateOf<OwnModel?>(null) }
    var deleting by remember { mutableStateOf<OwnModel?>(null) }
    var deleted by remember { mutableStateOf<DeletedModel?>(null) }
    val models = shelf.models
    val samples by produceState(emptyList<Sample>(), models == null) {
        // The shelf waits for the airfoils that the samples need.
        if (models != null && value.isEmpty()) value = inBackground { ModelDocument.samples.map { Sample(it, ModelPicture.of(it)) } }
    }
    LaunchedEffect(Unit) { if (!session.settings.isWelcomed) sheet = StartSheet.WELCOME }

    fun change(work: () -> Unit) {
        scope.launch {
            try {
                inBackground(work)
            } catch (reason: Exception) {
                session.problem = reason.explanation
            }
            shelf.refresh()
        }
    }

    fun delete(model: OwnModel) = change {
        val content = model.file.read()
        model.file.delete()
        val folder = model.file.parent ?: return@change
        deleted = DeletedModel(model.name, content, folder)
    }

    val actions = object : CardActions {
        override fun open(model: OwnModel) {
            if (model.picture == null) {
                session.problem = t("Liftoff cannot read this file. It is damaged or comes from a newer version of Liftoff.")
            } else {
                session.open(OpenRequest.Own(model.file))
            }
        }

        override fun rename(model: OwnModel) {
            renaming = model
        }

        override fun copy(model: OwnModel) = change { ModelFolder.duplicate(model.file, t("%@ Copy", model.name)) }

        override fun share(model: OwnModel) = change { share(model.file.read(), model.name, model.file.type) }

        override fun delete(model: OwnModel) {
            deleting = model
        }
    }

    BoxWithConstraints(Modifier.fillMaxSize().gridPaper()) {
        val isWide = maxWidth > 700.dp
        val direction = LocalLayoutDirection.current
        val insets = WindowInsets.safeDrawing.asPaddingValues()
        val side = maxOf(if (isWide) 28.dp else 16.dp, (maxWidth - 1200.dp) / 2)
        val heroHeight = (maxHeight * 0.34f).coerceIn(210.dp, 380.dp)
        LazyVerticalGrid(
            GridCells.Adaptive(if (isWide) 210.dp else 150.dp),
            Modifier.fillMaxSize(),
            contentPadding = PaddingValues(
                start = side + insets.calculateStartPadding(direction),
                end = side + insets.calculateEndPadding(direction),
                top = insets.calculateTopPadding() + if (isWide) 20.dp else 8.dp,
                bottom = insets.calculateBottomPadding() + 28.dp,
            ),
            verticalArrangement = Arrangement.spacedBy(12.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            wide {
                Top(
                    isWide, heroHeight, models, samples, session,
                    openFile = { scope.launch { picker.pickFiles().firstOrNull()?.let { session.open(OpenRequest.Chosen(it)) } } },
                ) { sheet = it }
            }
            if (models == null) {
                wide { Box(Modifier.fillMaxWidth().height(120.dp), Alignment.Center) { CircularProgressIndicator() } }
            } else {
                wide {
                    Column {
                        Heading(t("My Models"))
                        StorageRow(session.storage) { sheet = StartSheet.STORAGE }
                        if (models.isEmpty()) Text(t("Your models appear here. Liftoff saves them by itself."), Modifier.padding(vertical = 8.dp))
                    }
                }
                items(models, key = { it.key }) { OwnCard(it, actions) }
            }
            wide {
                Column {
                    Heading(t("Samples"))
                    Note(t("A tap opens a copy that belongs to you."), Modifier.padding(top = 4.dp))
                }
            }
            items(samples, key = { "sample ${it.name}" }) { sample ->
                ModelCard(sample.name, sample.picture, null) { session.open(OpenRequest.Sample(sample.document)) }
            }
        }
        UndoBar(deleted, Modifier.align(Alignment.BottomCenter), { deleted = null }) { model ->
            deleted = null
            change { ModelFolder.add(model.name, model.folder) { model.content } }
        }
    }

    StartSheets(session, sheet) { next, model ->
        sheet = null
        if (next) session.requestTour()
        // The import can have added models.
        scope.launch {
            shelf.refresh()
            if (model != null) session.open(if (model.isUntouched) OpenRequest.New else OpenRequest.Sample(model))
        }
    }
    renaming?.let { model ->
        NameQuestion(t("Rename Model"), model.name, { renaming = null }) { typed ->
            val name = typed.trim()
            if (name.isNotEmpty() && name != model.name) change { ModelFolder.writeName(ModelFolder.rename(model.file, name)) }
        }
    }
    deleting?.let { model ->
        val note = if (session.storage.place == Storage.Place.DEVICE) "" else t("The model also disappears from your other devices with the same storage.")
        Message(note, t("Delete “%@”?", model.name), Answer(t("Delete"), isDestructive = true) { delete(model) }, refusal = t("Cancel")) { deleting = null }
    }
}

/** `close` gets a model if the user wants a tour with it. */
@Composable
private fun StartSheets(session: Session, sheet: StartSheet?, close: (startsTour: Boolean, model: ModelDocument?) -> Unit) {
    val dismiss = { close(false, null) }
    when (sheet) {
        null -> {}
        StartSheet.WELCOME, StartSheet.IMPORT_OLD -> WelcomeSheet(session, startsWithImport = sheet == StartSheet.IMPORT_OLD) { model ->
            session.settings.isWelcomed = true
            close(model != null, model)
        }
        StartSheet.STORAGE -> StorageSheet(session, dismiss)
        StartSheet.AIRFOILS -> SheetStack(t("Airfoils"), dismiss, isLarge = true) { AirfoilsPage(it) }
        StartSheet.HELP -> HelpSheet(ModelPage.FIRST_HELP_SUBJECT, dismiss)
        StartSheet.FEEDBACK -> FeedbackSheet(dismiss)
        StartSheet.ABOUT -> AboutSheet(dismiss)
    }
}

private fun LazyGridScope.wide(content: @Composable () -> Unit) = item(span = { GridItemSpan(maxLineSpan) }) { Box(Modifier.padding(bottom = 6.dp)) { content() } }

@Composable
private fun Heading(text: String) = Text(text, Modifier.padding(top = 10.dp).semantics { heading() }, style = Type.number)

@Composable
private fun Top(isWide: Boolean, height: Dp, models: List<OwnModel>?, samples: List<Sample>, session: Session, openFile: () -> Unit, show: (StartSheet) -> Unit) {
    val last = models?.firstOrNull { it.picture != null }
    val solid = last?.picture?.solid ?: samples.firstOrNull()?.picture?.solid
    val title = @Composable {
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            Text("Liftoff", Modifier.weight(1f).semantics { heading() }, style = Type.largeTitle)
            StartMenu(session.settings, show)
        }
    }
    val hero = @Composable { modifier: Modifier ->
        Column(
            modifier.clip(RoundedCornerShape(12.dp)).clickable(solid != null, role = Role.Button) {
                if (last != null) session.open(OpenRequest.Own(last.file)) else samples.firstOrNull()?.let { session.open(OpenRequest.Sample(it.document)) }
            },
            Arrangement.spacedBy(2.dp),
            Alignment.CenterHorizontally,
        ) {
            Box(Modifier.fillMaxWidth().height(height)) {
                if (solid != null) key(last?.key) { TurnableModel(solid, Modifier.fillMaxSize(), hasShadow = false, isTurnable = false) }
            }
            if (last != null) Note(t("Continue with “%@”", last.name), Modifier.padding(bottom = 4.dp))
        }
    }
    val buttons = @Composable { modifier: Modifier ->
        Row(modifier, Arrangement.spacedBy(10.dp)) {
            StartButton({ session.open(OpenRequest.New) }, Modifier.weight(1f), isPrimary = true) {
                Icon(Icons.add, null, Modifier.size(20.dp), tint = Palette.rail)
                Text(t("New Model"), color = Palette.rail, fontWeight = FontWeight.SemiBold)
            }
            StartButton(openFile) { Text(t("Open…"), fontWeight = FontWeight.Medium) }
        }
    }
    if (isWide) {
        Row(horizontalArrangement = Arrangement.spacedBy(24.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f), Arrangement.spacedBy(18.dp)) {
                title()
                buttons(Modifier.widthIn(max = 320.dp))
            }
            hero(Modifier.weight(1f))
        }
    } else {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            title()
            hero(Modifier.fillMaxWidth())
            buttons(Modifier.fillMaxWidth())
        }
    }
}

@Composable
private fun StartButton(onClick: () -> Unit, modifier: Modifier = Modifier, isPrimary: Boolean = false, content: @Composable RowScope.() -> Unit) = Row(
    modifier
        .clip(RoundedCornerShape(10.dp))
        .background(Color.White.copy(alpha = if (isPrimary) 1f else 0.14f))
        .clickable(role = Role.Button, onClick = onClick)
        .heightIn(min = 48.dp)
        .padding(horizontal = 14.dp),
    Arrangement.spacedBy(7.dp, Alignment.CenterHorizontally),
    Alignment.CenterVertically,
    content,
)

/** What the app offers without a model. */
@Composable
private fun StartMenu(settings: Settings, show: (StartSheet) -> Unit) {
    var isOpen by remember { mutableStateOf(false) }
    var isChoosingMode by remember { mutableStateOf(false) }
    val more = t("More")
    StartButton({ show(StartSheet.AIRFOILS) }) {
        Icon(Icons.airfoils, null)
        Text(t("Airfoils"), fontWeight = FontWeight.Medium)
    }
    Box {
        StartButton({ isOpen = true }, Modifier.semantics { contentDescription = more }) { Icon(Icons.more, null, Modifier.size(20.dp)) }
        LiftoffMenu(isOpen, { isOpen = false }) {
            fun open(sheet: StartSheet) {
                isOpen = false
                show(sheet)
            }
            MenuRow(t("Storage…"), Icons.folder) { open(StartSheet.STORAGE) }
            Separator()
            MenuRow(t("Welcome"), Icons.welcome) { open(StartSheet.WELCOME) }
            MenuRow(t("Bring Over Old Models…"), Icons.import) { open(StartSheet.IMPORT_OLD) }
            Separator()
            ModeRow(settings) {
                isOpen = false
                isChoosingMode = true
            }
            Separator()
            MenuRow(t("Help"), Icons.help) { open(StartSheet.HELP) }
            MenuRow(t("Give Feedback…"), Icons.feedback) { open(StartSheet.FEEDBACK) }
            MenuRow(t("About Liftoff"), Icons.info) { open(StartSheet.ABOUT) }
        }
        ModeMenu(settings, isChoosingMode) { isChoosingMode = false }
    }
}

@Composable
private fun StorageRow(storage: Storage, onClick: () -> Unit) {
    val (icon, text) = when {
        storage.isMissing -> Icons.warning to t("The storage cannot be reached")
        storage.place == Storage.Place.DEVICE -> Icons.device to t("Only on this device")
        else -> Icons.folder to t("In the folder that you chose")
    }
    Row(Modifier.clip(controlShape).clickable(role = Role.Button, onClick = onClick).heightIn(min = 40.dp), Arrangement.spacedBy(5.dp), Alignment.CenterVertically) {
        Icon(icon, null, Modifier.size(16.dp), tint = palette.muted)
        Note(text)
        Icon(Icons.forward, null, Modifier.size(12.dp), tint = palette.muted)
    }
}

private interface CardActions {
    fun open(model: OwnModel)
    fun rename(model: OwnModel)
    fun copy(model: OwnModel)
    fun share(model: OwnModel)
    fun delete(model: OwnModel)
}

@Composable
private fun OwnCard(model: OwnModel, actions: CardActions) {
    var isOpen by remember { mutableStateOf(false) }
    val label = t("More about “%@”", model.name)
    fun run(action: (OwnModel) -> Unit) {
        isOpen = false
        action(model)
    }
    Box {
        ModelCard(model.name, model.picture, model.folder, onLongClick = { isOpen = true }) { actions.open(model) }
        Box(Modifier.align(Alignment.BottomEnd)) {
            Box(Modifier.size(48.dp, 54.dp).clickable(role = Role.Button) { isOpen = true }.semantics { contentDescription = label }, Alignment.Center) {
                Icon(Icons.more, null, Modifier.size(20.dp), tint = Color.White)
            }
            LiftoffMenu(isOpen, { isOpen = false }) {
                if (model.picture != null) {
                    MenuRow(t("Rename…"), Icons.rename) { run(actions::rename) }
                    MenuRow(t("Copy"), Icons.copy) { run(actions::copy) }
                    MenuRow(t("Share…"), Icons.share) { run(actions::share) }
                }
                MenuRow(t("Delete"), Icons.delete, isDestructive = true) { run(actions::delete) }
            }
        }
    }
}

/** A drawn model with its name. */
@Composable
private fun ModelCard(name: String, picture: ModelPicture?, folder: String?, onLongClick: (() -> Unit)? = null, onClick: () -> Unit) {
    val shape = RoundedCornerShape(12.dp)
    Column(
        Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(palette.paper)
            // A deeper blue than the paper.
            .background(Color.Black.copy(alpha = 0.3f))
            .border(1.dp, Color.White.copy(alpha = 0.25f), shape)
            .combinedClickable(role = Role.Button, onLongClick = onLongClick, onClick = onClick),
    ) {
        Box(Modifier.fillMaxWidth().aspectRatio(240f / 130).background(palette.paper), Alignment.Center) {
            if (picture == null) Icon(Icons.warning, null, Modifier.size(26.dp), tint = palette.problem) else StillModel(picture.solid, Modifier.fillMaxSize())
        }
        Separator()
        Column(Modifier.padding(start = 12.dp, end = if (onLongClick == null) 12.dp else 46.dp, top = 9.dp, bottom = 9.dp), Arrangement.spacedBy(2.dp)) {
            Text(name, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(details(picture, folder), color = palette.muted, style = Type.caption, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

private fun details(picture: ModelPicture?, folder: String?): String {
    if (picture == null) return t("Not readable")
    val variants = if (picture.variantCount > 1) t("%lld variants", picture.variantCount) else null
    return listOfNotNull((picture.wingspanMm / 1000).text(2, "m"), variants, folder).joinToString(" · ")
}

@Composable
private fun StillModel(solid: Solid, modifier: Modifier) {
    val drawing = remember(solid) { ModelDrawing(solid, Camera.usual) }
    PointCanvas(modifier) { drawing.draw(this, drawing.placement(size, 10.0)) }
}

@Composable
private fun UndoBar(model: DeletedModel?, modifier: Modifier, forget: () -> Unit, bringBack: (DeletedModel) -> Unit) {
    LaunchedEffect(model) {
        if (model == null) return@LaunchedEffect
        delay(10_000)
        forget()
    }
    // It keeps its text while it disappears.
    var last by remember { mutableStateOf(model) }
    if (model != null) last = model
    AnimatedVisibility(model != null, modifier, slideInVertically { it } + fadeIn(), slideOutVertically { it } + fadeOut()) {
        val shown = last ?: return@AnimatedVisibility
        val shape = RoundedCornerShape(12.dp)
        Row(
            Modifier
                .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom + WindowInsetsSides.Horizontal))
                .padding(start = 16.dp, end = 16.dp, bottom = 8.dp)
                .widthIn(max = 480.dp)
                .fillMaxWidth()
                .clip(shape)
                .background(palette.row)
                .border(1.dp, palette.border, shape)
                .padding(start = 16.dp, end = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(t("“%@” is deleted.", shown.name), Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis)
            LinkButton(t("Undo"), isBold = true) { bringBack(shown) }
        }
    }
}

/** Replaces a new model with a sample or a model of the old Liftoff. */
@Composable
fun StartPicker(close: () -> Unit, choose: (ModelDocument) -> Unit) {
    val picker = rememberFilePicker()
    val scope = rememberCoroutineScope()
    var problem by remember { mutableStateOf<String?>(null) }

    suspend fun import() {
        val file = picker.pickFiles().firstOrNull() ?: return
        try {
            choose(inBackground { ModelDocument.imported(file) })
            close()
        } catch (reason: Exception) {
            problem = reason.explanation
        }
    }
    SheetStack(t("Sample or Old Model"), close, closing = t("Cancel")) { modifier ->
        Cards(modifier) {
            CardSection(t("Samples"), t("The samples use JX airfoils by Jochen Guenzel (CC BY-SA 4.0) instead of the original ones.")) {
                for (sample in ModelDocument.samples) {
                    row {
                        OpenRow(sample.inputs.name, wingspanMm(sample.inputs.variants[0]).text(unit = "mm")) {
                            choose(sample)
                            close()
                        }
                    }
                }
            }
            CardSection(below = {
                WideButton(t("Import from the Old Liftoff…"), icon = Icons.import) { scope.launch { import() } }
                problem?.let { Note(it, color = palette.problem) }
            })
        }
    }
}
