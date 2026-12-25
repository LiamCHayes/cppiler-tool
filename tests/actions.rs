use cppiler::actions::{clipboard_programs, nvim_arguments};
use cppiler::model::Target;

/// The `cursor` command that nvim gets for a location in `source`.
fn cursor(source: &str, line: u32, column: Option<u32>) -> String {
    let target = Target {
        path: "/app/a.cpp".into(),
        line,
        column,
    };
    let arguments = nvim_arguments(&target, source);
    assert_eq!(arguments.last().unwrap(), "/app/a.cpp");
    arguments[1].to_str().unwrap().to_string()
}

#[test]
fn nvim_opens_the_line_and_column() {
    let source = "int main() {\n    return x;\n}\n";
    assert_eq!(cursor(source, 2, Some(12)), "call cursor(2, 12)");
    assert_eq!(cursor(source, 2, None), "call cursor(2, 1)");
}

// The columns are what GCC 15 and 16 report for these lines.
#[test]
fn tabs_and_wide_characters_are_converted_to_bytes() {
    let source = "\tint a;\ta = nope1;\n  \treturn nope2;\n/* 漢字é */ nope3;\n";
    for (line, column) in [(1, 21), (2, 16), (3, 13)] {
        let text = source.lines().nth(line - 1).unwrap();
        let expected = text.find("nope").unwrap() + 1;
        assert_eq!(
            cursor(source, line as u32, Some(column)),
            format!("call cursor({line}, {expected})")
        );
    }
}

#[test]
fn positions_outside_the_file_are_accepted() {
    assert_eq!(cursor("ab\n", 1, Some(0)), "call cursor(1, 1)");
    assert_eq!(cursor("ab\n", 1, Some(u32::MAX)), "call cursor(1, 3)");
    assert_eq!(cursor("ab\n", 9, Some(5)), "call cursor(9, 1)");
    assert_eq!(cursor("", 0, None), "call cursor(1, 1)");
}

#[test]
fn clipboard_program_depends_on_the_desktop() {
    let names = |wayland, x11| -> Vec<_> {
        clipboard_programs(wayland, x11)
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    };
    assert_eq!(names(true, true), ["wl-copy", "xclip"]);
    assert_eq!(names(true, false), ["wl-copy"]);
    assert_eq!(names(false, true), ["xclip"]);
    assert!(names(false, false).is_empty());
}
