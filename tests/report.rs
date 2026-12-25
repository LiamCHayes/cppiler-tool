use cppiler::model::{Project, group};
use cppiler::parser::parse;
use cppiler::report::clipboard_text;

/// The clipboard text for the only diagnostic in `build`.
fn copied(build: &str, source: Option<&str>) -> String {
    let project = Project {
        root: "/home/user/app".into(),
        current_dir: "/home/user/app".into(),
        build_dirs: Vec::new(),
    };
    let groups = group(parse(build), &project);
    assert_eq!(groups.len(), 1);
    clipboard_text(&groups[0], &project, source)
}

/// The code part of the text for an error on `line` of a file with `length`
/// lines, which are `line 1`, `line 2` and so on.
fn code(line: u32, length: u32) -> Option<String> {
    let source: String = (1..=length).map(|n| format!("line {n}\n")).collect();
    let text = copied(&format!("a.cpp:{line}:1: error: x\n"), Some(&source));
    let heading = format!("\nCode at a.cpp:{line}:1:\n");
    text.split_once(&heading).map(|(_, code)| code.to_string())
}

#[test]
fn std_sort_has_the_error_locations_chains_and_code() {
    let text = copied(
        include_str!("fixtures/std_sort.txt"),
        Some(include_str!("fixtures/src/std_sort.cpp")),
    );
    let header = "/usr/include/c++/15/bits/stl_algo.h";
    assert_eq!(
        text,
        format!(
            "error: no match for ‘operator-’ (operand types are \
             ‘std::_List_iterator<int>’ and ‘std::_List_iterator<int>’)\n\
             \x20 std_sort.cpp:6:14\n\
             \x20 reported in {header}:1907:50\n\
             \x20 included from /usr/include/c++/15/algorithm:63\n\
             \x20 included from std_sort.cpp:1\n\
             \x20 required from ‘constexpr void std::sort(_RAIter, _RAIter) \
             [with _RAIter = _List_iterator<int>]’ ({header}:4841:18)\n\
             \x20 required from here (std_sort.cpp:6:14)\n\
             \n\
             Code at std_sort.cpp:6:14:\n\
             \x20 1 | #include <algorithm>\n\
             \x20 2 | #include <list>\n\
             \x20 3 |\n\
             \x20 4 | int main() {{\n\
             \x20 5 |     std::list<int> numbers{{3, 1, 2}};\n\
             > 6 |     std::sort(numbers.begin(), numbers.end());\n\
             \x20 7 | }}\n"
        )
    );
}

#[test]
fn chains_that_gcc_left_out_are_copied() {
    // The second error in the header doesn't repeat how it was included.
    let build = "In file included from main.cpp:1:\n\
                 a.h:1:1: error: first\n\
                 a.h:2:1: error: second\n";
    let project = Project {
        root: "/home/user/app".into(),
        current_dir: "/home/user/app".into(),
        build_dirs: Vec::new(),
    };
    let groups = group(parse(build), &project);
    assert_eq!(
        clipboard_text(&groups[1], &project, None),
        "error: second\n  a.h:2:1\n  included from main.cpp:1\n"
    );
}

#[test]
fn code_has_five_lines_on_each_side() {
    let code = code(20, 100).expect("the line exists");
    let lines: Vec<_> = code.lines().collect();
    assert_eq!(lines.len(), 11);
    assert_eq!(lines[0], "  15 | line 15");
    assert_eq!(lines[5], "> 20 | line 20");
    assert_eq!(lines[10], "  25 | line 25");
}

#[test]
fn code_stops_at_the_ends_of_the_file() {
    let start = code(1, 100).expect("the line exists");
    assert!(start.starts_with("> 1 | line 1\n"), "{start}");
    assert!(start.ends_with("  6 | line 6\n"), "{start}");

    // Line numbers are aligned.
    let end = code(10, 10).expect("the line exists");
    assert!(end.starts_with("   5 | line 5\n"), "{end}");
    assert!(end.ends_with("> 10 | line 10\n"), "{end}");
}

#[test]
fn code_is_left_out_when_the_line_does_not_exist() {
    assert_eq!(code(11, 10), None);
    assert_eq!(code(0, 10), None);
    assert_eq!(code(u32::MAX, 10), None);
    assert_eq!(code(1, 0), None);
}

#[test]
fn code_is_left_out_when_there_is_no_file() {
    assert_eq!(
        copied("a.cpp:1:2: warning: x\n", None),
        "warning: x\n  a.cpp:1:2\n"
    );
    let failure = "cc1plus: fatal error: a.cpp: No such file or directory\n";
    assert_eq!(
        copied(failure, Some("unrelated")),
        "error: a.cpp: No such file or directory\n"
    );
}
