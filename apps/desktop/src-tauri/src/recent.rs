//! The models that the user worked on last, and the file that keeps the list.

use std::path::{Path, PathBuf};
use std::{fs, io};

use liftoff_use_cases::model_files::write_file;

const MAX_MODELS: usize = 10;

pub struct RecentModels {
    path: PathBuf,
    /// The last one comes first.
    models: Vec<PathBuf>,
}

impl RecentModels {
    /// Starts with an empty list if there is no readable file.
    pub fn open(path: PathBuf) -> Self {
        let content = fs::read(&path).unwrap_or_default();
        Self {
            models: serde_json::from_slice(&content).unwrap_or_default(),
            path,
        }
    }

    pub fn models(&self) -> &[PathBuf] {
        &self.models
    }

    pub fn add(&mut self, model: &Path) -> io::Result<()> {
        if self.models.first().is_some_and(|first| first == model) {
            return Ok(());
        }
        self.models.retain(|other| other != model);
        self.models.insert(0, model.to_owned());
        self.models.truncate(MAX_MODELS);
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        write_file(&self.path, &serde_json::to_vec_pretty(&self.models)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::tests::TestFolder;

    #[test]
    fn the_last_model_comes_first_after_a_restart() {
        let folder = TestFolder::new();
        let open = || RecentModels::open(folder.file("new/recent.json"));
        let mut recent = open();
        for name in ["a", "b", "a"] {
            recent.add(Path::new(name)).unwrap();
        }
        assert_eq!(open().models(), [Path::new("a"), Path::new("b")]);
    }

    #[test]
    fn the_list_stays_short() {
        let folder = TestFolder::new();
        let mut recent = RecentModels::open(folder.file("recent.json"));
        for i in 0..=MAX_MODELS {
            recent.add(Path::new(&i.to_string())).unwrap();
        }
        assert_eq!(recent.models().len(), MAX_MODELS);
        assert_eq!(recent.models()[0], Path::new(&MAX_MODELS.to_string()));
    }

    #[test]
    fn a_damaged_file_gives_an_empty_list() {
        let folder = TestFolder::new();
        let path = folder.file("recent.json");
        fs::write(&path, "[ no list").unwrap();
        assert!(RecentModels::open(path).models().is_empty());
    }
}
