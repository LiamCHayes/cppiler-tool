//! Describes one diagnostic in full, for the clipboard and the interactive list.

use crate::diagnostic::{Diagnostic, Location, Severity};
use crate::list::position;
use crate::model::{Group, Project};

/// How many lines to copy on each side of the line that opens.
const CONTEXT: usize = 5;

/// The text to copy: the error, where it is, the chains that led to it, and the
/// code around the line that opens. `source` is the text of the file that
/// opens, or `None` if it can't be read.
pub fn clipboard_text(group: &Group, project: &Project, source: Option<&str>) -> String {
    let severity = match group.diagnostic.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };
    let mut text = format!("{severity}: {}\n", group.diagnostic.message);
    for line in trail(group, project) {
        text.push_str(&format!("  {line}\n"));
    }
    if let Some(target) = &group.line_to_open
        && let Some(code) = source.and_then(|source| code_around(source, target.line))
    {
        let position = position(target, &project.current_dir);
        text.push_str(&format!("\nCode at {position}:\n{code}"));
    }
    text
}

/// The line to open, where the error was reported if that is somewhere else,
/// and the include and template chains.
pub(crate) fn trail(group: &Group, project: &Project) -> Vec<String> {
    let diagnostic = &group.diagnostic;
    let mut lines = Vec::new();
    if let Some(target) = &group.line_to_open {
        lines.push(position(target, &project.current_dir));
    }
    if let Some(location) = &group.location
        && group.line_to_open.as_ref() != Some(location)
    {
        let position = position(location, &project.current_dir);
        lines.push(format!("reported in {position}"));
    }
    for location in &diagnostic.include_chain {
        let place = place(location, diagnostic, project);
        lines.push(format!("included from {place}"));
    }
    for frame in &diagnostic.origin_chain {
        let location = frame.location.as_ref();
        lines.push(with_place(&frame.message, location, diagnostic, project));
    }
    lines
}

/// `message (path:line:column)`, or only the message without a location.
pub(crate) fn with_place(
    message: &str,
    location: Option<&Location>,
    diagnostic: &Diagnostic,
    project: &Project,
) -> String {
    match location {
        Some(location) => format!("{message} ({})", place(location, diagnostic, project)),
        None => message.to_string(),
    }
}

fn place(location: &Location, diagnostic: &Diagnostic, project: &Project) -> String {
    let target = project.resolve(location, diagnostic);
    position(&target, &project.current_dir)
}

/// The numbered lines around `line`, which is marked with `>`. `None` if the
/// file doesn't have that line, for example because it changed since the build.
fn code_around(source: &str, line: u32) -> Option<String> {
    let index = usize::try_from(line).ok()?.checked_sub(1)?;
    source.lines().nth(index)?;
    let first = index.saturating_sub(CONTEXT);
    let shown: Vec<_> = source
        .lines()
        .enumerate()
        .skip(first)
        .take(index - first + 1 + CONTEXT)
        .collect();
    let width = shown.last()?.0.saturating_add(1).to_string().len();
    let lines = shown.into_iter().map(|(other, code)| {
        let marker = if other == index { '>' } else { ' ' };
        let text = format!("{marker} {:>width$} | {code}", other + 1);
        format!("{}\n", text.trim_end())
    });
    Some(lines.collect())
}
