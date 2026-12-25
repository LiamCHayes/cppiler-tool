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
    let has_errors = list::count_errors(&groups) > 0;

    // The build can fail without a compile error, for example at linking. Its
    // output is the only thing that shows why.
    let build_output = list::build_output(&input);
    if interactive && !groups.is_empty() {
        let shown = terminal::run(&mut App::new(groups), &project);
        // Print this even if the list failed, so that the output isn't lost.
        print(&build_output)?;
        shown?;
    } else {
        if !has_errors {
            print(&build_output)?;
        }
        print(list::render(&groups, &project.current_dir).as_bytes())?;
    }
    Ok(if has_errors {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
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

fn print(text: &[u8]) -> io::Result<()> {
    match io::stdout().write_all(text) {
        // The reader stopped early, as in `cppiler | head`.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}
