use std::path::Path;

use cppiler::list::{build_output, render};
use cppiler::model::{Project, group};
use cppiler::parser::parse;

fn rendered(text: &str) -> String {
    let project = Project {
        root: "/home/user/app".into(),
        current_dir: "/home/user/app".into(),
        build_dirs: Vec::new(),
    };
    render(&group(parse(text), &project), Path::new("/home/user/app"))
}

#[test]
fn simple_error_shows_its_message_and_location() {
    assert_eq!(
        rendered(include_str!("fixtures/simple_error.txt")),
        "error: ‘missing_name’ was not declared in this scope\n\
         \x20 simple_error.cpp:2:12\n\
         \n\
         1 error, 0 warnings\n"
    );
}

#[test]
fn library_error_shows_the_users_call_first() {
    assert_eq!(
        rendered(include_str!("fixtures/std_sort.txt")),
        "error: no match for ‘operator-’ (operand types are \
         ‘std::_List_iterator<int>’ and ‘std::_List_iterator<int>’)\n\
         \x20 std_sort.cpp:6:14\n\
         \x20 reported in /usr/include/c++/15/bits/stl_algo.h:1907:50\n\
         \x20 7 notes\n\
         \n\
         1 error, 0 warnings\n"
    );
}

#[test]
fn duplicates_show_a_count() {
    let text = "a.h:1:1: warning: x\na.h:1:1: warning: x\n";
    assert_eq!(
        rendered(text),
        "warning: x (2 times)\n  a.h:1:1\n\n0 errors, 1 warning\n"
    );
}

#[test]
fn errors_that_are_not_in_a_file_are_listed() {
    assert_eq!(
        rendered("cc1plus: fatal error: x\n<command-line>:1:2: error: y\n"),
        "error: x\n\
         \n\
         error: y\n\
         \x20 reported in <command-line>:1:2\n\
         \n\
         2 errors, 0 warnings\n"
    );
}

#[test]
fn no_diagnostics_says_so() {
    assert_eq!(rendered(""), "No GCC errors or warnings found.\n");
}

#[test]
fn build_output_is_unchanged_but_ends_with_a_newline() {
    assert_eq!(build_output(b"ld: \xff\n"), b"ld: \xff\n");
    assert_eq!(build_output(b"ld: \xff"), b"ld: \xff\n");
    assert_eq!(build_output(b""), b"");
}
