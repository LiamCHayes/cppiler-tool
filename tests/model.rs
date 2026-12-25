use cppiler::diagnostic::Severity;
use cppiler::model::{Filter, Group, Project, Target, filter, group, line_to_open, sort};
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
    line_to_open(&found[0], project)
        .map(|Target { path, line, .. }| format!("{}:{line}", path.display()))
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
    let opened = opened_in(project, &triggered_from_main(file)).expect("a line to open");
    if opened.ends_with(":5") {
        return true;
    }
    assert_eq!(opened, "/home/user/app/main.cpp:9");
    false
}

#[test]
fn error_in_users_code_opens_there() {
    let text = include_str!("fixtures/simple_error.txt");
    assert_eq!(
        opened(text).as_deref(),
        Some("/home/user/app/simple_error.cpp:2")
    );
    // Also when a chain leads to it.
    let text = include_str!("fixtures/own_template.txt");
    assert_eq!(
        opened(text).as_deref(),
        Some("/home/user/app/own_template.cpp:3")
    );
    let text = include_str!("fixtures/header_error.txt");
    assert_eq!(opened(text).as_deref(), Some("/home/user/app/inner.h:1"));
}

#[test]
fn std_sort_opens_the_users_call() {
    for text in [
        include_str!("fixtures/std_sort.txt"),
        include_str!("fixtures/nested.txt"),
        include_str!("fixtures/gcc16_std_sort.txt"),
    ] {
        assert_eq!(
            opened(text).as_deref(),
            Some("/home/user/app/std_sort.cpp:6")
        );
    }
}

#[test]
fn nearest_origin_in_users_code_wins() {
    let text = include_str!("fixtures/inlined.txt");
    assert_eq!(
        opened(text).as_deref(),
        Some("/home/user/app/inlined.cpp:6")
    );
}

#[test]
fn nearest_include_in_users_code_is_used_without_an_origin() {
    let text = "In file included from /usr/include/b.h:3,\n\
                \x20                from src/a.h:2,\n\
                \x20                from src/main.cpp:1:\n\
                /usr/include/c.h:4:1: error: x\n";
    assert_eq!(opened(text).as_deref(), Some("/home/user/app/src/a.h:2"));
}

#[test]
fn origin_is_preferred_over_include() {
    let text = "In file included from src/main.cpp:1:\n\
                /usr/include/c.h: In instantiation of ‘void f(T)’:\n\
                src/main.cpp:9:1:   required from here\n\
                /usr/include/c.h:4:1: error: x\n";
    assert_eq!(
        opened(text).as_deref(),
        Some("/home/user/app/src/main.cpp:9")
    );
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

fn grouped(text: &str) -> Vec<Group> {
    group(parse(text), &project())
}

/// The line that each group opens, as `path:line`.
fn opened_by(groups: &[Group]) -> Vec<String> {
    groups
        .iter()
        .filter_map(|group| group.line_to_open.as_ref())
        .map(|target| format!("{}:{}", target.path.display(), target.line))
        .collect()
}

#[test]
fn error_in_a_shared_header_is_grouped() {
    let first = include_str!("fixtures/header_error.txt");
    let second = include_str!("fixtures/header_error_again.txt");
    let groups = grouped(&format!("{first}{second}"));
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].count, 2);
    assert_eq!(groups[0].diagnostic, parse(first)[0]);
    assert_eq!(opened_by(&groups), ["/home/user/app/inner.h:1"]);
}

#[test]
fn only_the_shared_header_error_is_grouped_in_a_full_build() {
    let text = include_str!("fixtures/parallel_build.txt");
    let groups = grouped(text);
    assert_eq!(groups.len(), parse(text).len() - 1);
    for group in &groups {
        let file = group.diagnostic.location.as_ref().map(|l| l.file.as_str());
        let expected = if file == Some("inner.h") { 2 } else { 1 };
        assert_eq!(group.count, expected, "{group:#?}");
    }
}

#[test]
fn same_library_error_from_different_calls_is_not_grouped() {
    let first = include_str!("fixtures/std_sort.txt");
    let second = first.replace("std_sort.cpp", "other.cpp");
    let groups = grouped(&format!("{first}{second}"));
    assert_eq!(
        opened_by(&groups),
        [
            "/home/user/app/std_sort.cpp:6",
            "/home/user/app/other.cpp:6"
        ]
    );
    assert_eq!(groups[0].diagnostic.message, groups[1].diagnostic.message);
    assert_eq!(groups[0].diagnostic.location, groups[1].diagnostic.location);
}

#[test]
fn different_severity_message_or_location_is_not_grouped() {
    let groups = grouped(
        "a.cpp:1:1: warning: x\n\
         a.cpp:1:1: error: x\n\
         a.cpp:1:1: error: y\n\
         a.cpp:1:2: error: x\n",
    );
    assert_eq!(groups.len(), 4);
}

#[test]
fn groups_keep_compiler_order() {
    let groups = grouped(
        "b.cpp:1:1: error: x\n\
         a.cpp:1:1: error: x\n\
         b.cpp:1:1: error: x\n",
    );
    let summary: Vec<_> = groups
        .iter()
        .map(|group| (group.diagnostic.raw.as_str(), group.count))
        .collect();
    assert_eq!(
        summary,
        [("b.cpp:1:1: error: x", 2), ("a.cpp:1:1: error: x", 1)]
    );
}

#[test]
fn nothing_to_group() {
    assert!(grouped("").is_empty());
}

const MIXED: &str = "a.cpp:1:1: warning: w1\n\
                     a.cpp:2:1: error: e1\n\
                     a.cpp:3:1: warning: w2\n\
                     a.cpp:4:1: fatal error: e2\n";

fn messages<'a>(groups: impl IntoIterator<Item = &'a Group>) -> Vec<&'a str> {
    groups
        .into_iter()
        .map(|group| group.diagnostic.message.as_str())
        .collect()
}

#[test]
fn errors_sort_before_warnings_and_otherwise_keep_their_order() {
    let mut groups = grouped(MIXED);
    sort(&mut groups);
    assert_eq!(messages(&groups), ["e1", "e2", "w1", "w2"]);
}

#[test]
fn filter_keeps_the_chosen_severity_in_order() {
    let groups = grouped(MIXED);
    let shown = |choice| messages(filter(&groups, choice).into_iter().map(|(_, group)| group));
    assert_eq!(shown(Filter::All), ["w1", "e1", "w2", "e2"]);
    assert_eq!(shown(Filter::Only(Severity::Error)), ["e1", "e2"]);
    assert_eq!(shown(Filter::Only(Severity::Warning)), ["w1", "w2"]);
}

#[test]
fn filter_can_match_nothing() {
    let groups = grouped("a.cpp:1:1: error: x\n");
    assert!(filter(&groups, Filter::Only(Severity::Warning)).is_empty());
}

#[test]
fn paths_are_resolved_from_the_directory_make_entered() {
    let groups = grouped(include_str!("fixtures/subdirs.txt"));
    // The header is printed as both `../common/broken.h` and `common/broken.h`.
    // The two `util.cpp` errors look the same but are in different files.
    assert_eq!(
        opened_by(&groups),
        [
            "/home/user/app/subdirs/common/broken.h:1",
            "/home/user/app/subdirs/lib/util.cpp:2",
            "/home/user/app/subdirs/app/util.cpp:2",
        ]
    );
    let counts: Vec<_> = groups.iter().map(|group| group.count).collect();
    assert_eq!(counts, [3, 1, 1]);
}

#[test]
fn relative_build_directory_starts_from_the_current_directory() {
    let text = "ninja: Entering directory `out'\n\
                ../src/a.cpp:1:1: error: x\n";
    assert_eq!(opened(text).as_deref(), Some("/home/user/app/src/a.cpp:1"));
}

#[test]
fn different_spellings_of_a_path_are_grouped() {
    let groups = grouped(
        "a.h:1:1: error: x\n\
         ./a.h:1:1: error: x\n\
         /home/user/app/src/../a.h:1:1: error: x\n",
    );
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].count, 3);
}

#[test]
fn text_that_is_not_in_a_file_has_no_line_to_open() {
    assert_eq!(opened("<command-line>:1:1: error: x\n"), None);
}

#[test]
fn paths_are_resolved_from_the_directory_ninja_entered() {
    assert_eq!(
        opened_by(&grouped(include_str!("fixtures/ninja.txt"))),
        [
            "/home/user/app/subdirs/common/broken.h:1",
            "/home/user/app/subdirs/lib/util.cpp:2",
        ]
    );
}
