//! The small windows next to the main one.

use serde::Deserialize;
use tauri::{
    AppHandle, Manager, PhysicalRect, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry,
};

pub const MAIN: &str = "main";

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SmallWindow {
    About,
    Settings,
    Help,
}

impl SmallWindow {
    const ALL: [Self; 3] = [Self::About, Self::Settings, Self::Help];

    /// Also the name in `capabilities/small-windows.json`.
    pub fn label(self) -> &'static str {
        match self {
            Self::About => "about",
            Self::Settings => "settings",
            Self::Help => "help",
        }
    }

    fn size(self) -> (f64, f64) {
        match self {
            Self::About => (440.0, 750.0),
            Self::Settings => (560.0, 540.0),
            Self::Help => (440.0, 720.0),
        }
    }
}

const MIN_HELP_SIZE: (f64, f64) = (340.0, 320.0);
/// Between the main window and the help.
const GAP: f64 = 8.0;

/// Opens the window or brings it to the front. It shows itself as soon as it has its content.
pub fn show(app: &AppHandle, window: SmallWindow, title: &str) -> tauri::Result<()> {
    let label = window.label();
    if let Some(open) = app.get_webview_window(label) {
        return open.set_focus();
    }
    let (width, height) = window.size();
    let page = WebviewUrl::App(format!("{label}.html").into());
    let builder = WebviewWindowBuilder::new(app, label, page)
        .title(title)
        .inner_size(width, height)
        .maximizable(false)
        .minimizable(false)
        .visible(false);
    let builder = match (window, app.get_webview_window(MAIN)) {
        // As a child it stays above the main window, so that the user can read while working.
        (SmallWindow::Help, Some(main)) => {
            let (x, y) = help_position(&main, width)?;
            builder
                .min_inner_size(MIN_HELP_SIZE.0, MIN_HELP_SIZE.1)
                .position(x, y)
                .parent(&main)?
        }
        _ => builder.resizable(false).center(),
    };
    #[cfg(target_os = "macos")]
    let builder = builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true);
    // On macOS the menu belongs to the app, elsewhere to the window.
    #[cfg(not(target_os = "macos"))]
    let builder = builder.menu(tauri::menu::Menu::new(app)?);
    builder.build().map(|_| ())
}

/// In logical pixels.
fn help_position(main: &WebviewWindow, width: f64) -> tauri::Result<(f64, f64)> {
    let scale = main.scale_factor()?;
    let position = main.outer_position()?.to_logical::<f64>(scale);
    let main_width = main.outer_size()?.to_logical::<f64>(scale).width;
    let screen = main.current_monitor()?.map(|monitor| {
        let PhysicalRect { position, size } = *monitor.work_area();
        let left = position.to_logical::<f64>(scale).x;
        (left, left + size.to_logical::<f64>(scale).width)
    });
    let x = beside(position.x, position.x + main_width, width, screen);
    Ok((x, position.y))
}

/// The left edge of a window next to another one: on the right, on the left or, without enough
/// room, at the right edge of the screen.
fn beside(left: f64, right: f64, width: f64, screen: Option<(f64, f64)>) -> f64 {
    let after = right + GAP;
    let before = left - GAP - width;
    match screen {
        Some((_, screen_right)) if after + width <= screen_right => after,
        Some((screen_left, _)) if before >= screen_left => before,
        Some((_, screen_right)) => screen_right - width,
        None => after,
    }
}

/// The small window that the user works in.
pub fn focused(app: &AppHandle) -> Option<WebviewWindow<Wry>> {
    let mut windows = SmallWindow::ALL
        .iter()
        .filter_map(|window| app.get_webview_window(window.label()));
    windows.find(|window| window.is_focused().unwrap_or(false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_help_covers_the_main_window_only_without_room_beside_it() {
        let screen = Some((0.0, 2000.0));
        assert_eq!(beside(100.0, 1380.0, 440.0, screen), 1388.0);
        assert_eq!(beside(700.0, 1980.0, 440.0, screen), 252.0);
        assert_eq!(beside(0.0, 2000.0, 440.0, screen), 1560.0);
    }
}
