//! Deleting something the user made always leaves a way back.

use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::documents::FileProblem;

/// A file in the trash, with everything that is needed to write it again.
///
/// The system may not tell where the file is in the trash, and the Finder has no "Put Back" for
/// files that other apps move there. See <https://github.com/Byron/trash-rs/issues/14>.
#[derive(Debug)]
pub struct DeletedFile {
    path: PathBuf,
    content: Vec<u8>,
}

impl DeletedFile {
    /// Moves the file to the trash. `None` if it could not be read, so there is no way back.
    pub fn delete(path: &Path) -> Result<Option<Self>, FileProblem> {
        let content = fs::read(path).ok();
        move_to_trash(path)?;
        Ok(content.map(|content| Self {
            path: path.to_owned(),
            content,
        }))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes the file again. The copy in the trash stays. Never replaces a file.
    pub fn restore_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut file = File::create_new(path)?;
        let written = file.write_all(&self.content).and_then(|()| file.sync_all());
        if written.is_err() {
            // Half a file would block the next try.
            let _ = fs::remove_file(path);
        }
        written
    }

    /// Like `restore_to` at the old place. Takes a number into the name if the place is taken.
    pub fn restore(&self) -> std::io::Result<PathBuf> {
        let name = self.path.file_stem().unwrap_or_default().to_string_lossy();
        let extension = self.path.extension().unwrap_or_default().to_string_lossy();
        let mut place = self.path.clone();
        let mut number = 2;
        loop {
            match self.restore_to(&place) {
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                    place = self
                        .path
                        .with_file_name(format!("{name} {number}.{extension}"));
                    number += 1;
                }
                result => return result.map(|()| place),
            }
        }
    }
}

/// Never deletes for good. Where there is no trash, for example on some network drives, this fails,
/// or Windows asks the user.
#[cfg(not(test))]
fn move_to_trash(path: &Path) -> Result<(), FileProblem> {
    #[cfg_attr(not(target_os = "macos"), expect(unused_mut))]
    let mut context = trash::TrashContext::new();
    #[cfg(target_os = "macos")]
    {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        // The other method needs the permission to control the Finder.
        context.set_delete_method(DeleteMethod::NsFileManager);
    }
    context.delete(path).map_err(|error| {
        eprintln!("cannot move {} to the trash: {error}", path.display());
        FileProblem::NoTrash
    })
}

/// Tests must not fill the trash of the developer.
#[cfg(test)]
fn move_to_trash(path: &Path) -> Result<(), FileProblem> {
    std::fs::remove_file(path).map_err(|_| FileProblem::NoTrash)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::tests::TestFolder;

    #[test]
    fn a_restored_file_never_replaces_another_one() {
        let folder = TestFolder::new();
        let path = folder.file("Glider.liftoff");
        fs::write(&path, "old").unwrap();
        let deleted = DeletedFile::delete(&path).unwrap().unwrap();
        assert!(!path.exists());
        assert_eq!(deleted.restore().unwrap(), path);
        assert_eq!(fs::read(&path).unwrap(), b"old");

        fs::write(&path, "new").unwrap();
        let other = folder.file("Glider 2.liftoff");
        assert_eq!(deleted.restore().unwrap(), other);
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::read(&other).unwrap(), b"old");
    }
}
