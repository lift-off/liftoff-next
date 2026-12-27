//! The small windows next to the main one.

use serde::Deserialize;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry};

pub const MAIN: &str = "main";

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SmallWindow {
    About,
    Settings,
}

impl SmallWindow {
    const ALL: [Self; 2] = [Self::About, Self::Settings];

    /// Also the name in `capabilities/small-windows.json`.
    fn label(self) -> &'static str {
        match self {
            Self::About => "about",
            Self::Settings => "settings",
        }
    }

    fn size(self) -> (f64, f64) {
        match self {
            Self::About => (440.0, 750.0),
            Self::Settings => (560.0, 460.0),
        }
    }
}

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
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .center()
        .visible(false);
    #[cfg(target_os = "macos")]
    let builder = builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true);
    // On macOS the menu belongs to the app, elsewhere to the window.
    #[cfg(not(target_os = "macos"))]
    let builder = builder.menu(tauri::menu::Menu::new(app)?);
    builder.build().map(|_| ())
}

/// The small window that the user works in.
pub fn focused(app: &AppHandle) -> Option<WebviewWindow<Wry>> {
    let mut windows = SmallWindow::ALL
        .iter()
        .filter_map(|window| app.get_webview_window(window.label()));
    windows.find(|window| window.is_focused().unwrap_or(false))
}
