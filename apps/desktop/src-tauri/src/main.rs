#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod airfoil_library;
mod calculation;
mod commands;
mod documents;
mod menu;
mod panel_break;
mod samples;
mod sweep;

use tauri::Emitter;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(commands::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::open_samples,
            commands::airfoil_library,
            commands::open_files,
            commands::find_airfoils,
            commands::save_model,
            commands::close_model,
            commands::design_model,
            commands::suggested_tail,
            commands::insert_panel_break,
            commands::set_menu
        ])
        .on_menu_event(|app, event| {
            // Fails only while the window closes.
            let _ = app.emit("menu", event.id().as_ref());
        })
        .run(tauri::generate_context!())
        .expect("the main window can be created");
}
