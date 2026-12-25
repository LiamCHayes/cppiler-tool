use std::path::{Path, PathBuf};

use cppiler::model::Project;
use cppiler::parser::parse;
use cppiler::project::find;

/// Finds the project on a computer where only `files` exist.
fn found(current_dir: &str, output: &str, files: &[&str]) -> Project {
    find(current_dir.into(), &parse(output), |path| {
        files.iter().any(|file| Path::new(file) == path)
    })
}

#[test]
fn root_is_the_nearest_folder_with_git() {
    let files = ["/home/user/.git", "/home/user/app/.git"];
    let project = found("/home/user/app/src/ui", "", &files);
    assert_eq!(project.root, Path::new("/home/user/app"));
    assert_eq!(project.current_dir, Path::new("/home/user/app/src/ui"));
}

#[test]
fn root_is_the_current_directory_without_git() {
    let project = found("/home/user/app", "", &[]);
    assert_eq!(project.root, Path::new("/home/user/app"));
}

#[test]
fn build_folders_are_found_from_the_paths_in_diagnostics() {
    let files = ["/app/.git", "/app/out/debug/CMakeCache.txt"];
    let expected = [PathBuf::from("/app/out/debug")];
    let direct = "/app/out/debug/generated/a.h:1:1: error: x\n";
    assert_eq!(found("/app", direct, &files).build_dirs, expected);

    let included = "In file included from out/debug/a.h:1:\n/usr/include/b.h:1:1: error: x\n";
    assert_eq!(found("/app", included, &files).build_dirs, expected);

    let entered = "make: Entering directory '/app/out/debug'\na.h:1:1: error: x\n";
    assert_eq!(found("/app", entered, &files).build_dirs, expected);
}

#[test]
fn only_folders_below_the_root_are_build_folders() {
    let files = [
        "/app/.git",
        "/app/CMakeCache.txt",
        "/other/CMakeCache.txt",
        "/CMakeCache.txt",
    ];
    let output = "src/a.cpp:1:1: error: x\n/other/b.cpp:1:1: error: x\n";
    assert!(found("/app", output, &files).build_dirs.is_empty());
}
