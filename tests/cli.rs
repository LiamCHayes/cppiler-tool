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
    assert!(text.contains("\n  std_sort.cpp:6:14\n"), "{text}");
    assert!(text.ends_with("\n11 errors, 1 warning\n"), "{text}");
    assert!(text.rfind("\nerror: ") < text.find("\nwarning: "), "{text}");
}

#[test]
fn warnings_alone_succeed() {
    let output = run(include_bytes!("fixtures/warning.txt"));
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout(&output).starts_with("warning: unused variable"));
}

#[test]
fn no_diagnostics_succeeds() {
    let output = run(b"");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "No diagnostics found.\n");
}

#[test]
fn invalid_utf8_is_replaced() {
    let output = run(b"a.cpp:1:1: error: \xff\n");
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).starts_with("error: \u{fffd}\n"));
}
