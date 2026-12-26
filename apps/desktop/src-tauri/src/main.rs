#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod airfoils;
mod calculation;
mod commands;
mod documents;
mod menu;
mod panel_break;
mod samples;
mod sweep;

use liftoff_adapters::airfoil_library::AirfoilLibrary;
use tauri::path::BaseDirectory;
use tauri::{Emitter, Manager};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let airfoils = app.path().resolve("airfoils", BaseDirectory::Resource)?;
            let library = AirfoilLibrary::open(&[&airfoils])?;
            app.manage(commands::AppState::new(library));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::open_samples,
            commands::search_airfoils,
            commands::airfoil_details,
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
