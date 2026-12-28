use serde::Deserialize;
use tauri::menu::{Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Wry};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Labels {
    about: String,
    check_for_updates: String,
    settings: String,
    hide: String,
    hide_others: String,
    show_all: String,
    quit: String,
    file: String,
    models: String,
    new_model: String,
    open: String,
    import: String,
    save: String,
    save_as: String,
    print: String,
    send: String,
    delete_model: String,
    import_wing: String,
    import_tail: String,
    export_wing: String,
    export_tail: String,
    close: String,
    edit: String,
    undo: String,
    redo: String,
    cut: String,
    copy: String,
    paste: String,
    select_all: String,
    view: String,
    design: String,
    form: String,
    center_of_gravity: String,
    performance: String,
    test_flight: String,
    spar: String,
    wing_joiner: String,
    airfoils: String,
    zoom_in: String,
    zoom_out: String,
    zoom_reset: String,
    theme: String,
    model: String,
    model_details: String,
    compare_variants: String,
    insert_break: String,
    delete_break: String,
    window: String,
    minimize: String,
    fullscreen: String,
    help: String,
    help_here: String,
    first_steps: String,
    tour: String,
    welcome: String,
    website: String,
    support: String,
}

/// macOS compares the typed character, so this works on every keyboard layout.
#[cfg(target_os = "macos")]
const ZOOM_IN_KEYS: &str = "Cmd+NumpadAdd";
#[cfg(not(target_os = "macos"))]
const ZOOM_IN_KEYS: &str = "Ctrl+=";

/// Builds the native menu. Own entries reach the UI as a `menu` event with their id.
pub fn build(app: &AppHandle, labels: &Labels) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, label: &str, accelerator: Option<&str>| {
        let builder = MenuItemBuilder::with_id(id, label);
        match accelerator {
            Some(keys) => builder.accelerator(keys).build(app),
            None => builder.build(app),
        }
    };

    let application = SubmenuBuilder::new(app, "Liftoff")
        .item(&item("about", &labels.about, None)?)
        .item(&item("checkForUpdates", &labels.check_for_updates, None)?)
        .separator()
        .item(&item("settings", &labels.settings, Some("CmdOrCtrl+,"))?)
        .separator()
        .hide_with_text(&labels.hide)
        .hide_others_with_text(&labels.hide_others)
        .show_all_with_text(&labels.show_all)
        .separator()
        // The native entry would quit without asking about unsaved changes.
        .item(&item("quit", &labels.quit, Some("CmdOrCtrl+Q"))?)
        .build()?;
    let wing_designer = SubmenuBuilder::new(app, "Wing Designer")
        .item(&item("importWing", &labels.import_wing, None)?)
        .item(&item("importTail", &labels.import_tail, None)?)
        .separator()
        .item(&item("exportWing", &labels.export_wing, None)?)
        .item(&item("exportTail", &labels.export_tail, None)?)
        .build()?;
    let file = SubmenuBuilder::new(app, &labels.file)
        .item(&item("models", &labels.models, Some("CmdOrCtrl+Shift+O"))?)
        .item(&item("newModel", &labels.new_model, Some("CmdOrCtrl+N"))?)
        .item(&item("open", &labels.open, Some("CmdOrCtrl+O"))?)
        .item(&item("import", &labels.import, None)?)
        .separator()
        .item(&item("save", &labels.save, Some("CmdOrCtrl+S"))?)
        .item(&item("saveAs", &labels.save_as, Some("CmdOrCtrl+Shift+S"))?)
        .separator()
        .item(&wing_designer)
        .item(&item("send", &labels.send, None)?)
        .item(&item("print", &labels.print, Some("CmdOrCtrl+P"))?)
        .separator()
        .item(&item("deleteModel", &labels.delete_model, None)?)
        .item(&item("close", &labels.close, Some("CmdOrCtrl+W"))?)
        .build()?;
    let edit = SubmenuBuilder::new(app, &labels.edit)
        .item(&item("undo", &labels.undo, Some("CmdOrCtrl+Z"))?)
        .item(&item("redo", &labels.redo, Some("CmdOrCtrl+Shift+Z"))?)
        .separator()
        .cut_with_text(&labels.cut)
        .copy_with_text(&labels.copy)
        .paste_with_text(&labels.paste)
        .select_all_with_text(&labels.select_all)
        .build()?;
    let view = SubmenuBuilder::new(app, &labels.view)
        .item(&item("design", &labels.design, Some("CmdOrCtrl+1"))?)
        .item(&item("form", &labels.form, Some("CmdOrCtrl+2"))?)
        .item(&item(
            "centerOfGravity",
            &labels.center_of_gravity,
            Some("CmdOrCtrl+3"),
        )?)
        .item(&item(
            "performance",
            &labels.performance,
            Some("CmdOrCtrl+4"),
        )?)
        .item(&item(
            "testFlight",
            &labels.test_flight,
            Some("CmdOrCtrl+5"),
        )?)
        .item(&item("spar", &labels.spar, Some("CmdOrCtrl+6"))?)
        .item(&item(
            "wingJoiner",
            &labels.wing_joiner,
            Some("CmdOrCtrl+7"),
        )?)
        .separator()
        .item(&item("airfoils", &labels.airfoils, Some("CmdOrCtrl+8"))?)
        .separator()
        .item(&item("zoomIn", &labels.zoom_in, Some(ZOOM_IN_KEYS))?)
        .item(&item("zoomOut", &labels.zoom_out, Some("CmdOrCtrl+-"))?)
        .item(&item("zoomReset", &labels.zoom_reset, Some("CmdOrCtrl+0"))?)
        .separator()
        .item(&item("theme", &labels.theme, None)?)
        .separator()
        .fullscreen_with_text(&labels.fullscreen)
        .build()?;
    let model = SubmenuBuilder::new(app, &labels.model)
        .item(&item("modelDetails", &labels.model_details, None)?)
        .item(&item("compareVariants", &labels.compare_variants, None)?)
        .separator()
        .item(&item(
            "insertBreak",
            &labels.insert_break,
            Some("CmdOrCtrl+K"),
        )?)
        .item(&item("deleteBreak", &labels.delete_break, None)?)
        .build()?;
    let window = SubmenuBuilder::new(app, &labels.window)
        .minimize_with_text(&labels.minimize)
        .build()?;

    let help = SubmenuBuilder::new(app, &labels.help)
        .item(&item("help", &labels.help_here, Some("F1"))?)
        .item(&item("firstSteps", &labels.first_steps, None)?)
        .separator()
        .item(&item("tour", &labels.tour, None)?)
        .item(&item("welcome", &labels.welcome, None)?)
        .separator()
        .item(&item("website", &labels.website, None)?)
        .item(&item("support", &labels.support, None)?)
        .build()?;

    MenuBuilder::new(app)
        .items(&[&application, &file, &edit, &view, &model, &window, &help])
        .build()
}
