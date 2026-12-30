//! Updates of the app from GitHub Releases.

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

use crate::windows;

/// Without any answer. A slow download may take longer.
const NETWORK_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UpdateSettings {
    pub automatic: bool,
    pub skipped_version: Option<String>,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self {
            automatic: true,
            skipped_version: None,
        }
    }
}

impl UpdateSettings {
    pub fn is_skipped(&self, version: &str) -> bool {
        self.skipped_version.as_deref() == Some(version)
    }
}

/// The update that the last check found.
#[derive(Default)]
pub struct Updates(Mutex<Option<Found>>);

#[derive(Clone)]
struct Found {
    update: Update,
    /// Downloaded and verified.
    package: Option<Arc<Vec<u8>>>,
}

impl Updates {
    fn found(&self) -> MutexGuard<'_, Option<Found>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailableUpdate {
    pub version: String,
    current_version: String,
    changes: Changes,
}

/// Markdown. Our own addition to the file `latest.json` of the updater plugin.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Changes {
    de: String,
    en: String,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum UpdateProblem {
    /// Started from a build folder.
    NotInstalled,
    Unreachable,
    /// The signature or the signed version is wrong.
    Untrusted,
    /// The installation failed halfway. The present version is now at `path`.
    AppMoved {
        path: String,
    },
    Failed {
        details: String,
    },
}

impl From<Error> for UpdateProblem {
    fn from(error: Error) -> Self {
        match error {
            Error::ReleaseNotFound | Error::Reqwest(_) | Error::Network(_) => Self::Unreachable,
            Error::Minisign(_)
            | Error::Base64(_)
            | Error::SignatureUtf8(_)
            | Error::MissingSignedVersion
            | Error::SignedVersionMismatch { .. } => Self::Untrusted,
            Error::PreviousAppNotRestored(path) => Self::AppMoved {
                path: path.display().to_string(),
            },
            other => Self::Failed {
                details: other.to_string(),
            },
        }
    }
}

/// Tauri takes every program on macOS for an installed one. The updater would then replace the
/// folder that the program is in.
pub fn is_installed() -> bool {
    if cfg!(target_os = "macos") {
        std::env::current_exe().is_ok_and(|program| app_bundle(&program).is_some())
    } else {
        tauri::utils::platform::bundle_type().is_some()
    }
}

fn app_bundle(program: &Path) -> Option<&Path> {
    let folder = program
        .parent()
        .filter(|folder| folder.ends_with("Contents/MacOS"))?;
    folder.ancestors().nth(2)
}

/// Asks GitHub for a newer version. `None` if there is none.
pub async fn find(app: &AppHandle) -> Result<Option<AvailableUpdate>, UpdateProblem> {
    if !is_installed() {
        return Err(UpdateProblem::NotInstalled);
    }
    let updater = app
        .updater_builder()
        .configure_client(|client| {
            client
                .connect_timeout(NETWORK_TIMEOUT)
                .read_timeout(NETWORK_TIMEOUT)
        })
        .build()?;
    let update = updater.check().await?;
    let available = update.as_ref().map(|update| AvailableUpdate {
        version: update.version.clone(),
        current_version: update.current_version.clone(),
        changes: changes_in(&update.raw_json),
    });
    *app.state::<Updates>().found() = update.map(|update| Found {
        update,
        package: None,
    });
    Ok(available)
}

fn changes_in(release: &serde_json::Value) -> Changes {
    Changes::deserialize(&release["changes"]).unwrap_or_default()
}

/// Downloads the update that was found and checks its signature. Sends the percentage as an
/// `update-progress` event.
pub async fn download(app: &AppHandle) -> Result<(), UpdateProblem> {
    let found = found_update(app)?;
    let mut received = 0;
    let mut shown = None;
    let on_chunk = |length: usize, total: Option<u64>| {
        received += length as u64;
        let percent = total.and_then(|total| (received * 100).checked_div(total));
        if percent != shown {
            shown = percent;
            // Fails only while the window closes.
            let _ = app.emit_to(windows::MAIN, "update-progress", percent);
        }
    };
    let package = found.update.download(on_chunk, || ()).await?;
    *app.state::<Updates>().found() = Some(Found {
        package: Some(Arc::new(package)),
        ..found
    });
    Ok(())
}

/// Installs the downloaded update and restarts the app. On Windows the installer does both, and
/// this never returns.
pub fn install(app: &AppHandle) -> Result<(), UpdateProblem> {
    let found = found_update(app)?;
    let package = found.package.ok_or_else(no_update)?;
    found.update.install(package.as_slice())?;
    restart(app);
    Ok(())
}

fn restart(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    if open_in_front().is_ok_and(|status| status.success()) {
        app.exit(0);
        return;
    }
    app.request_restart();
}

/// Tauri restarts an app on macOS with `open -g`, which leaves its window behind all others.
#[cfg(target_os = "macos")]
fn open_in_front() -> std::io::Result<std::process::ExitStatus> {
    let program = std::env::current_exe()?;
    let bundle = app_bundle(&program).ok_or(std::io::ErrorKind::NotFound)?;
    std::process::Command::new("/usr/bin/open")
        .arg("-n")
        .arg(bundle)
        .status()
}

fn found_update(app: &AppHandle) -> Result<Found, UpdateProblem> {
    app.state::<Updates>().found().clone().ok_or_else(no_update)
}

fn no_update() -> UpdateProblem {
    UpdateProblem::Failed {
        details: "no update".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_skipped_version_is_skipped() {
        let settings = UpdateSettings {
            skipped_version: Some("0.2.0".to_owned()),
            ..UpdateSettings::default()
        };
        assert!(settings.is_skipped("0.2.0"));
        assert!(!settings.is_skipped("0.2.1"));
        assert!(!UpdateSettings::default().is_skipped("0.2.0"));
    }

    #[test]
    fn a_build_folder_is_not_an_installed_app() {
        assert_eq!(
            app_bundle(Path::new(
                "/Applications/Liftoff.app/Contents/MacOS/liftoff-desktop"
            )),
            Some(Path::new("/Applications/Liftoff.app"))
        );
        assert_eq!(
            app_bundle(Path::new("/liftoff-next/target/release/liftoff-desktop")),
            None
        );
    }

    #[test]
    fn a_release_without_changes_is_fine() {
        let release = serde_json::json!({ "changes": { "de": "- Neu", "en": "- New" } });
        assert_eq!(changes_in(&release).de, "- Neu");
        assert_eq!(changes_in(&serde_json::json!({})).en, "");
    }
}
