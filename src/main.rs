use std::env;
use std::io::{self, ErrorKind, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use cppiler::model::{group, sort};
use cppiler::parser::parse;
use cppiler::{list, project};

fn main() -> io::Result<ExitCode> {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;

    let diagnostics = parse(&String::from_utf8_lossy(&input));
    let project = project::find(env::current_dir()?, &diagnostics, Path::exists);
    let mut groups = group(diagnostics, &project);
    sort(&mut groups);

    let text = list::render(&groups, &project.current_dir);
    match io::stdout().write_all(text.as_bytes()) {
        // The reader stopped early, as in `cppiler | head`.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => {}
        result => result?,
    }
    Ok(if list::count_errors(&groups) > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}
