//! Opens files in nvim and copies text to the clipboard.

use std::env;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, ErrorKind, Write};
use std::process::{Command, Stdio};

use crate::model::Target;
use crate::ui::char_width;

/// GCC counts a tab as moving to the next multiple of this many columns.
const TAB_WIDTH: usize = 8;

type Program = (&'static str, &'static [&'static str]);
const WAYLAND: Program = ("wl-copy", &["--type", "text/plain"]);
const X11: Program = ("xclip", &["-selection", "clipboard"]);

/// Copies `text` with the first clipboard program that works.
pub fn copy(text: &str) -> io::Result<()> {
    let is_set = |name| env::var_os(name).is_some_and(|value| !value.is_empty());
    let mut result = Err(io::Error::new(
        ErrorKind::NotFound,
        "install wl-clipboard (Wayland) or xclip (X11)",
    ));
    for program in clipboard_programs(is_set("WAYLAND_DISPLAY"), is_set("DISPLAY")) {
        match copy_with(program, text) {
            Ok(()) => return Ok(()),
            // Keep the message that says what to install.
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => result = Err(error),
        }
    }
    result
}

/// The programs to try. Wayland desktops usually run X11 programs too.
pub fn clipboard_programs(wayland: bool, x11: bool) -> Vec<Program> {
    let programs = [(wayland, WAYLAND), (x11, X11)];
    programs
        .into_iter()
        .filter_map(|(available, program)| available.then_some(program))
        .collect()
}

fn copy_with((name, arguments): Program, text: &str) -> io::Result<()> {
    // These programs stay in the background to serve the clipboard, so they
    // must not hold on to the terminal.
    let mut child = Command::new(name)
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let written = match child.stdin.take() {
        Some(mut stdin) => stdin.write_all(text.as_bytes()),
        None => Ok(()),
    };
    let status = child.wait()?;
    if !status.success() {
        return Err(io::Error::other(format!("{name} failed")));
    }
    written
}

/// Runs nvim until the user closes it. Its keys come from `/dev/tty`, because
/// stdin is the build output.
pub fn edit(target: &Target, source: &str) -> io::Result<()> {
    let tty = File::options().read(true).write(true).open("/dev/tty")?;
    Command::new("nvim")
        .args(nvim_arguments(target, source))
        .stdin(tty)
        .status()?;
    Ok(())
}

/// Opens the file at the target's line and column, in the middle of the screen
/// and with any folds there open. `source` is the text of the file.
pub fn nvim_arguments(target: &Target, source: &str) -> Vec<OsString> {
    let line = target.line.max(1);
    let index = usize::try_from(line - 1).unwrap_or(usize::MAX);
    let text = source.lines().nth(index).unwrap_or_default();
    let column = target.column.map_or(1, |column| byte_column(text, column));
    vec![
        "-c".into(),
        format!("call cursor({line}, {column})").into(),
        "-c".into(),
        "normal! zvzz".into(),
        "--".into(),
        target.path.clone().into(),
    ]
}

/// Turns GCC's column, which counts columns on screen, into nvim's, which counts
/// bytes. Both start at 1.
fn byte_column(line: &str, column: u32) -> usize {
    let wanted = usize::try_from(column).unwrap_or(usize::MAX);
    // The first column after the characters so far.
    let mut next = 1;
    for (index, c) in line.char_indices() {
        next += match c {
            '\t' => TAB_WIDTH - (next - 1) % TAB_WIDTH,
            _ => char_width(c),
        };
        if wanted < next {
            return index + 1;
        }
    }
    line.len() + 1
}
