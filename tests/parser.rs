use cppiler::diagnostic::{Diagnostic, Location, Severity};
use cppiler::parser::parse;

const STD_SORT: &str = include_str!("fixtures/std_sort.txt");
const NESTED: &str = include_str!("fixtures/nested.txt");
const PARALLEL: &str = include_str!("fixtures/parallel_build.txt");
const REPEATED: &str = include_str!("fixtures/repeated.txt");

fn at(file: &str, line: u32, column: u32) -> Location {
    Location {
        file: file.to_string(),
        line,
        column: Some(column),
    }
}

fn included_at(file: &str, line: u32) -> Location {
    Location {
        file: file.to_string(),
        line,
        column: None,
    }
}

fn only(text: &str) -> Diagnostic {
    let mut found = parse(text);
    assert_eq!(found.len(), 1, "expected one diagnostic, got {found:#?}");
    found.remove(0)
}

fn origins(diagnostic: &Diagnostic) -> Vec<Location> {
    diagnostic
        .origin_chain
        .iter()
        .filter_map(|frame| frame.location.clone())
        .collect()
}

#[test]
fn simple_error() {
    let text = include_str!("fixtures/simple_error.txt");
    let found = only(text);
    assert_eq!(found.severity, Severity::Error);
    assert_eq!(
        found.message,
        "‘missing_name’ was not declared in this scope"
    );
    assert_eq!(found.location, Some(at("simple_error.cpp", 2, 12)));
    assert!(found.include_chain.is_empty());
    assert!(found.origin_chain.is_empty());
    assert!(found.notes.is_empty());
    assert_eq!(found.raw, text.trim_end());
}

#[test]
fn warning_keeps_its_flag() {
    let found = only(include_str!("fixtures/warning.txt"));
    assert_eq!(found.severity, Severity::Warning);
    assert_eq!(
        found.message,
        "unused variable ‘unused’ [-Wunused-variable]"
    );
}

#[test]
fn fatal_error_is_an_error() {
    let found = only(include_str!("fixtures/missing_header.txt"));
    assert_eq!(found.severity, Severity::Error);
    assert_eq!(found.message, "does_not_exist.h: No such file or directory");
}

#[test]
fn header_error_has_include_chain() {
    let found = only(include_str!("fixtures/header_error.txt"));
    assert_eq!(found.location, Some(at("inner.h", 1, 30)));
    assert_eq!(
        found.include_chain,
        [
            included_at("outer.h", 1),
            included_at("header_error.cpp", 1)
        ]
    );
}

#[test]
fn template_error_has_origin() {
    let found = only(include_str!("fixtures/own_template.txt"));
    assert_eq!(found.location, Some(at("own_template.cpp", 3, 18)));
    assert_eq!(origins(&found), [at("own_template.cpp", 7, 19)]);
    assert_eq!(found.origin_chain[0].message, "required from here");
}

#[test]
fn std_sort_leads_back_to_the_users_call() {
    let found = only(STD_SORT);
    let header = "/usr/include/c++/15/bits/stl_algo.h";
    assert_eq!(found.location, Some(at(header, 1907, 50)));
    assert_eq!(
        origins(&found),
        [at(header, 4841, 18), at("std_sort.cpp", 6, 14)]
    );
    assert_eq!(found.notes.len(), 7);
    assert_eq!(found.notes[0].message, "there are 2 candidates");
    assert_eq!(
        found.notes[1].include_chain,
        [
            included_at("/usr/include/c++/15/bits/stl_algobase.h", 67),
            included_at("/usr/include/c++/15/algorithm", 62)
        ]
    );
    assert_eq!(found.raw, STD_SORT.trim_end());
}

#[test]
fn nested_layout_matches_flat_layout() {
    let nested = only(NESTED);
    let flat = only(STD_SORT);
    assert_eq!(nested.message, flat.message);
    assert_eq!(nested.location, flat.location);
    assert_eq!(nested.include_chain, flat.include_chain);
    assert_eq!(nested.origin_chain, flat.origin_chain);

    let messages = |d: &Diagnostic| {
        d.notes
            .iter()
            .map(|n| n.message.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(messages(&nested), messages(&flat));
    let depths: Vec<_> = nested.notes.iter().map(|n| n.depth).collect();
    assert_eq!(depths, [1, 2, 3, 4, 2, 3, 4]);
    assert_eq!(
        nested.notes[1].location,
        Some(at("/usr/include/c++/15/bits/stl_iterator.h", 620, 5))
    );
}

#[test]
fn color_codes_and_links_are_removed() {
    assert_eq!(parse(include_str!("fixtures/color.txt")), parse(STD_SORT));
    let linked =
        only("a.cpp:1:2: warning: x [\x1b]8;;https://gcc.gnu.org/\x07-Wfoo\x1b]8;;\x1b\\]");
    assert_eq!(linked.message, "x [-Wfoo]");
}

// GCC prints a chain once, then leaves it out while the context stays the same.
#[test]
fn later_errors_inherit_chains_gcc_printed_once() {
    let found = parse(REPEATED);
    assert_eq!(found.len(), 5);
    let included = [included_at("repeated.cpp", 1)];
    let call = [at("repeated.cpp", 4, 19)];

    // Two ordinary errors in the header.
    assert_eq!(found[0].include_chain, included);
    assert_eq!(found[1].include_chain, included);
    assert!(found[1].origin_chain.is_empty());
    // An error in the main file.
    assert!(found[2].include_chain.is_empty());
    assert!(found[2].origin_chain.is_empty());
    // Two errors in one template.
    for error in &found[3..] {
        assert_eq!(error.include_chain, included);
        assert_eq!(origins(error), call);
    }
}

#[test]
fn template_origin_is_not_inherited_by_a_different_function() {
    let text = "a.cpp: In instantiation of ‘int f(T)’:\n\
                a.cpp:9:1:   required from here\n\
                a.cpp:2:1: error: first\n\
                a.cpp: In function ‘int g()’:\n\
                a.cpp:5:1: error: second\n";
    let found = parse(text);
    assert_eq!(origins(&found[0]), [at("a.cpp", 9, 1)]);
    assert!(found[1].origin_chain.is_empty());
}

#[test]
fn constexpr_error_has_origin_and_does_not_pass_it_on() {
    let text = include_str!("fixtures/constexpr_call.txt");
    assert_eq!(origins(&only(text)), [at("constexpr_call.cpp", 5, 30)]);

    let followed = format!("{text}constexpr_call.cpp:9:1: error: unrelated\n");
    assert!(parse(&followed)[1].origin_chain.is_empty());
}

#[test]
fn inlined_warning_has_origin() {
    let found = only(include_str!("fixtures/inlined.txt"));
    assert_eq!(
        origins(&found),
        [at("inlined.cpp", 6, 16), at("inlined.cpp", 11, 9)]
    );
    assert_eq!(found.include_chain.len(), 3);
    assert_eq!(found.notes.len(), 1);
}

#[test]
fn build_output_has_no_diagnostics() {
    assert!(parse(include_str!("fixtures/clean.txt")).is_empty());
    let noise = "-- The CXX compiler identification is GNU 15.2.0\n\
                 -- Configuring done (0.3s)\n\
                 -- Build files have been written to: /home/user/app/build\n\
                 [ 50%] Building CXX object CMakeFiles/app.dir/a.cpp.o\n\
                 [100%] Linking CXX executable app\n\
                 [100%] Built target app\n\
                 [1/2] Building CXX object a.o\n\
                 g++ -c a.cpp\n\
                 make: *** [Makefile:6: a.o] Error 1\n\
                 collect2: error: ld returned 1 exit status\n";
    assert!(parse(noise).is_empty());
}

#[test]
fn compiler_failure_without_a_location_is_kept() {
    let found = only("cc1plus: fatal error: a.cpp: No such file or directory\n");
    assert_eq!(found.location, None);
    assert_eq!(found.message, "a.cpp: No such file or directory");
}

#[test]
fn parallel_build_matches_compiling_each_file_alone() {
    let found = parse(PARALLEL);
    // Each file's result should be the same as when it's compiled alone.
    let mut alone: Vec<Diagnostic> = [
        include_str!("fixtures/simple_error.txt"),
        include_str!("fixtures/warning.txt"),
        include_str!("fixtures/missing_header.txt"),
        include_str!("fixtures/header_error.txt"),
        include_str!("fixtures/header_error_again.txt"),
        include_str!("fixtures/own_template.txt"),
        include_str!("fixtures/constexpr_call.txt"),
        STD_SORT,
        REPEATED,
    ]
    .iter()
    .flat_map(|text| parse(text))
    .collect();
    // inlined.cpp has no warning here because the Makefile doesn't optimize.
    assert_eq!(found.len(), 13);
    assert_eq!(found.len(), alone.len());
    for diagnostic in &found {
        let index = alone
            .iter()
            .position(|other| other == diagnostic)
            .unwrap_or_else(|| panic!("unexpected {diagnostic:#?}"));
        alone.remove(index);
    }
}

#[test]
fn malformed_input_does_not_crash() {
    for text in [
        "",
        "\n\n",
        ":",
        ": error: ",
        "a.cpp:99999999999999:1: error: x",
        "a.cpp:1:2:",
        "In file included from ",
        "    inlined from ",
        "  • ",
        "\x1b[",
        "make: Entering directory ",
        "make: Entering directory '",
        "make: Leaving directory '/never/entered'",
        "\x1b]8;;",
        "\0\u{fffd}:1:1: note: orphan",
    ] {
        parse(text);
    }
    for text in [
        STD_SORT,
        NESTED,
        REPEATED,
        include_str!("fixtures/color.txt"),
    ] {
        for end in (0..text.len()).filter(|&end| text.is_char_boundary(end)) {
            parse(&text[..end]);
        }
    }
}

fn directories(text: &str) -> Vec<Option<String>> {
    parse(text).into_iter().map(|d| d.directory).collect()
}

#[test]
fn directory_follows_entering_and_leaving() {
    let root = Some("/home/user/app/subdirs".to_string());
    let lib = Some("/home/user/app/subdirs/lib".to_string());
    let app = Some("/home/user/app/subdirs/app".to_string());
    assert_eq!(
        directories(include_str!("fixtures/subdirs.txt")),
        [lib.clone(), lib, app.clone(), app, root]
    );
}

#[test]
fn directory_is_unknown_outside_entering_and_leaving() {
    let text = "a.cpp:1:1: error: x\n\
                make: Entering directory '/b'\n\
                make: Leaving directory '/b'\n\
                a.cpp:2:1: error: x\n\
                make: Entering directory ''\n\
                make: Entering directory '/unfinished\n\
                a.cpp:3:1: error: x\n";
    assert_eq!(directories(text), [None, None, None]);
}

#[test]
fn relative_directory_is_inside_the_outer_one() {
    let text = "make: Entering directory '/home/user/app'\n\
                ninja: Entering directory `build'\n\
                a.cpp:1:1: error: x\n";
    assert_eq!(
        directories(text),
        [Some("/home/user/app/build".to_string())]
    );
}

#[test]
fn directories_can_be_left_out_of_order() {
    let text = "make[1]: Entering directory '/a'\n\
                make[1]: Entering directory '/b'\n\
                make[1]: Leaving directory '/a'\n\
                x.cpp:1:1: error: x\n";
    assert_eq!(directories(text), [Some("/b".to_string())]);
}

#[test]
fn include_chain_is_not_inherited_from_another_directory() {
    let text = "make: Entering directory '/a'\n\
                In file included from main.cpp:1:\n\
                x.h:1:1: error: x\n\
                make: Leaving directory '/a'\n\
                make: Entering directory '/b'\n\
                x.h:1:1: error: x\n";
    let found = parse(text);
    assert_eq!(found[0].include_chain, [included_at("main.cpp", 1)]);
    assert!(found[1].include_chain.is_empty());
}

#[test]
fn gcc_16_nested_layout_has_the_chain_and_notes() {
    let found = only(include_str!("fixtures/gcc16_std_sort.txt"));
    let header = "/usr/include/c++/16/bits/stl_algo.h";
    assert_eq!(found.location, Some(at(header, 1914, 50)));
    assert_eq!(
        origins(&found),
        [at(header, 4827, 18), at("std_sort.cpp", 6, 14)]
    );
    let depths: Vec<_> = found.notes.iter().map(|note| note.depth).collect();
    assert_eq!(depths, [1, 2, 3, 4, 2, 3, 4]);
    assert_eq!(
        found.notes[1].location,
        Some(at("/usr/include/c++/16/bits/stl_iterator.h", 620, 5))
    );
}

// GCC 16 puts the reasons for an error inside it, even when they are errors.
#[test]
fn gcc_16_nested_error_stays_with_its_parent() {
    let found = parse(include_str!("fixtures/gcc16_nested_context.txt"));
    let messages: Vec<_> = found.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "no matching function for call to ‘measure(int)’",
            "no matching function for call to ‘get(Empty)’"
        ]
    );
    let reason = found[1].notes.last().expect("the error has notes");
    assert_eq!(
        reason.message,
        "error: no type named ‘type’ in ‘struct Empty’"
    );
    assert_eq!(reason.location, Some(at("nested_context.cpp", 8, 18)));
    assert_eq!(reason.depth, 4);
}

#[test]
fn ninja_directory_is_recorded() {
    let lib = Some("subdirs/lib".to_string());
    assert_eq!(
        directories(include_str!("fixtures/ninja.txt")),
        [lib.clone(), lib]
    );
}
