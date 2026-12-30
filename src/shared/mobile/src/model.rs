use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use liftoff_adapters::full_size_plan::PlanError;
use liftoff_adapters::liftoff_file::{
    self, Airfoil, CalculationMode, LiftoffFile, ModelFile, NEWEST_FORMAT_VERSION, ReadError,
    Section, Variant, WriteError,
};
use liftoff_adapters::wing_designer::{export_wing_designer, import_wing_designer};
use liftoff_core::airfoil_characteristics::{AirfoilCharacteristics, AirfoilCharacteristicsByName};
use liftoff_core::test_flight::CoefficientTable;
use liftoff_use_cases::calculation::{DesignResult, design_model};
use liftoff_use_cases::model_files::{
    Note, OldAirfoils, add_used_library_airfoils, airfoil_names, copy_of, find_airfoil,
    missing_airfoils, read_old_model,
};
use liftoff_use_cases::plan::{PlanFormat, PlanLanguage, PlanRequest};
use liftoff_use_cases::suggestions::renew_suggestions;
use liftoff_use_cases::sweep::enter_missing_offsets;
use liftoff_use_cases::test_flight::{Settings, TestFlightResult, fly};
use liftoff_use_cases::wing_designer::{self, Surface};
use liftoff_use_cases::{panel_break, samples, solid, wind_tunnel, wing_shape};
use serde_json::json;

use crate::airfoils::{Airfoils, OutlinePoint, outline};

/// What the user can change in a model. `None` means "not entered".
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ModelInputs {
    pub name: String,
    pub description: Option<String>,
    /// `None` means: as in the settings of the app.
    pub calculation_mode: Option<CalculationMode>,
    /// At least one.
    pub variants: Vec<Variant>,
}

#[derive(Debug, uniffi::Record)]
pub struct Calculation {
    pub result: DesignResult,
    /// The variant with all suggestions and sweep offsets filled in, for drawings and
    /// as a start if the user changes the suggested tail.
    pub complete: Variant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Error)]
pub enum FileError {
    /// Not a model, or damaged.
    Unreadable,
    /// An old model without a complete wing.
    NoWing,
    /// Written by a newer Liftoff.
    NewerVersion,
    /// A value breaks a rule of the file format.
    Invalid,
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for FileError {}

/// A model file as it was read. It keeps what the app does not show, such as polars and fields of
/// other versions, and never changes. The app has the inputs.
#[derive(uniffi::Object)]
pub struct OpenModel {
    file: ModelFile,
    notes: Vec<Note>,
    airfoils: Arc<Airfoils>,
    prepared: Mutex<PreparedAirfoils>,
}

/// Preparing an airfoil takes longer than the calculation itself.
#[derive(Default)]
struct PreparedAirfoils {
    modern: AirfoilCharacteristicsByName,
    classic: AirfoilCharacteristicsByName,
    tables: BTreeMap<String, Arc<CoefficientTable>>,
}

#[uniffi::export]
impl OpenModel {
    /// Reads the content of a `.liftoff` file.
    #[uniffi::constructor]
    pub fn read(content: &[u8], airfoils: Arc<Airfoils>) -> Result<Arc<Self>, FileError> {
        match liftoff_file::read(content) {
            Ok(LiftoffFile::Model(file)) => Ok(Self::new(*file, Vec::new(), airfoils)),
            Ok(LiftoffFile::Airfoil(_)) => Err(FileError::Unreadable),
            Err(ReadError::NewerVersion(_)) => Err(FileError::NewerVersion),
            Err(_) => Err(FileError::Unreadable),
        }
    }

    /// Imports the content of a `.mdl` file of the old Liftoff as a new model.
    #[uniffi::constructor]
    pub fn import_old(
        content: &[u8],
        file_name: &str,
        airfoils: Arc<Airfoils>,
    ) -> Result<Arc<Self>, FileError> {
        let path = Path::new(file_name);
        let old = read_old_model(path, content, &OldAirfoils::default(), &airfoils.library());
        let old = old.map_err(|error| match error {
            liftoff_adapters::legacy::ImportError::NoUsableVariant => FileError::NoWing,
            _ => FileError::Unreadable,
        })?;
        Ok(Self::new(old.file, old.notes, airfoils))
    }

    /// A usual glider with only a few inputs, so that Liftoff suggests the rest.
    #[uniffi::constructor]
    pub fn new_model(name: String, airfoils: Arc<Airfoils>) -> Arc<Self> {
        Self::new(samples::new_model(name), Vec::new(), airfoils)
    }

    /// The same content as a model of its own.
    pub fn duplicate(&self) -> Arc<Self> {
        Self::new(
            copy_of(&self.file),
            self.notes.clone(),
            Arc::clone(&self.airfoils),
        )
    }

    pub fn inputs(&self) -> ModelInputs {
        ModelInputs {
            name: self.file.name.clone(),
            description: self.file.description.clone(),
            calculation_mode: self.file.calculation_mode,
            variants: self.file.variants.clone(),
        }
    }

    /// What the user should know after an import.
    pub fn notes(&self) -> Vec<Note> {
        self.notes.clone()
    }

    /// True if a newer Liftoff wrote the file. Saving it could lose data.
    pub fn is_read_only(&self) -> bool {
        self.file.format_version > NEWEST_FORMAT_VERSION
    }

    /// The content of the file with these inputs. It holds all airfoils it uses.
    pub fn write(&self, inputs: ModelInputs) -> Result<Vec<u8>, FileError> {
        let mut file = ModelFile {
            name: inputs.name,
            description: inputs.description,
            calculation_mode: inputs.calculation_mode,
            variants: inputs.variants,
            ..self.file.clone()
        };
        add_used_library_airfoils(&mut file, &self.airfoils.library());
        for name in missing_airfoils(&file, &self.airfoils.library()) {
            if let Some(airfoil) = self.airfoils.deleted(&name) {
                file.airfoils.insert(name, airfoil);
            }
        }
        let content = liftoff_file::write_model(&file).map_err(|error| match error {
            WriteError::NewerVersion(_) => FileError::NewerVersion,
            WriteError::Invalid(_) => FileError::Invalid,
        })?;
        Ok(content.into_bytes())
    }

    /// Fast enough for every move of a finger, except for the first time with an airfoil.
    pub fn calculate(&self, variant: Variant, mode: CalculationMode) -> Calculation {
        let characteristics = self.characteristics(&variant, mode);
        let result = design_model(&variant, &characteristics, mode.into());
        let mut complete = variant;
        renew_suggestions(&mut complete, &characteristics, mode.into());
        enter_missing_offsets(&mut complete);
        Calculation { result, complete }
    }

    /// The first flight with an airfoil takes longer, because its coefficients are computed.
    pub fn fly(
        &self,
        variant: Variant,
        mode: CalculationMode,
        settings: Settings,
    ) -> TestFlightResult {
        let characteristics = self.characteristics(&variant, mode);
        let tables = self.coefficient_tables(&variant);
        fly(&variant, &characteristics, &tables, mode.into(), settings)
    }

    /// Airfoils that a section names, but that neither the file nor the library has.
    pub fn missing_airfoils(&self, variants: Vec<Variant>) -> Vec<String> {
        let file = ModelFile {
            variants,
            ..self.file.clone()
        };
        let mut missing = missing_airfoils(&file, &self.airfoils.library());
        missing.retain(|name| self.airfoils.deleted(name).is_none());
        missing
    }

    /// JSON for the pages that the app shares with the desktop app: every variant with its result,
    /// and the airfoil of the wing root of the shown one.
    pub fn results_for_pages(
        &self,
        variants: Vec<Variant>,
        shown: u32,
        mode: CalculationMode,
    ) -> String {
        let root = variants
            .get(shown as usize)
            .and_then(|variant| variant.wing.sections.first()?.airfoil.as_deref());
        let outline = root.and_then(|name| Some(self.airfoil(name)?.coordinates));
        let variants: Vec<_> = variants
            .into_iter()
            .map(|variant| {
                let Calculation { result, complete } = self.calculate(variant, mode);
                json!({ "variant": complete, "result": result })
            })
            .collect();
        json!({ "variants": variants, "shown": shown, "rootOutline": outline }).to_string()
    }

    /// A PDF or DXF file with the right half in full size. The ribs get smaller by the sheeting.
    pub fn full_size_plan(
        &self,
        variant: Variant,
        format: PlanFormat,
        sheeting_mm: f64,
        language: PlanLanguage,
        model_name: String,
    ) -> Result<Vec<u8>, PlanError> {
        let request = PlanRequest {
            format,
            sheeting_mm,
            language,
            model_name,
        };
        request.content(variant, |name| Some(self.airfoil(name)?.coordinates))
    }

    /// Takes the shape from a file of the Wing Designer.
    pub fn import_shape(
        &self,
        mut variant: Variant,
        surface: Surface,
        content: &[u8],
    ) -> Result<ImportedShape, FileError> {
        let sections = import_wing_designer(content).map_err(|_| FileError::Unreadable)?;
        let is_known = |name: &str| self.airfoil(name).is_some();
        let unknown_airfoils = wing_designer::replace(&mut variant, surface, sections, is_known);
        Ok(ImportedShape {
            variant,
            unknown_airfoils,
        })
    }

    /// From the model or, if the model does not have the airfoil, from the library.
    pub fn airfoil_outline(&self, name: &str) -> Option<Vec<OutlinePoint>> {
        Some(outline(&self.airfoil(name)?))
    }

    pub fn airfoil_thickness_percent(&self, name: &str) -> Option<f64> {
        let thickness = self.airfoil(name)?.to_domain().thickness_percent();
        thickness.map(|percent| percent.0)
    }
}

#[derive(Debug, uniffi::Record)]
pub struct ImportedShape {
    pub variant: Variant,
    /// Not taken over.
    pub unknown_airfoils: Vec<String>,
}

/// A file for the Wing Designer. `None` without an entered tail.
#[uniffi::export]
pub fn exported_shape(variant: &Variant, surface: Surface) -> Option<Vec<u8>> {
    let sections = wing_designer::sections(variant, surface)?;
    Some(export_wing_designer(&variant.name, sections))
}

/// The shape of the whole model. Fuselage, vertical tail and dihedral are assumed.
#[derive(Debug, uniffi::Record)]
pub struct Solid {
    /// Closed parts.
    pub parts: Vec<SolidPart>,
    pub nose_mm: f64,
    pub end_mm: f64,
}

#[derive(Debug, uniffi::Record)]
pub struct SolidPart {
    pub faces: Vec<SolidFace>,
}

/// The corners run around the face so that the normal by Newell's method points out.
#[derive(Debug, uniffi::Record)]
pub struct SolidFace {
    pub corners: Vec<Corner>,
    pub is_canopy: bool,
}

/// From the leading edge of the wing root.
#[derive(Debug, uniffi::Record)]
pub struct Corner {
    pub right_mm: f64,
    pub back_mm: f64,
    pub up_mm: f64,
}

#[uniffi::export]
pub fn solid_of(variant: &Variant) -> Solid {
    let solid = solid::solid(variant);
    let corner = |[right_mm, back_mm, up_mm]: solid::Vector| Corner {
        right_mm,
        back_mm,
        up_mm,
    };
    let face = |face: solid::Face| SolidFace {
        corners: face.corners.into_iter().map(corner).collect(),
        is_canopy: face.is_canopy,
    };
    let part = |faces: Vec<solid::Face>| SolidPart {
        faces: faces.into_iter().map(face).collect(),
    };
    Solid {
        parts: solid.parts.into_iter().map(part).collect(),
        nose_mm: solid.nose_mm,
        end_mm: solid.end_mm,
    }
}

/// The samples as new models.
#[uniffi::export]
pub fn sample_models(airfoils: Arc<Airfoils>) -> Vec<Arc<OpenModel>> {
    let files = samples::files().into_iter();
    files
        .map(|file| OpenModel::new(file, Vec::new(), Arc::clone(&airfoils)))
        .collect()
}

#[uniffi::export]
pub fn wingspan_mm(variant: &Variant) -> f64 {
    wing_shape::wingspan_mm(variant)
}

/// The whole wing grows or shrinks and keeps its shape.
#[uniffi::export]
pub fn with_wingspan(variant: Variant, wingspan_mm: f64) -> Variant {
    wing_shape::with_wingspan(variant, wingspan_mm)
}

/// Only the chords change, and with them the sweep.
#[uniffi::export]
pub fn with_aspect_ratio(variant: Variant, aspect_ratio: f64) -> Variant {
    wing_shape::with_aspect_ratio(variant, aspect_ratio)
}

/// Keeps the leading edges of a wing with entered sweep offsets. Without any, the quarter-chord
/// line stays straight.
#[uniffi::export]
pub fn with_chord(variant: Variant, section: u32, chord_mm: f64) -> Variant {
    wing_shape::with_chord(variant, section as usize, chord_mm)
}

/// The other sections keep their leading edges if the wing has an entered sweep.
#[uniffi::export]
pub fn with_position(variant: Variant, section: u32, position_mm: f64) -> Variant {
    wing_shape::with_position(variant, section as usize, position_mm)
}

#[uniffi::export]
pub fn with_sweep_offset(variant: Variant, section: u32, offset_mm: f64) -> Variant {
    wing_shape::with_sweep_offset(variant, section as usize, offset_mm)
}

/// Adds a panel break in the middle of the widest panel.
#[uniffi::export]
pub fn with_panel_break(variant: Variant) -> Variant {
    wing_shape::with_panel_break(variant)
}

/// Adds a panel break on the straight line between its neighbors. Every section needs a sweep
/// offset. `None` if the position is not between two sections.
#[uniffi::export]
pub fn inserted_break(sections: Vec<Section>, position_mm: f64) -> Option<Vec<Section>> {
    panel_break::insert(sections, position_mm)
}

/// Root and tip always stay.
#[uniffi::export]
pub fn without_panel_break(variant: Variant, section: u32) -> Variant {
    wing_shape::without_panel_break(variant, section as usize)
}

impl OpenModel {
    fn new(file: ModelFile, notes: Vec<Note>, airfoils: Arc<Airfoils>) -> Arc<Self> {
        Arc::new(Self {
            file,
            notes,
            airfoils,
            prepared: Mutex::default(),
        })
    }

    /// Knows only the library.
    pub(crate) fn without_airfoils(airfoils: Arc<Airfoils>) -> Arc<Self> {
        let mut file = samples::new_model(String::new());
        file.airfoils.clear();
        Self::new(file, Vec::new(), airfoils)
    }

    pub(crate) fn airfoils(&self) -> &Airfoils {
        &self.airfoils
    }

    /// The ones that the file has.
    pub(crate) fn own_airfoils(&self) -> &BTreeMap<String, Airfoil> {
        &self.file.airfoils
    }

    /// In the file or in the library.
    pub(crate) fn has_airfoil(&self, name: &str) -> bool {
        find_airfoil(&self.file, &self.airfoils.library(), name).is_some()
    }

    /// Also one that the user deleted since the start of the app.
    pub(crate) fn airfoil(&self, name: &str) -> Option<Airfoil> {
        let found = find_airfoil(&self.file, &self.airfoils.library(), name);
        found.or_else(|| self.airfoils.deleted(name))
    }

    pub(crate) fn with_airfoil(&self, name: &str, airfoil: Airfoil) -> Arc<Self> {
        let mut file = self.file.clone();
        file.airfoils.insert(name.to_owned(), airfoil);
        Self::new(file, self.notes.clone(), Arc::clone(&self.airfoils))
    }

    fn prepared(&self) -> MutexGuard<'_, PreparedAirfoils> {
        // A cache is never half changed, so it stays usable after a panic.
        self.prepared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn characteristics(
        &self,
        variant: &Variant,
        mode: CalculationMode,
    ) -> AirfoilCharacteristicsByName {
        let mut prepared = self.prepared();
        let known = match mode {
            CalculationMode::Modern => &mut prepared.modern,
            CalculationMode::Classic => &mut prepared.classic,
        };
        let mut used = AirfoilCharacteristicsByName::new();
        for name in airfoil_names(std::slice::from_ref(variant)) {
            if !known.contains_key(&name)
                && let Some(airfoil) = self.airfoil(&name)
                && let Ok(new) = AirfoilCharacteristics::new(&airfoil.to_domain(), mode.into())
            {
                known.insert(name.clone(), new);
            }
            if let Some(characteristics) = known.get(&name) {
                used.insert(name, characteristics.clone());
            }
        }
        used
    }

    fn coefficient_tables(&self, variant: &Variant) -> BTreeMap<String, Arc<CoefficientTable>> {
        let mut used = BTreeMap::new();
        for name in airfoil_names(std::slice::from_ref(variant)) {
            let known = self.prepared().tables.get(&name).cloned();
            // Without the lock, so that other results do not wait.
            let table = known.or_else(|| {
                let airfoil = self.airfoil(&name)?.to_domain();
                let table = Arc::new(wind_tunnel::coefficient_table(&airfoil)?);
                let mut prepared = self.prepared();
                prepared.tables.insert(name.clone(), Arc::clone(&table));
                Some(table)
            });
            if let Some(table) = table {
                used.insert(name, table);
            }
        }
        used
    }
}
