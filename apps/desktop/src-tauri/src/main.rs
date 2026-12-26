#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod calculation;
mod menu;
mod panel_break;
mod samples;

use calculation::{Calculator, DesignResult, Problem};
use liftoff_adapters::liftoff_file::{Section, Variant};
use samples::SampleModel;
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
fn sample_models() -> Vec<SampleModel> {
    samples::models()
}

#[tauri::command]
fn design_model(variant: Variant, calculator: State<Calculator>) -> Result<DesignResult, Problem> {
    calculator.design_model(&variant)
}

#[tauri::command]
fn insert_panel_break(sections: Vec<Section>, position_mm: f64) -> Option<Vec<Section>> {
    panel_break::insert(sections, position_mm)
}

#[tauri::command]
fn set_menu(app: AppHandle, labels: menu::Labels) -> Result<(), String> {
    menu::build(&app, &labels)
        .and_then(|menu| app.set_menu(menu))
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn main() {
    tauri::Builder::default()
        .manage(Calculator::new(&samples::airfoils()))
        .invoke_handler(tauri::generate_handler![
            sample_models,
            design_model,
            insert_panel_break,
            set_menu
        ])
        .on_menu_event(|app, event| {
            // Fails only while the window closes.
            let _ = app.emit("menu", event.id().as_ref());
        })
        .run(tauri::generate_context!())
        .expect("the main window can be created");
}
