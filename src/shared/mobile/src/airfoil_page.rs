//! Answers the airfoil page, which the apps share with the desktop app. The names of the questions
//! and their values are those of the commands in the desktop app.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use liftoff_adapters::airfoil_library::{
    ImportFailure, export_airfoil, import_files, import_folder, read_airfoil_file,
};
use liftoff_adapters::legacy::ImportError;
use liftoff_adapters::liftoff_file::{Airfoil, CalculationMode, Variant};
use liftoff_core::units::Millimeters;
use liftoff_use_cases::airfoil_page::{self, AirfoilImport, ThicknessRange};
use liftoff_use_cases::model_files::airfoil_names;
use liftoff_use_cases::wind_tunnel;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::airfoils::Airfoils;
use crate::model::OpenModel;

#[derive(Deserialize)]
#[serde(
    tag = "command",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
enum Question {
    SearchAirfoils {
        text: String,
        thickness: ThicknessRange,
    },
    AirfoilDetails {
        name: String,
        chord_mm: f64,
    },
    LoadAirfoil {
        name: String,
    },
    NewAirfoil,
    SaveAirfoil {
        name: String,
        airfoil: Airfoil,
        is_new: bool,
    },
    DeleteAirfoil {
        name: String,
    },
    UndoDelete,
    AnalyzeOutline {
        coordinates: Vec<[f64; 2]>,
    },
    ComputePolars {
        name: String,
    },
    ReadAirfoilFile {
        paths: Vec<PathBuf>,
    },
    /// Files, or folders with files.
    ImportAirfoils {
        paths: Vec<PathBuf>,
    },
}

/// The names are those of `FileProblem` in the desktop app.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum PageProblem {
    Inaccessible,
    Unreadable,
    NoWing,
    Invalid,
    NameTaken,
}

impl From<std::io::Error> for PageProblem {
    fn from(_: std::io::Error) -> Self {
        Self::Inaccessible
    }
}

impl From<ImportFailure> for PageProblem {
    fn from(failure: ImportFailure) -> Self {
        match failure {
            ImportFailure::Io(_) => Self::Inaccessible,
            ImportFailure::Import(_) => Self::Unreadable,
            ImportFailure::Write(_) => Self::Invalid,
        }
    }
}

impl From<ImportError> for PageProblem {
    fn from(error: ImportError) -> Self {
        match error {
            ImportError::NoUsableVariant => Self::NoWing,
            _ => Self::Unreadable,
        }
    }
}

/// The JSON for a page.
pub(crate) fn page_answer(answer: Result<Value, PageProblem>) -> String {
    let json = match answer {
        Ok(value) => json!({ "value": value }),
        Err(problem) => json!({ "problem": problem }),
    };
    json.to_string()
}

#[derive(uniffi::Record)]
pub struct PageAnswer {
    /// `{ "value": … }` or `{ "problem": … }` for the page.
    pub json: String,
    /// The model with the changed airfoil, if the answer changed one that it uses.
    pub model: Option<Arc<OpenModel>>,
}

#[uniffi::export]
impl OpenModel {
    /// Answers a question of the airfoil page. `variants` are the current ones. The airfoil
    /// analysis takes about a second, so call this in the background.
    pub fn answer_airfoil_page(
        &self,
        question: &str,
        variants: Vec<Variant>,
        mode: CalculationMode,
    ) -> PageAnswer {
        let page = Page {
            model: self,
            airfoils: self.airfoils(),
            variants: &variants,
            mode,
        };
        let answer = serde_json::from_str(question)
            .map_err(|_| PageProblem::Unreadable)
            .and_then(|question| page.answer(question));
        let (value, model) = answer.map_or_else(|p| (Err(p), None), |(v, model)| (Ok(v), model));
        PageAnswer {
            json: page_answer(value),
            model,
        }
    }

    /// The outline as a `.dat` or `.koo` file for other programs.
    pub fn airfoil_file(&self, name: &str, extension: &str) -> Option<Vec<u8>> {
        let path = Path::new("airfoil").with_extension(extension);
        Some(export_airfoil(&path, name, &self.airfoil(name)?))
    }
}

#[uniffi::export]
impl Airfoils {
    /// Answers a question of the airfoil page without a model. See
    /// [`OpenModel::answer_airfoil_page`].
    pub fn answer_page(self: Arc<Self>, question: &str, mode: CalculationMode) -> String {
        let nothing = OpenModel::without_airfoils(self);
        nothing.answer_airfoil_page(question, Vec::new(), mode).json
    }

    /// The outline as a `.dat` or `.koo` file for other programs.
    pub fn file(self: Arc<Self>, name: &str, extension: &str) -> Option<Vec<u8>> {
        OpenModel::without_airfoils(self).airfoil_file(name, extension)
    }
}

type Answer = Result<(Value, Option<Arc<OpenModel>>), PageProblem>;

struct Page<'a> {
    model: &'a OpenModel,
    airfoils: &'a Airfoils,
    variants: &'a [Variant],
    mode: CalculationMode,
}

impl Page<'_> {
    fn answer(&self, question: Question) -> Answer {
        let value = match question {
            Question::SearchAirfoils { text, thickness } => json!(self.search(&text, thickness)),
            Question::AirfoilDetails { name, chord_mm } => {
                let details = self.airfoil(&name).map(|airfoil| {
                    let (chord, is_own) = (Millimeters(chord_mm), self.airfoils.is_own(&name));
                    airfoil_page::details(&name, &airfoil, chord, self.mode.into(), is_own)
                });
                json!(details)
            }
            Question::LoadAirfoil { name } => json!(self.airfoil(&name)),
            Question::NewAirfoil => json!(airfoil_page::new_airfoil()),
            Question::SaveAirfoil {
                name,
                airfoil,
                is_new,
            } => return self.save(&name, airfoil, is_new),
            Question::DeleteAirfoil { name } => {
                let used = self.model.airfoil(&name).filter(|_| self.uses(&name));
                self.airfoils.delete(&name)?;
                // The model keeps a copy.
                let model = used.map(|airfoil| self.model.with_airfoil(&name, airfoil));
                return Ok((json!(true), model));
            }
            Question::UndoDelete => {
                let deleted = self.airfoils.last_deleted();
                let (name, airfoil) = deleted.ok_or(PageProblem::Inaccessible)?;
                if self.airfoils.is_own(&name) {
                    return Err(PageProblem::NameTaken);
                }
                self.airfoils.save(&name, airfoil)?;
                Value::Null
            }
            Question::AnalyzeOutline { coordinates } => json!(wind_tunnel::polars(&coordinates)),
            Question::ComputePolars { name } => return self.compute_polars(&name),
            Question::ReadAirfoilFile { paths } => {
                let path = paths.first().ok_or(PageProblem::Inaccessible)?;
                json!(read_airfoil_file(path)?)
            }
            Question::ImportAirfoils { paths } => json!(self.import(&paths)?),
        };
        Ok((value, None))
    }

    /// A deleted airfoil only stays for a model that uses it.
    fn airfoil(&self, name: &str) -> Option<Airfoil> {
        let is_there = self.model.has_airfoil(name) || self.uses(name);
        self.model.airfoil(name).filter(|_| is_there)
    }

    fn uses(&self, name: &str) -> bool {
        airfoil_names(self.variants).contains(name)
    }

    fn search(&self, text: &str, thickness: ThicknessRange) -> airfoil_page::AirfoilSearch {
        let mut in_model: BTreeMap<_, _> = self.model.own_airfoils().clone();
        for name in airfoil_names(self.variants) {
            if let Some(airfoil) = self.model.airfoil(&name) {
                in_model.insert(name, airfoil);
            }
        }
        let library = self.airfoils.library();
        let own_folder = &self.airfoils.own_folder();
        airfoil_page::search(&in_model, &library, own_folder, text, thickness)
    }

    /// The value tells whether the model has the airfoil and so changed too.
    fn save(&self, name: &str, airfoil: Airfoil, is_new: bool) -> Answer {
        let own_folder = &self.airfoils.own_folder();
        if is_new && !self.airfoils.library().is_free(own_folder, name) {
            return Err(PageProblem::NameTaken);
        }
        let before = self.model.airfoil(name);
        let airfoil = airfoil_page::with_checked_outline(airfoil, before.as_ref());
        self.airfoils.save(name, airfoil.clone())?;
        let is_in_model = self.model.own_airfoils().contains_key(name);
        let model =
            (is_in_model || self.uses(name)).then(|| self.model.with_airfoil(name, airfoil));
        Ok((json!(is_in_model), model))
    }

    /// The value is false without a useful result.
    fn compute_polars(&self, name: &str) -> Answer {
        let Some(mut airfoil) = self.model.airfoil(name) else {
            return Ok((json!(false), None));
        };
        if !airfoil.polars.is_empty() {
            return Ok((json!(true), None));
        }
        airfoil.polars = wind_tunnel::polars(&airfoil.coordinates);
        if airfoil.polars.is_empty() {
            return Ok((json!(false), None));
        }
        if let Ok(mut in_library) = self.airfoils.library().load(name)
            && in_library.polars.is_empty()
        {
            in_library.polars.clone_from(&airfoil.polars);
            self.airfoils.save(name, in_library)?;
        }
        let is_in_model = self.model.own_airfoils().contains_key(name) || self.uses(name);
        let model = is_in_model.then(|| self.model.with_airfoil(name, airfoil));
        Ok((json!(true), model))
    }

    fn import(&self, paths: &[PathBuf]) -> Result<AirfoilImport, PageProblem> {
        let own_folder = &self.airfoils.own_folder();
        let library = self.airfoils.library();
        let report = match paths {
            [folder] if folder.is_dir() => import_folder(folder, &library, own_folder)?,
            files => import_files(files, &library, own_folder)?,
        };
        self.airfoils.reload()?;
        Ok(report.into())
    }
}
