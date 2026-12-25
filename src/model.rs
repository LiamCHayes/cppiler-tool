//! Decides which line of a diagnostic to open.
//!
//! Everything here is a pure function. Facts about the file system are passed
//! in through [`Project`].

use std::path::{Component, Path, PathBuf};

use crate::diagnostic::{Diagnostic, Location};

/// Folders that hold other people's code.
const DEPENDENCY_FOLDERS: [&str; 5] = [
    "_deps",
    "vcpkg_installed",
    "third_party",
    "external",
    "vendor",
];

/// Where the user's code is. All paths are absolute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub root: PathBuf,
    /// The directory that relative paths start from.
    pub current_dir: PathBuf,
    /// Build folders inside `root`.
    pub build_dirs: Vec<PathBuf>,
}

impl Project {
    /// Whether a path printed by the compiler is the user's code.
    fn owns(&self, file: &str) -> bool {
        // GCC uses names like `<command-line>` for text that isn't in a file.
        if file.starts_with('<') {
            return false;
        }
        let path = normalize(&self.current_dir.join(file));
        // Only folders below the root count, so that a project can itself be
        // inside a folder called `external`.
        let Ok(inside) = path.strip_prefix(&self.root) else {
            return false;
        };
        let in_dependency = inside.parent().is_some_and(|folder| {
            folder.components().any(|part| {
                DEPENDENCY_FOLDERS
                    .iter()
                    .any(|name| part.as_os_str() == *name)
            })
        });
        // A build in the project root doesn't make the whole project a build folder.
        let in_build = self
            .build_dirs
            .iter()
            .any(|build| *build != self.root && path.starts_with(build));
        !in_dependency && !in_build
    }
}

/// The line that caused the diagnostic: the first of its location, the steps
/// that led to it and the includes that led to it that is in the user's code.
/// If none are, this is the diagnostic's own location.
pub fn line_to_open<'a>(diagnostic: &'a Diagnostic, project: &Project) -> Option<&'a Location> {
    // GCC prints both chains with the step nearest to the error first.
    let origins = diagnostic
        .origin_chain
        .iter()
        .filter_map(|frame| frame.location.as_ref());
    diagnostic
        .location
        .iter()
        .chain(origins)
        .chain(&diagnostic.include_chain)
        .find(|location| project.owns(&location.file))
        .or(diagnostic.location.as_ref())
}

/// Removes `.` and `..` without reading the file system.
fn normalize(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                result.pop();
            }
            _ => result.push(part),
        }
    }
    result
}
