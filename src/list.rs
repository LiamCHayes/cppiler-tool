//! Formats diagnostics as plain text.

use std::path::Path;

use crate::diagnostic::Severity;
use crate::model::{Group, Target};

/// The whole list, followed by the number of errors and warnings. Paths inside
/// `current_dir` are shortened.
pub fn render(groups: &[Group], current_dir: &Path) -> String {
    if groups.is_empty() {
        return "No GCC errors or warnings found.\n".to_string();
    }
    let mut text = String::new();
    for group in groups {
        text.push_str(&entry(group, current_dir));
        text.push('\n');
    }
    text.push_str(&totals(groups));
    text.push('\n');
    text
}

/// Everything the build printed, ending with a newline so that whatever comes
/// next starts on its own line.
pub fn build_output(input: &[u8]) -> Vec<u8> {
    let mut text = input.to_vec();
    if !text.is_empty() && !text.ends_with(b"\n") {
        text.push(b'\n');
    }
    text
}

/// Such as `2 errors, 1 warning`.
pub(crate) fn totals(groups: &[Group]) -> String {
    let errors = count_errors(groups);
    let warnings = groups.len() - errors;
    format!(
        "{}, {}",
        plural(errors, "error"),
        plural(warnings, "warning")
    )
}

pub fn count_errors(groups: &[Group]) -> usize {
    groups
        .iter()
        .filter(|group| group.diagnostic.severity == Severity::Error)
        .count()
}

fn entry(group: &Group, current_dir: &Path) -> String {
    let severity = match group.diagnostic.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };
    let mut text = format!("{severity}: {}", group.diagnostic.message);
    if group.count > 1 {
        text.push_str(&format!(" ({} times)", group.count));
    }
    text.push('\n');
    if let Some(target) = &group.line_to_open {
        text.push_str(&format!("  {}\n", position(target, current_dir)));
    }
    if let Some(location) = &group.location
        && group.line_to_open.as_ref() != Some(location)
    {
        text.push_str(&format!(
            "  reported in {}\n",
            position(location, current_dir)
        ));
    }
    let notes = group.diagnostic.notes.len();
    if notes > 0 {
        text.push_str(&format!("  {}\n", plural(notes, "note")));
    }
    text
}

/// `path:line:column`, with a shorter path inside `current_dir`.
pub(crate) fn position(target: &Target, current_dir: &Path) -> String {
    let path = target
        .path
        .strip_prefix(current_dir)
        .unwrap_or(&target.path)
        .display();
    match target.column {
        Some(column) => format!("{path}:{}:{column}", target.line),
        None => format!("{path}:{}", target.line),
    }
}

fn plural(count: usize, word: &str) -> String {
    let ending = if count == 1 { "" } else { "s" };
    format!("{count} {word}{ending}")
}
