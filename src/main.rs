use std::env;
use std::io::{self, ErrorKind, IsTerminal, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use cppiler::app::App;
use cppiler::model::{group, sort};
use cppiler::parser::parse;
use cppiler::{list, project, terminal};

fn main() -> io::Result<ExitCode> {
    let interactive = io::stdout().is_terminal();
    let input = read_input(interactive)?;

    let diagnostics = parse(&String::from_utf8_lossy(&input));
    let project = project::find(env::current_dir()?, &diagnostics, Path::exists);
    let mut groups = group(diagnostics, &project);
    sort(&mut groups);
    let status = if list::count_errors(&groups) > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    };

    if interactive && !groups.is_empty() {
        terminal::run(&mut App::new(groups), &project)?;
    } else {
        print(&list::render(&groups, &project.current_dir))?;
    }
    Ok(status)
}

/// Reads all of stdin. The build can take a while, so this says that it's
/// waiting if `show_progress` is set and someone can see it.
fn read_input(show_progress: bool) -> io::Result<Vec<u8>> {
    let mut stderr = io::stderr();
    let show_progress = show_progress && stderr.is_terminal() && !io::stdin().is_terminal();
    if show_progress {
        write!(stderr, "Waiting for the build...")?;
    }
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    if show_progress {
        // Back to the start of the line, then erase it.
        write!(stderr, "\r\x1b[K")?;
    }
    Ok(input)
}

fn print(text: &str) -> io::Result<()> {
    match io::stdout().write_all(text.as_bytes()) {
        // The reader stopped early, as in `cppiler | head`.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}
