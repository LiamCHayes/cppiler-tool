use cppiler::diagnostic::Location;
use cppiler::model::{Project, line_to_open};
use cppiler::parser::parse;

fn project() -> Project {
    Project {
        root: "/home/user/app".into(),
        current_dir: "/home/user/app".into(),
        build_dirs: vec!["/home/user/app/build".into()],
    }
}

/// The line to open for the only diagnostic in `text`, as `file:line`.
fn opened_in(project: &Project, text: &str) -> Option<String> {
    let found = parse(text);
    assert_eq!(found.len(), 1, "expected one diagnostic, got {found:#?}");
    line_to_open(&found[0], project).map(|Location { file, line, .. }| format!("{file}:{line}"))
}

fn opened(text: &str) -> Option<String> {
    opened_in(&project(), text)
}

/// An error in `file` that was triggered by a call in the user's `main.cpp`.
fn triggered_from_main(file: &str) -> String {
    format!(
        "{file}: In instantiation of ‘void f(T)’:\n\
         /home/user/app/main.cpp:9:1:   required from here\n\
         {file}:5:1: error: x\n"
    )
}

/// Whether an error in `file` is opened there, not at the call in `main.cpp`.
fn is_users_code(project: &Project, file: &str) -> bool {
    let opened = opened_in(project, &triggered_from_main(file));
    if opened == Some(format!("{file}:5")) {
        return true;
    }
    assert_eq!(opened.as_deref(), Some("/home/user/app/main.cpp:9"));
    false
}

#[test]
fn error_in_users_code_opens_there() {
    let text = include_str!("fixtures/simple_error.txt");
    assert_eq!(opened(text).as_deref(), Some("simple_error.cpp:2"));
    // Also when a chain leads to it.
    let text = include_str!("fixtures/own_template.txt");
    assert_eq!(opened(text).as_deref(), Some("own_template.cpp:3"));
    let text = include_str!("fixtures/header_error.txt");
    assert_eq!(opened(text).as_deref(), Some("inner.h:1"));
}

#[test]
fn std_sort_opens_the_users_call() {
    for text in [
        include_str!("fixtures/std_sort.txt"),
        include_str!("fixtures/nested.txt"),
    ] {
        assert_eq!(opened(text).as_deref(), Some("std_sort.cpp:6"));
    }
}

#[test]
fn nearest_origin_in_users_code_wins() {
    let text = include_str!("fixtures/inlined.txt");
    assert_eq!(opened(text).as_deref(), Some("inlined.cpp:6"));
}

#[test]
fn nearest_include_in_users_code_is_used_without_an_origin() {
    let text = "In file included from /usr/include/b.h:3,\n\
                \x20                from src/a.h:2,\n\
                \x20                from src/main.cpp:1:\n\
                /usr/include/c.h:4:1: error: x\n";
    assert_eq!(opened(text).as_deref(), Some("src/a.h:2"));
}

#[test]
fn origin_is_preferred_over_include() {
    let text = "In file included from src/main.cpp:1:\n\
                /usr/include/c.h: In instantiation of ‘void f(T)’:\n\
                src/main.cpp:9:1:   required from here\n\
                /usr/include/c.h:4:1: error: x\n";
    assert_eq!(opened(text).as_deref(), Some("src/main.cpp:9"));
}

#[test]
fn error_location_is_used_when_nothing_is_users_code() {
    let text = "In file included from /usr/include/b.h:3:\n\
                /usr/include/c.h:4:1: error: x\n";
    assert_eq!(opened(text).as_deref(), Some("/usr/include/c.h:4"));
}

#[test]
fn diagnostic_without_any_location_has_no_line() {
    let text = "cc1plus: fatal error: a.cpp: No such file or directory\n";
    assert_eq!(opened(text), None);
}

#[test]
fn users_code_is_inside_the_project() {
    let project = project();
    for file in [
        "main.cpp",
        "./tests/a.cpp",
        "/home/user/app/lib/a.h",
        // Only folders count, and only whole names.
        "src/vendor",
        "src/vendors/a.h",
        "builder/a.h",
    ] {
        assert!(is_users_code(&project, file), "{file}");
    }
    for file in [
        "/usr/include/c++/15/bits/stl_algo.h",
        "/home/user/app2/a.h",
        "../other/a.h",
        "src/../../other/a.h",
        "<command-line>",
    ] {
        assert!(!is_users_code(&project, file), "{file}");
    }
}

#[test]
fn dependency_and_build_folders_are_not_users_code() {
    let project = project();
    for file in [
        "out/_deps/fmt-src/include/fmt/core.h",
        "vcpkg_installed/x64-linux/include/a.h",
        "third_party/a.h",
        "src/external/a.h",
        "vendor/a/include/a.h",
        "build/generated.h",
        "src/../build/generated.h",
    ] {
        assert!(!is_users_code(&project, file), "{file}");
    }
}

#[test]
fn project_can_be_inside_a_folder_named_like_a_dependency() {
    let project = Project {
        root: "/home/user/external/app".into(),
        current_dir: "/home/user/external/app".into(),
        build_dirs: Vec::new(),
    };
    assert!(is_users_code(&project, "src/a.h"));
}

#[test]
fn building_in_the_project_root_does_not_exclude_everything() {
    let project = Project {
        build_dirs: vec!["/home/user/app".into()],
        ..project()
    };
    assert!(is_users_code(&project, "src/a.h"));
}

#[test]
fn relative_paths_start_from_the_current_directory() {
    let project = Project {
        current_dir: "/home/user/app/build".into(),
        ..project()
    };
    assert!(is_users_code(&project, "../src/a.h"));
    assert!(!is_users_code(&project, "generated.h"));
}
