//! Decides which diagnostics to show and which line of each to open.
//!
//! Everything here is a pure function. Facts about the file system are passed
//! in through [`Project`].

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use crate::diagnostic::{Diagnostic, Location, Severity};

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

/// Diagnostics that need the same fix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// The first of them. The others can have different chains and notes.
    pub diagnostic: Diagnostic,
    pub line_to_open: Option<Location>,
    pub count: usize,
}

/// Merges diagnostics with the same severity, message, location and line to
/// open. Groups are in the order that their first diagnostic was printed.
pub fn group(diagnostics: Vec<Diagnostic>, project: &Project) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    let mut indexes = HashMap::new();
    for diagnostic in diagnostics {
        let line_to_open = line_to_open(&diagnostic, project).cloned();
        let key = (
            diagnostic.severity,
            diagnostic.message.clone(),
            diagnostic.location.clone(),
            line_to_open.clone(),
        );
        let index = *indexes.entry(key).or_insert(groups.len());
        match groups.get_mut(index) {
            Some(group) => group.count += 1,
            None => groups.push(Group {
                diagnostic,
                line_to_open,
                count: 1,
            }),
        }
    }
    groups
}

/// Puts errors before warnings, and otherwise keeps the order.
pub fn sort(groups: &mut [Group]) {
    // This sort is stable, so equal groups aren't reordered.
    groups.sort_by_key(|group| match group.diagnostic.severity {
        Severity::Error => 0,
        Severity::Warning => 1,
    });
}

/// Which severities to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    Only(Severity),
}

/// The groups to show, in the same order.
pub fn filter(groups: &[Group], filter: Filter) -> Vec<&Group> {
    groups
        .iter()
        .filter(|group| match filter {
            Filter::All => true,
            Filter::Only(severity) => group.diagnostic.severity == severity,
        })
        .collect()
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
