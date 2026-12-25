//! Finds the project and build folders.
//!
//! The file system is only used through the `exists` function that is passed in.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::diagnostic::{Diagnostic, Location};
use crate::model::Project;

/// Finds the project that `current_dir` is in, and the build folders that the
/// diagnostics mention.
pub fn find(
    current_dir: PathBuf,
    diagnostics: &[Diagnostic],
    exists: impl Fn(&Path) -> bool,
) -> Project {
    let root = current_dir
        .ancestors()
        .find(|folder| exists(&folder.join(".git")))
        .unwrap_or(&current_dir)
        .to_path_buf();
    let mut project = Project {
        root,
        current_dir,
        build_dirs: Vec::new(),
    };
    project.build_dirs = mentioned_folders(&project, diagnostics)
        .into_iter()
        .filter(|folder| exists(&folder.join("CMakeCache.txt")))
        .collect();
    project
}

/// Every folder below the project root that holds a file in a diagnostic.
fn mentioned_folders(project: &Project, diagnostics: &[Diagnostic]) -> BTreeSet<PathBuf> {
    let mut folders = BTreeSet::new();
    for diagnostic in diagnostics {
        for location in locations(diagnostic) {
            let path = project.resolve(location, diagnostic).path;
            let below_root = path
                .ancestors()
                .skip(1)
                .take_while(|folder| *folder != project.root && folder.starts_with(&project.root));
            folders.extend(below_root.map(Path::to_path_buf));
        }
    }
    folders
}

/// The locations that could be opened.
fn locations(diagnostic: &Diagnostic) -> impl Iterator<Item = &Location> {
    let origins = diagnostic
        .origin_chain
        .iter()
        .filter_map(|frame| frame.location.as_ref());
    diagnostic
        .location
        .iter()
        .chain(origins)
        .chain(&diagnostic.include_chain)
}
