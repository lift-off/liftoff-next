//! Deleting something the user made always leaves a way back.

use std::path::Path;

use crate::documents::FileProblem;

/// Never deletes for good. Where there is no trash, for example on some network drives, this fails,
/// or Windows asks the user.
#[cfg(not(test))]
pub fn move_to_trash(path: &Path) -> Result<(), FileProblem> {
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
pub fn move_to_trash(path: &Path) -> Result<(), FileProblem> {
    std::fs::remove_file(path).map_err(|_| FileProblem::NoTrash)
}
