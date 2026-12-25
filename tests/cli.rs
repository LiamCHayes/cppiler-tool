//! Runs the real program.

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cppiler"))
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/src"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("cppiler starts");
    // Dropping stdin at the end of this statement closes the pipe.
    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(input)
        .expect("cppiler reads its input");
    child.wait_with_output().expect("cppiler finishes")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("output is UTF-8")
}

#[test]
fn errors_come_first_and_fail() {
    let output = run(include_bytes!("fixtures/parallel_build.txt"));
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1));
    // The build output isn't repeated.
    assert!(text.starts_with("error: "), "{text}");
    assert!(text.contains("\n  std_sort.cpp:6:14\n"), "{text}");
    assert!(text.ends_with("\n11 errors, 1 warning\n"), "{text}");
    assert!(text.rfind("\nerror: ") < text.find("\nwarning: "), "{text}");
}

#[test]
fn warnings_alone_succeed() {
    let build = include_str!("fixtures/warning.txt");
    let output = run(build.as_bytes());
    assert_eq!(output.status.code(), Some(0));
    let text = stdout(&output);
    let list = text.strip_prefix(build).expect("the build output is first");
    assert!(list.starts_with("warning: unused variable"), "{text}");
    assert!(list.ends_with("\n0 errors, 1 warning\n"), "{text}");
}

#[test]
fn warnings_do_not_hide_a_failed_link() {
    let link = "collect2: error: ld returned 1 exit status\n";
    let build = format!("{}{link}", include_str!("fixtures/warning.txt"));
    let output = run(build.as_bytes());
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout(&output).starts_with(&build));
}

#[test]
fn no_diagnostics_succeeds() {
    let output = run(b"");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "No GCC errors or warnings found.\n");
}

#[test]
fn failed_link_shows_the_build_output() {
    let link = "/usr/bin/ld: a.o: undefined reference to `missing()'\n\
                collect2: error: ld returned 1 exit status\n";
    let output = run(link.as_bytes());
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        format!("{link}No GCC errors or warnings found.\n")
    );
}

#[test]
fn invalid_utf8_is_replaced() {
    let output = run(b"a.cpp:1:1: error: \xff\n");
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).starts_with("error: \u{fffd}\n"));
}
