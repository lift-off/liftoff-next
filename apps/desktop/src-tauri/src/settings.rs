//! The settings of the user and the file that keeps them.

use std::path::{Path, PathBuf};
use std::{fs, io};

use liftoff_adapters::liftoff_file::CalculationMode;
use liftoff_use_cases::model_files::write_file;
use serde::{Deserialize, Serialize};

use crate::updates::UpdateSettings;

/// Liftoff makes this folder in the one that the user chooses. So it never searches a large folder
/// for airfoils, and the same choice on two devices gives the same folder.
const AIRFOIL_FOLDER_NAME: &str = "Liftoff airfoils";

/// Below the home folder of a Mac. macOS makes this name from the container
/// `iCloud.ch.idev.liftoff.mobile`.
const MOBILE_FOLDER: &str = "Library/Mobile Documents/iCloud~ch~idev~liftoff~mobile/Documents";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    #[serde(flatten)]
    pub preferences: Preferences,
    /// Where the file dialogs start. `None` means: the folder that the system suggests.
    pub model_folder: Option<PathBuf>,
    /// Airfoils that the user imported. `None` means: in the data folder of the app.
    pub airfoil_folder: Option<PathBuf>,
    pub updates: UpdateSettings,
    /// The last skill for assistants that Liftoff offered as an update.
    pub offered_skill: Option<String>,
    /// The user has left the welcome page.
    pub is_welcomed: bool,
}

/// What the UI can change without a dialog.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferences {
    /// `None` means: like the system.
    pub language: Option<Language>,
    /// `None` means: like the system.
    pub theme: Option<Theme>,
    pub calculation_mode: CalculationMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    De,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    Paper,
    Blueprint,
}

pub struct SettingsStore {
    path: PathBuf,
    default_airfoil_folder: PathBuf,
    default_model_folder: PathBuf,
    mobile_folder: Option<PathBuf>,
    settings: Settings,
}

impl SettingsStore {
    /// Starts with the default settings if there is no readable file.
    pub fn open(
        path: PathBuf,
        default_airfoil_folder: PathBuf,
        default_model_folder: PathBuf,
    ) -> Self {
        let content = fs::read(&path).unwrap_or_default();
        Self {
            settings: serde_json::from_slice(&content).unwrap_or_default(),
            path,
            default_airfoil_folder,
            default_model_folder,
            mobile_folder: None,
        }
    }

    /// `home` is the home folder of the user.
    pub fn with_mobile_folder_in(self, home: &Path) -> Self {
        Self {
            mobile_folder: Some(home.join(MOBILE_FOLDER)),
            ..self
        }
    }

    /// The folder of the app for iPhone and iPad in iCloud Drive. It is there as soon as the app
    /// has used it.
    pub fn mobile_folder(&self) -> Option<&Path> {
        self.mobile_folder.as_deref().filter(|f| f.is_dir())
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn default_airfoil_folder(&self) -> &Path {
        &self.default_airfoil_folder
    }

    pub fn airfoil_folder(&self) -> &Path {
        let chosen = self.settings.airfoil_folder.as_deref();
        chosen.unwrap_or(&self.default_airfoil_folder)
    }

    /// Where models go without a dialog.
    pub fn model_folder(&self) -> &Path {
        let chosen = self.settings.model_folder.as_deref();
        chosen.unwrap_or(&self.default_model_folder)
    }

    pub fn change(&mut self, settings: Settings) -> io::Result<()> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        write_file(&self.path, &serde_json::to_vec_pretty(&settings)?)?;
        self.settings = settings;
        Ok(())
    }
}

/// Where the airfoils go if the user chooses `folder`.
pub fn airfoil_folder_in(folder: &Path) -> PathBuf {
    if folder.ends_with(AIRFOIL_FOLDER_NAME) {
        folder.to_owned()
    } else {
        folder.join(AIRFOIL_FOLDER_NAME)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::tests::TestFolder;

    #[test]
    fn changed_settings_are_there_after_a_restart() {
        let folder = TestFolder::new();
        let path = folder.file("new/settings.json");
        let open = || SettingsStore::open(path.clone(), "own".into(), "Liftoff".into());
        let mut store = open();
        assert_eq!(*store.settings(), Settings::default());
        assert_eq!(store.airfoil_folder(), Path::new("own"));
        assert_eq!(store.model_folder(), Path::new("Liftoff"));

        let settings = Settings {
            preferences: Preferences {
                language: Some(Language::En),
                theme: Some(Theme::Blueprint),
                calculation_mode: CalculationMode::Classic,
            },
            model_folder: Some(PathBuf::from("models")),
            airfoil_folder: Some(PathBuf::from("airfoils")),
            updates: UpdateSettings {
                automatic: false,
                skipped_version: Some("0.2.0".to_owned()),
            },
            offered_skill: Some("1".to_owned()),
            is_welcomed: true,
        };
        store.change(settings.clone()).unwrap();
        store.change(settings.clone()).unwrap();
        assert_eq!(*open().settings(), settings);
        assert_eq!(open().airfoil_folder(), Path::new("airfoils"));
        assert_eq!(open().model_folder(), Path::new("models"));
    }

    #[test]
    fn a_damaged_file_gives_the_default_settings() {
        let folder = TestFolder::new();
        let path = folder.file("settings.json");
        fs::write(&path, "{ no settings").unwrap();
        let store = SettingsStore::open(path, PathBuf::new(), PathBuf::new());
        assert_eq!(*store.settings(), Settings::default());
    }

    #[test]
    fn the_time_of_the_last_check_in_an_older_file_does_no_harm() {
        let folder = TestFolder::new();
        let path = folder.file("settings.json");
        let old = r#"{ "updates": { "automatic": false, "lastCheckUnixS": 1800000000, "skippedVersion": "0.9.1" } }"#;
        fs::write(&path, old).unwrap();
        let store = SettingsStore::open(path, PathBuf::new(), PathBuf::new());
        assert!(!store.settings().updates.automatic);
        assert!(store.settings().updates.is_skipped("0.9.1"));
    }

    #[test]
    fn a_file_from_before_the_updates_keeps_its_settings() {
        let folder = TestFolder::new();
        let path = folder.file("settings.json");
        let old = r#"{ "language": "en", "theme": null, "calculationMode": "classic",
            "modelFolder": "models", "airfoilFolder": null }"#;
        fs::write(&path, old).unwrap();
        let store = SettingsStore::open(path, PathBuf::new(), PathBuf::new());
        let settings = store.settings();
        assert_eq!(settings.preferences.language, Some(Language::En));
        assert_eq!(settings.model_folder, Some(PathBuf::from("models")));
        assert_eq!(settings.updates, UpdateSettings::default());
    }

    #[test]
    fn the_folder_of_the_mobile_app_counts_only_if_it_is_there() {
        let home = TestFolder::new();
        let store = SettingsStore::open(PathBuf::new(), PathBuf::new(), PathBuf::new())
            .with_mobile_folder_in(&home.file(""));
        assert_eq!(store.mobile_folder(), None);
        let folder = home.file(MOBILE_FOLDER);
        fs::create_dir_all(&folder).unwrap();
        assert_eq!(store.mobile_folder(), Some(folder.as_path()));
    }

    #[test]
    fn choosing_the_airfoil_folder_again_changes_nothing() {
        let folder = airfoil_folder_in(Path::new("cloud"));
        assert_eq!(folder, Path::new("cloud").join(AIRFOIL_FOLDER_NAME));
        assert_eq!(airfoil_folder_in(&folder), folder);
    }
}
