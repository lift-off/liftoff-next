#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod airfoils;
mod calculation;
mod commands;
mod documents;
mod menu;
mod panel_break;
mod samples;
mod sweep;
mod wind_tunnel;

use tauri::path::BaseDirectory;
use tauri::{Emitter, Manager};

use documents::{AirfoilFolders, Documents};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let airfoils = app.path().resolve("airfoils", BaseDirectory::Resource)?;
            let own = app.path().app_data_dir()?.join("airfoils");
            let documents = Documents::new(AirfoilFolders {
                shipped: airfoils,
                own,
            })?;
            app.manage(commands::AppState::new(documents));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::open_samples,
            commands::search_airfoils,
            commands::airfoil_details,
            commands::import_airfoils,
            commands::compute_polars,
            commands::reload_models,
            commands::notices,
            commands::open_files,
            commands::find_airfoils,
            commands::save_model,
            commands::close_model,
            commands::design_model,
            commands::airfoil_outline,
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
