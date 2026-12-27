#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod airfoils;
mod calculation;
mod commands;
mod documents;
mod menu;
mod panel_break;
mod recent;
mod samples;
mod settings;
mod suggestions;
mod sweep;
mod updates;
mod wind_tunnel;
mod windows;

use tauri::path::BaseDirectory;
use tauri::{Emitter, Manager, WindowEvent};

use documents::{AirfoilFolders, Documents};
use recent::RecentModels;
use settings::SettingsStore;
use updates::Updates;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let airfoils = app.path().resolve("airfoils", BaseDirectory::Resource)?;
            let data = app.path().app_data_dir()?;
            let settings = SettingsStore::open(data.join("settings.json"), data.join("airfoils"));
            let mut documents = Documents::new(AirfoilFolders {
                shipped: airfoils,
                own: settings.airfoil_folder().to_owned(),
            })?;
            documents.set_mode(settings.settings().preferences.calculation_mode.into());
            let recent = RecentModels::open(data.join("recent.json"));
            app.manage(commands::AppState::new(documents, settings, recent));
            app.manage(Updates::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::open_samples,
            commands::create_model,
            commands::create_variant,
            commands::describe_model,
            commands::search_airfoils,
            commands::airfoil_details,
            commands::load_airfoil,
            commands::new_airfoil,
            commands::save_airfoil,
            commands::delete_airfoil,
            commands::analyze_outline,
            commands::read_airfoil_file,
            commands::export_airfoil,
            commands::import_airfoils,
            commands::compute_polars,
            commands::reload_models,
            commands::about,
            commands::open_files,
            commands::recent_models,
            commands::open_recent,
            commands::find_airfoils,
            commands::save_model,
            commands::close_model,
            commands::design_model,
            commands::airfoil_outline,
            commands::insert_panel_break,
            commands::set_menu,
            commands::settings,
            commands::change_preferences,
            commands::choose_folder,
            commands::reset_folder,
            commands::show_airfoil_folder,
            commands::show_window,
            commands::show_help,
            commands::follow_in_help,
            commands::help_target,
            commands::open_link,
            commands::automatic_update,
            commands::find_update,
            commands::skip_update,
            commands::download_update,
            commands::install_update,
            commands::set_automatic_updates
        ])
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            // All this fails only while a window closes.
            if let Some(window) = windows::focused(app) {
                if id == "close" {
                    let _ = window.close();
                    return;
                }
                // Everything else is about the main window, and it may ask something.
                if let Some(main) = app.get_webview_window(windows::MAIN) {
                    let _ = main.set_focus();
                }
            }
            let _ = app.emit_to(windows::MAIN, "menu", id);
        })
        .on_window_event(|window, event| {
            // The small windows alone would keep the app alive.
            if window.label() == windows::MAIN && matches!(event, WindowEvent::Destroyed) {
                window.app_handle().exit(0);
            }
        })
        .run(tauri::generate_context!())
        .expect("the main window can be created");
}
