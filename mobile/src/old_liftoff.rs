//! Copies models and airfoils of the old Liftoff, as asked by the welcome page, which the apps
//! share with the desktop app. The names of the questions are those of its commands.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use liftoff_adapters::airfoil_library::{Renamed, own_airfoils};
use liftoff_adapters::liftoff_file::{self, CalculationMode, LiftoffFile, ModelFile};
use liftoff_use_cases::model_files::{
    add_used_library_airfoils, file_name, free_place, read_old_model, rename_airfoils, write_file,
};
use liftoff_use_cases::old_liftoff::{OldLiftoff, OwnAirfoilView, files_in};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::airfoil_page::{PageProblem, page_answer};
use crate::airfoils::Airfoils;

#[derive(Deserialize)]
#[serde(
    tag = "command",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
enum Question {
    ChooseOldLiftoff {
        /// The chosen folder.
        paths: Vec<PathBuf>,
    },
    FindOldAirfoils {
        own_version: String,
    },
    CopyOldLiftoff {
        models: Vec<usize>,
        with_airfoils: bool,
        own_version: String,
    },
    SetModeOfCopies {
        /// `None` means: as in the settings of the app.
        mode: Option<CalculationMode>,
    },
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct CopiedFiles {
    failed: Vec<FailedFile>,
    /// Positions of the models that could not be copied.
    failed_models: Vec<usize>,
    /// Names in the library.
    airfoils: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FailedFile {
    file_name: String,
    problem: PageProblem,
}

impl FailedFile {
    fn new(path: &Path, problem: PageProblem) -> Self {
        Self {
            file_name: file_name(path),
            problem,
        }
    }
}

/// One import of files from the old Liftoff.
#[derive(uniffi::Object)]
pub struct OldLiftoffImport {
    airfoils: Arc<Airfoils>,
    /// For the copied models.
    target: PathBuf,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    old: OldLiftoff,
    copies: Vec<PathBuf>,
}

#[uniffi::export]
impl OldLiftoffImport {
    #[uniffi::constructor]
    pub fn new(airfoils: Arc<Airfoils>, target_folder: String) -> Arc<Self> {
        Arc::new(Self {
            airfoils,
            target: target_folder.into(),
            state: Mutex::default(),
        })
    }

    /// Answers a question of the welcome page with `{ "value": … }` or `{ "problem": … }`. Reads
    /// many files, so call this in the background.
    pub fn answer(&self, question: &str) -> String {
        let answer = serde_json::from_str(question)
            .map_err(|_| PageProblem::Unreadable)
            .and_then(|question| self.value(question));
        page_answer(answer)
    }
}

impl OldLiftoffImport {
    fn value(&self, question: Question) -> Result<Value, PageProblem> {
        // A later question starts again after a panic.
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let library = self.airfoils.library();
        Ok(match question {
            Question::ChooseOldLiftoff { paths } => {
                let folder = paths.first().ok_or(PageProblem::Inaccessible)?;
                let (old, view) = OldLiftoff::read(files_in(folder), &library, &self.target);
                state.old = old;
                json!(view)
            }
            Question::FindOldAirfoils { own_version } => {
                let own = own_airfoils(&state.old.airfoil_files(), &library, &own_version);
                let view: Vec<_> = own.iter().map(OwnAirfoilView::from).collect();
                state.old.set_own_airfoils(own);
                json!(view)
            }
            Question::CopyOldLiftoff {
                models,
                with_airfoils,
                own_version,
            } => {
                let mut copied = CopiedFiles::default();
                let mut renamed = Vec::new();
                if with_airfoils {
                    let own = state.old.own_airfoils();
                    let report = self.airfoils.import_own(own, &own_version)?;
                    renamed = report.renamed;
                    copied.airfoils = report.imported;
                    let failed = report.failed.iter();
                    let failed =
                        failed.map(|(path, _)| FailedFile::new(path, PageProblem::Unreadable));
                    copied.failed.extend(failed);
                }
                let mut copies = Vec::new();
                for index in models {
                    let Some(path) = state.old.model(index) else {
                        continue;
                    };
                    match self.copy(path, &state.old, &renamed) {
                        Ok(copy) => copies.push(copy),
                        Err(problem) => {
                            copied.failed.push(FailedFile::new(path, problem));
                            copied.failed_models.push(index);
                        }
                    }
                }
                state.copies = copies;
                json!(copied)
            }
            Question::SetModeOfCopies { mode } => {
                for copy in &state.copies {
                    set_mode(copy, mode)?;
                }
                Value::Null
            }
        })
    }

    fn copy(
        &self,
        path: &Path,
        old: &OldLiftoff,
        renamed: &[Renamed],
    ) -> Result<PathBuf, PageProblem> {
        let library = self.airfoils.library();
        let imported = read_old_model(path, &fs::read(path)?, old.airfoils(), &library);
        let mut file = imported.map_err(PageProblem::from)?.file;
        rename_airfoils(&mut file, renamed);
        add_used_library_airfoils(&mut file, &library);
        fs::create_dir_all(&self.target)?;
        let place = free_place(&self.target, &file.name);
        write(&place, &file)?;
        Ok(place)
    }
}

fn set_mode(path: &Path, mode: Option<CalculationMode>) -> Result<(), PageProblem> {
    let Ok(LiftoffFile::Model(mut file)) = liftoff_file::read(&fs::read(path)?) else {
        return Err(PageProblem::Unreadable);
    };
    if file.calculation_mode == mode {
        return Ok(());
    }
    file.calculation_mode = mode;
    write(path, &file)
}

fn write(path: &Path, file: &ModelFile) -> Result<(), PageProblem> {
    let content = liftoff_file::write_model(file).map_err(|_| PageProblem::Invalid)?;
    Ok(write_file(path, content.as_bytes())?)
}
