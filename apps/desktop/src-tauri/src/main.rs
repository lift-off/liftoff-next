#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assistants;
mod commands;
mod documents;
mod menu;
mod old_liftoff;
mod own_models;
mod recent;
mod settings;
mod trash_can;
mod updates;
mod windows;

use std::path::PathBuf;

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
            // Some Linux systems have no folder for documents.
            let documents = app
                .path()
                .document_dir()
                .or_else(|_| app.path().home_dir())?;
            let models = documents.join("Liftoff");
            let settings =
                SettingsStore::open(data.join("settings.json"), data.join("airfoils"), models)
                    .with_mobile_folder_in(&app.path().home_dir()?);
            let mut documents = Documents::new(AirfoilFolders {
                shipped: airfoils,
                own: settings.airfoil_folder().to_owned(),
            })?;
            documents.set_default_mode(settings.settings().preferences.calculation_mode.into());
            let recent = RecentModels::open(data.join("recent.json"));
            let state = commands::AppState::new(documents, settings, recent);
            // Windows and Linux name a double-clicked file here. macOS sends an event.
            state.request(
                std::env::args_os()
                    .skip(1)
                    .map(PathBuf::from)
                    .filter(|p| p.is_file()),
            );
            app.manage(state);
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
            commands::read_outside_changes,
            commands::about,
            commands::open_files,
            commands::open_requested,
            commands::find_old_liftoff,
            commands::choose_old_liftoff,
            commands::find_old_airfoils,
            commands::copy_old_liftoff,
            commands::end_welcome,
            commands::own_models,
            commands::open_own_model,
            commands::find_airfoils,
            commands::save_model,
            commands::close_model,
            commands::copy_model,
            commands::delete_model,
            commands::delete_own_model,
            commands::undo_delete,
            commands::show_model_file,
            commands::import_from_wing_designer,
            commands::export_to_wing_designer,
            commands::save_plan,
            commands::design_model,
            commands::test_flight,
            commands::airfoil_outline,
            commands::insert_panel_break,
            commands::set_menu,
            commands::settings,
            commands::change_preferences,
            commands::choose_folder,
            commands::reset_folder,
            commands::share_with_mobile,
            commands::show_airfoil_folder,
            commands::assistants,
            commands::connect_assistant,
            commands::disconnect_assistant,
            commands::install_skill,
            commands::remove_skill,
            commands::should_offer_skill,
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
        .build(tauri::generate_context!())
        .expect("the main window can be created")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = _event {
                let paths = urls.iter().filter_map(|url| url.to_file_path().ok());
                _app.state::<commands::AppState>().request(paths);
                // The UI also asks when it starts, so it misses nothing.
                let _ = _app.emit_to(windows::MAIN, "open-requested", ());
            }
        });
}
