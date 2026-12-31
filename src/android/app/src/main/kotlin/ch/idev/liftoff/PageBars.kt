package ch.idev.liftoff

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import ch.idev.liftoff.core.CalculationMode

/** The pages of a model in the order of the work. A phone has no room for all pages at once. */
enum class PageArea(val icon: ImageVector, val pages: List<ModelPage>) {
    DRAFT(Icons.design, listOf(ModelPage.DESIGN, ModelPage.FORM, ModelPage.AIRFOILS)),
    FLIGHT(Icons.testFlight, listOf(ModelPage.BALANCE, ModelPage.PERFORMANCE, ModelPage.TEST_FLIGHT)),
    BUILDING(Icons.spar, listOf(ModelPage.SPAR, ModelPage.WING_JOINER)),
    OUTPUT(Icons.reports, listOf(ModelPage.REPORTS, ModelPage.COMPARISON));

    val label: String
        get() = when (this) {
            DRAFT -> t("Draft")
            FLIGHT -> t("Flight")
            BUILDING -> t("Build")
            OUTPUT -> t("Output")
        }

    companion object {
        fun of(page: ModelPage): PageArea = entries.first { page in it.pages }
    }
}

private fun light(alpha: Float) = Color.White.copy(alpha = alpha)

/** The areas as tabs. Each one opens the page that the user saw there last. */
@Composable
fun AreaBar(page: ModelPage, isBeside: Boolean, modifier: Modifier, open: (ModelPage) -> Unit) {
    val lastPages = remember { mutableStateMapOf<PageArea, ModelPage>() }
    LaunchedEffect(page) { lastPages[PageArea.of(page)] = page }
    val button = @Composable { area: PageArea, space: Modifier ->
        val isSelected = area == PageArea.of(page)
        Column(
            space.clip(controlShape).selectable(isSelected, role = Role.Tab) { open(lastPages[area] ?: area.pages[0]) }.heightIn(min = 52.dp),
            Arrangement.spacedBy(3.dp, Alignment.CenterVertically),
            Alignment.CenterHorizontally,
        ) {
            Icon(area.icon, null, tint = light(if (isSelected) 1f else 0.7f))
            Text(area.label, color = light(if (isSelected) 1f else 0.7f), fontWeight = if (isSelected) FontWeight.SemiBold else null, style = Type.small, maxLines = 1)
        }
    }
    if (isBeside) {
        Column(modifier.fillMaxHeight().windowInsetsPadding(WindowInsets.systemBars).padding(horizontal = 8.dp, vertical = 6.dp), Arrangement.spacedBy(4.dp)) {
            for (area in PageArea.entries) button(area, Modifier.fillMaxWidth())
        }
    } else {
        Row(modifier.windowInsetsPadding(WindowInsets.navigationBars).padding(horizontal = 8.dp, vertical = 6.dp), Arrangement.spacedBy(2.dp)) {
            for (area in PageArea.entries) button(area, Modifier.weight(1f))
        }
    }
}

/** The pages of the shown area. */
@Composable
fun PagePicker(page: ModelPage, open: (ModelPage) -> Unit) {
    Row(
        Modifier.fillMaxWidth().padding(start = 14.dp, end = 14.dp, bottom = 8.dp).clip(RoundedCornerShape(9.dp)).background(light(0.15f)).padding(2.dp),
        Arrangement.spacedBy(2.dp),
    ) {
        for (shown in PageArea.of(page).pages) {
            val isSelected = shown == page
            Box(
                Modifier
                    .weight(1f)
                    .tourTarget(TourTarget.Button(shown))
                    .clip(controlShape)
                    .background(light(if (isSelected) 1f else 0f))
                    .selectable(isSelected, role = Role.Tab) { open(shown) }
                    .heightIn(min = 40.dp)
                    .padding(horizontal = 6.dp),
                Alignment.Center,
            ) {
                Text(
                    shown.label,
                    color = if (isSelected) Palette.rail else Color.White,
                    fontWeight = if (isSelected) FontWeight.SemiBold else FontWeight.Medium,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

/** The bar above everything on a phone. */
@Composable
fun PhoneBar(model: ModelEditor, page: ModelPage, close: () -> Unit, rename: (String) -> Unit, startTour: () -> Unit) {
    var isRenaming by remember { mutableStateOf(false) }
    Bar {
        BarButton(Icons.back, t("Models"), onClick = close)
        Text(
            model.inputs.name,
            Modifier
                .weight(1f)
                .tourTarget(TourTarget.Name)
                .clip(controlShape)
                .clickable(onClickLabel = t("Rename")) { isRenaming = true }
                .padding(horizontal = 6.dp, vertical = 11.dp)
                .semantics { heading() },
            color = Color.White,
            style = Type.headline,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        BarButton(Icons.help, t("Help")) { model.sheet = ModelEditor.Sheet.HELP }
        ModelMenu(model, hasSidebar = false, startTour)
    }
    HelpAnchor(model, page)
    if (isRenaming) NameQuestion(t("Rename Model"), model.inputs.name, { isRenaming = false }, rename)
}

/** The bar above the page on a tablet. The name is in the sidebar. */
@Composable
fun TabletBar(model: ModelEditor, page: ModelPage, startTour: () -> Unit) {
    Bar {
        Text(page.label, Modifier.weight(1f).padding(horizontal = 10.dp).semantics { heading() }, color = Color.White, style = Type.headline)
        BarButton(Icons.undo, t("Undo"), model.open.canUndo, model.open::undo)
        BarButton(Icons.redo, t("Redo"), model.open.canRedo, model.open::redo)
        BarButton(Icons.help, t("Help")) { model.sheet = ModelEditor.Sheet.HELP }
        ModelMenu(model, hasSidebar = true, startTour)
    }
    HelpAnchor(model, page)
}

/** The help begins with the page that the user sees. */
@Composable
private fun HelpAnchor(model: ModelEditor, page: ModelPage) {
    if (model.sheet == ModelEditor.Sheet.HELP) HelpSheet(page.helpSubject) { model.sheet = null }
}

@Composable
private fun Bar(content: @Composable RowScope.() -> Unit) = Row(
    Modifier.fillMaxWidth().windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top)).height(56.dp).padding(horizontal = 6.dp),
    verticalAlignment = Alignment.CenterVertically,
    content = content,
)

@Composable
fun BarButton(icon: ImageVector, name: String, isEnabled: Boolean = true, onClick: () -> Unit) {
    Box(
        Modifier.size(48.dp).clip(controlShape).clickable(isEnabled, role = Role.Button, onClick = onClick).semantics { contentDescription = name },
        Alignment.Center,
    ) { Icon(icon, null, tint = light(if (isEnabled) 1f else 0.4f)) }
}

/** Without the airfoils, which stay at the bottom. */
val sidebarSections = listOf(
    PageArea.DRAFT to listOf(ModelPage.DESIGN, ModelPage.FORM),
    PageArea.FLIGHT to listOf(ModelPage.BALANCE, ModelPage.PERFORMANCE, ModelPage.TEST_FLIGHT),
    PageArea.BUILDING to listOf(ModelPage.SPAR, ModelPage.WING_JOINER),
    PageArea.OUTPUT to listOf(ModelPage.COMPARISON, ModelPage.REPORTS),
)

/** The same as in the desktop app, in the same order. */
@Composable
fun ModelSidebar(model: ModelEditor, page: ModelPage, close: () -> Unit, rename: (String) -> Unit, modifier: Modifier, open: (ModelPage) -> Unit) {
    val editVariants = { model.sheet = ModelEditor.Sheet.DETAILS }
    Column(modifier.fillMaxHeight().windowInsetsPadding(WindowInsets.systemBars).padding(start = 10.dp, end = 10.dp, top = 6.dp, bottom = 10.dp)) {
        SidebarButton(t("Models"), Icons.models, isSelected = false, onClick = close)
        Line()
        Column(Modifier.weight(1f).verticalScroll(rememberScrollState()), Arrangement.spacedBy(2.dp)) {
            NameField(model.inputs.name, rename)
            VariantRow(model, editVariants)
            for ((area, pages) in sidebarSections) {
                Text(
                    area.label,
                    Modifier.padding(start = 8.dp, end = 8.dp, top = 6.dp).semantics { heading() },
                    color = light(0.7f),
                    fontWeight = FontWeight.SemiBold,
                    style = Type.caption,
                )
                for (shown in pages) PageButton(shown, page, open)
            }
        }
        val isClassic = model.mode == CalculationMode.CLASSIC
        Box(Modifier.fillMaxWidth().clip(controlShape).clickable(role = Role.Button, onClick = editVariants).heightIn(min = 40.dp).padding(horizontal = 8.dp), Alignment.CenterStart) {
            Text(
                if (isClassic) t("Calculation mode: Classic") else t("Calculation mode: New"),
                color = light(if (isClassic) 1f else 0.7f),
                fontWeight = if (isClassic) FontWeight.SemiBold else null,
                style = Type.caption,
            )
        }
        Line()
        PageButton(ModelPage.AIRFOILS, page, open)
    }
}

@Composable
private fun Line() = Box(Modifier.padding(vertical = 8.dp).fillMaxWidth().height(1.dp).background(light(0.18f)))

/** An empty name or one that does not work leaves the old one. */
@Composable
private fun NameField(name: String, rename: (String) -> Unit) {
    var typed by remember(name) { mutableStateOf(name) }
    var isFocused by remember { mutableStateOf(false) }
    val focusManager = LocalFocusManager.current
    val label = t("Name of the model")
    Row(
        Modifier.fillMaxWidth().tourTarget(TourTarget.Name).clip(controlShape).background(light(if (isFocused) 0.15f else 0f)).heightIn(min = 44.dp).padding(horizontal = 8.dp),
        Arrangement.spacedBy(6.dp),
        Alignment.CenterVertically,
    ) {
        BasicTextField(
            typed,
            { typed = it },
            Modifier.weight(1f).semantics { contentDescription = label }.onFocusChanged {
                if (isFocused && !it.isFocused) {
                    rename(typed)
                    typed = name
                }
                isFocused = it.isFocused
            },
            textStyle = Type.headline.copy(color = Color.White),
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
            keyboardActions = KeyboardActions(onDone = { focusManager.clearFocus() }),
            singleLine = true,
            cursorBrush = SolidColor(Color.White),
        )
        Icon(Icons.rename, null, Modifier.size(16.dp), tint = light(0.7f))
    }
}

@Composable
private fun VariantRow(model: ModelEditor, editVariants: () -> Unit) {
    var isOpen by remember { mutableStateOf(false) }
    val box = Modifier.clip(controlShape).background(light(0.15f))
    Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp), Arrangement.spacedBy(6.dp)) {
        Box(Modifier.weight(1f)) {
            Row(
                box.fillMaxWidth().clickable(onClickLabel = t("Variant")) { isOpen = true }.heightIn(min = 40.dp).padding(horizontal = 10.dp),
                Arrangement.spacedBy(4.dp),
                Alignment.CenterVertically,
            ) {
                Text(model.inputs.label(model.savedVariant), Modifier.weight(1f), color = Color.White, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Icon(Icons.unfold, null, Modifier.size(14.dp), tint = Color.White)
            }
            VariantMenu(model, isOpen) { isOpen = false }
        }
        val label = t("Model and Variants…")
        Box(box.clickable(role = Role.Button, onClick = editVariants).size(40.dp).semantics { contentDescription = label }, Alignment.Center) {
            Icon(Icons.more, null, Modifier.size(20.dp), tint = Color.White)
        }
    }
}

@Composable
fun VariantMenu(model: ModelEditor, isOpen: Boolean, close: () -> Unit) {
    val focusManager = LocalFocusManager.current
    ChoiceMenu(isOpen, model.savedVariant.id, model.inputs.variants.map { Choice(it.id, model.inputs.label(it)) }, close) {
        // A number that the user still types belongs to the variant before.
        focusManager.clearFocus()
        model.variantId = it
    }
}

@Composable
private fun PageButton(shown: ModelPage, page: ModelPage, open: (ModelPage) -> Unit) {
    val requester = remember { BringIntoViewRequester() }
    LaunchedEffect(page) { if (shown == page) requester.bringIntoView() }
    SidebarButton(shown.label, shown.icon, shown == page, Modifier.bringIntoViewRequester(requester).tourTarget(TourTarget.Button(shown))) { open(shown) }
}

@Composable
private fun SidebarButton(name: String, icon: ImageVector, isSelected: Boolean, modifier: Modifier = Modifier, onClick: () -> Unit) {
    Row(
        modifier
            .fillMaxWidth()
            .clip(controlShape)
            .background(light(if (isSelected) 0.2f else 0f))
            .selectable(isSelected, role = Role.Tab, onClick = onClick)
            .heightIn(min = 40.dp)
            .padding(horizontal = 8.dp),
        Arrangement.spacedBy(10.dp),
        Alignment.CenterVertically,
    ) {
        Icon(icon, null, tint = Color.White)
        Text(name, color = Color.White, fontWeight = if (isSelected) FontWeight.SemiBold else null, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}
