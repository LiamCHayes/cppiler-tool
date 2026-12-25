//! Parses GCC's plain text output.
//!
//! GCC prints the context of an error (include chain, enclosing function,
//! template instantiations) before the error, and its notes after it. The
//! parser collects context lines until the diagnostic or note they belong to
//! arrives.
//!
//! GCC leaves out context that hasn't changed since the last diagnostic, so
//! the parser remembers chains and gives them to later diagnostics too.

use std::collections::HashMap;
use std::path::Path;

use crate::diagnostic::{Diagnostic, Frame, Location, Note, Severity};

/// Parses compiler output. Lines that aren't recognized are ignored.
pub fn parse(text: &str) -> Vec<Diagnostic> {
    let mut parser = Parser::default();
    for line in strip_escapes(text).lines() {
        parser.line(line.trim_end());
    }
    parser.finished
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Diagnostic(Severity),
    Note,
}

const MARKERS: [(&str, Kind); 6] = [
    (": fatal error: ", Kind::Diagnostic(Severity::Error)),
    (": error: ", Kind::Diagnostic(Severity::Error)),
    (
        ": internal compiler error: ",
        Kind::Diagnostic(Severity::Error),
    ),
    (
        ": sorry, unimplemented: ",
        Kind::Diagnostic(Severity::Error),
    ),
    (": warning: ", Kind::Diagnostic(Severity::Warning)),
    (": note: ", Kind::Note),
];

/// The "In function" line that GCC prints when the enclosing function changes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Template,
    Other,
}

/// Lines that belong to a diagnostic or note that hasn't arrived yet.
#[derive(Default)]
struct Context {
    include_chain: Vec<Location>,
    origin_chain: Vec<Frame>,
    scope: Option<Scope>,
    raw: Vec<String>,
}

/// The template instantiation that GCC last described.
struct Instantiation {
    file: Option<String>,
    chain: Vec<Frame>,
}

#[derive(Default)]
struct Parser {
    finished: Vec<Diagnostic>,
    context: Context,
    include_chains: HashMap<String, Vec<Location>>,
    instantiation: Option<Instantiation>,
    /// The directories the build tool has entered and not left, innermost last.
    directories: Vec<String>,
}

impl Parser {
    fn line(&mut self, line: &str) {
        if let Some(change) = directory_change(line) {
            self.change_directory(change);
        } else if let Some(location) = include_start(line) {
            // This always begins a new context, so drop any unfinished one.
            self.context = Context::default();
            self.context.include_chain.push(location);
            self.keep_as_context(line);
        } else if !self.context.include_chain.is_empty()
            && let Some(location) = include_continuation(line)
        {
            self.context.include_chain.push(location);
            self.keep_as_context(line);
        } else if let Some((location, kind, message)) = diagnostic_line(line) {
            match kind {
                Kind::Diagnostic(severity) => self.diagnostic(line, severity, location, message),
                Kind::Note => self.note(line, location, message, 0),
            }
        } else if let Some((depth, message)) = bullet(line) {
            self.note(line, None, message, depth);
        } else if let Some(scope) = scope(line) {
            self.context.scope = Some(scope);
            self.keep_as_context(line);
        } else if let Some(frame) = origin_frame(line, self.context.scope) {
            self.context.origin_chain.push(frame);
            self.keep_as_context(line);
        } else if let Some(location) = bare_location(line) {
            self.fill_location(location);
            self.keep(line);
        } else if is_snippet(line) {
            self.keep(line);
        } else if !line.is_empty() {
            // Other build output, so the next diagnostic may be from another file.
            self.instantiation = None;
        }
    }

    fn change_directory(&mut self, change: DirectoryChange) {
        match change {
            DirectoryChange::Enter(path) => {
                // Ninja prints a path relative to where it was started.
                let path = match self.directories.last() {
                    Some(outer) => Path::new(outer).join(path).to_string_lossy().into_owned(),
                    None => path.to_string(),
                };
                self.directories.push(path);
            }
            DirectoryChange::Leave(path) => {
                // Parallel builds can leave directories in a different order.
                if let Some(index) = self.directories.iter().rposition(|open| open == path) {
                    self.directories.remove(index);
                }
            }
        }
        // The same relative path now means a different file.
        self.include_chains.clear();
        self.instantiation = None;
    }

    fn diagnostic(
        &mut self,
        line: &str,
        severity: Severity,
        location: Option<Location>,
        message: &str,
    ) {
        self.keep_as_context(line);
        let context = std::mem::take(&mut self.context);
        let file = location.as_ref().map(|location| location.file.clone());

        let include_chain = self.resolve_include_chain(file.as_deref(), context.include_chain);
        let origin_chain = self.resolve_origin_chain(file, context.scope, context.origin_chain);
        self.finished.push(Diagnostic {
            severity,
            message: message.to_string(),
            location,
            include_chain,
            origin_chain,
            notes: Vec::new(),
            directory: self.directories.last().cloned(),
            raw: context.raw.join("\n"),
        });
    }

    fn note(&mut self, line: &str, location: Option<Location>, message: &str, depth: usize) {
        self.keep_as_context(line);
        let context = std::mem::take(&mut self.context);
        if let Some(location) = &location
            && !context.include_chain.is_empty()
        {
            self.include_chains
                .insert(location.file.clone(), context.include_chain.clone());
        }
        // A note with nothing to belong to is dropped.
        if let Some(parent) = self.finished.last_mut() {
            for raw in &context.raw {
                append_line(&mut parent.raw, raw);
            }
            parent.notes.push(Note {
                message: message.to_string(),
                location,
                depth,
                include_chain: context.include_chain,
                origin_chain: context.origin_chain,
            });
        }
    }

    fn resolve_include_chain(
        &mut self,
        file: Option<&str>,
        printed: Vec<Location>,
    ) -> Vec<Location> {
        let Some(file) = file else {
            return printed;
        };
        if printed.is_empty() {
            return self.include_chains.get(file).cloned().unwrap_or_default();
        }
        self.include_chains
            .insert(file.to_string(), printed.clone());
        printed
    }

    fn resolve_origin_chain(
        &mut self,
        file: Option<String>,
        scope: Option<Scope>,
        printed: Vec<Frame>,
    ) -> Vec<Frame> {
        if printed.is_empty() && scope.is_none() {
            return match &self.instantiation {
                Some(instantiation) if instantiation.file == file => instantiation.chain.clone(),
                _ => Vec::new(),
            };
        }
        // GCC repeats constexpr and inlining steps every time, so only template
        // steps are remembered.
        self.instantiation = (scope == Some(Scope::Template)).then(|| Instantiation {
            file,
            chain: printed.clone(),
        });
        printed
    }

    /// The nested layout prints a location on the line after its message.
    fn fill_location(&mut self, location: Location) {
        let target = match self.context.origin_chain.last_mut() {
            Some(frame) => Some(&mut frame.location),
            None => self
                .finished
                .last_mut()
                .and_then(|diagnostic| diagnostic.notes.last_mut())
                .map(|note| &mut note.location),
        };
        if let Some(target) = target
            && target.is_none()
        {
            *target = Some(location);
        }
    }

    fn keep_as_context(&mut self, line: &str) {
        self.context.raw.push(line.to_string());
    }

    /// Keeps a line with whatever was printed just before it.
    fn keep(&mut self, line: &str) {
        if !self.context.raw.is_empty() {
            self.keep_as_context(line);
        } else if let Some(diagnostic) = self.finished.last_mut() {
            append_line(&mut diagnostic.raw, line);
        }
    }
}

fn append_line(text: &mut String, line: &str) {
    text.push('\n');
    text.push_str(line);
}

enum DirectoryChange<'a> {
    Enter(&'a str),
    Leave(&'a str),
}

/// Such as `make[1]: Entering directory '/home/user/app'`. Ninja and old
/// versions of make open the quote with a backtick.
fn directory_change(line: &str) -> Option<DirectoryChange<'_>> {
    let (program, text) = line.split_once(": ")?;
    if program.contains(' ') {
        return None;
    }
    if let Some(path) = text.strip_prefix("Entering directory ") {
        unquote(path).map(DirectoryChange::Enter)
    } else {
        unquote(text.strip_prefix("Leaving directory ")?).map(DirectoryChange::Leave)
    }
}

fn unquote(text: &str) -> Option<&str> {
    let path = text.strip_prefix(['\'', '`'])?.strip_suffix('\'')?;
    (!path.is_empty()).then_some(path)
}

/// `file:line` or `file:line:column`.
fn parse_location(text: &str) -> Option<Location> {
    let (rest, last) = text.rsplit_once(':')?;
    let last = last.parse().ok()?;
    let with_column = rest
        .rsplit_once(':')
        .and_then(|(file, line)| Some((file, line.parse().ok()?)));
    let (file, line, column) = match with_column {
        Some((file, line)) => (file, line, Some(last)),
        None => (rest, last, None),
    };
    (!file.is_empty()).then(|| Location {
        file: file.to_string(),
        line,
        column,
    })
}

/// A location followed by the `,` or `:` that ends a line in a chain.
fn parse_ended_location(text: &str) -> Option<Location> {
    parse_location(text.strip_suffix([',', ':'])?)
}

fn include_start(line: &str) -> Option<Location> {
    parse_ended_location(line.strip_prefix("In file included from ")?)
}

fn include_continuation(line: &str) -> Option<Location> {
    parse_ended_location(line.trim_start().strip_prefix("from ")?)
}

fn diagnostic_line(line: &str) -> Option<(Option<Location>, Kind, &str)> {
    // The message can contain a marker too, so the first one counts.
    let (start, marker, kind) = MARKERS
        .iter()
        .filter_map(|&(marker, kind)| Some((line.find(marker)?, marker, kind)))
        .min_by_key(|&(start, ..)| start)?;
    let source = &line[..start];
    let message = line[start + marker.len()..].trim();
    match parse_location(source) {
        Some(location) => Some((Some(location), kind, message)),
        None => is_compiler(source).then_some((None, kind, message)),
    }
}

/// Whether a message without a location came from GCC, not make or the linker.
fn is_compiler(program: &str) -> bool {
    let name = program.rsplit('/').next().unwrap_or(program);
    let name = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '-');
    name == "cc1plus" || (!name.contains(' ') && (name.ends_with("g++") || name.ends_with("c++")))
}

/// A note in the nested layout, such as `  • candidate 1: ...`.
fn bullet(line: &str) -> Option<(usize, &str)> {
    let text = line.trim_start_matches(' ');
    let depth = (line.len() - text.len()) / 2;
    let message = text.strip_prefix("• ").or(text.strip_prefix("* "))?;
    (depth > 0).then_some((depth, message.trim()))
}

fn scope(line: &str) -> Option<Scope> {
    if !line.ends_with([':', ',']) {
        return None;
    }
    let text = match line.split_once(": ") {
        Some((_, rest)) if !line.starts_with("In ") => rest,
        _ => line,
    };
    if text.starts_with("In instantiation of ") || text.starts_with("In substitution of ") {
        Some(Scope::Template)
    } else if text.starts_with("In ") || text.starts_with("At ") {
        Some(Scope::Other)
    } else {
        None
    }
}

fn origin_frame(line: &str, scope: Option<Scope>) -> Option<Frame> {
    if let Some(text) = line.trim_start().strip_prefix("inlined from ") {
        let (message, location) = match text.rsplit_once(" at ") {
            Some((function, location)) => (function, parse_ended_location(location)),
            None => (text.trim_end_matches([',', ':']), None),
        };
        return Some(Frame {
            message: format!("inlined from {message}"),
            location,
        });
    }
    // Flat layout: `file:line:column:   required from here`.
    if let Some((source, message)) = line.split_once(":   ")
        && let Some(location) = parse_location(source)
    {
        return Some(Frame {
            message: message.trim().to_string(),
            location: Some(location),
        });
    }
    // Nested layout: the location is on the next line.
    let is_step = line.starts_with("required ") || line.starts_with("recursively required ");
    (scope.is_some() && is_step).then(|| Frame {
        message: line.to_string(),
        location: None,
    })
}

fn bare_location(line: &str) -> Option<Location> {
    parse_location(line.trim_start().strip_suffix(':')?)
}

/// Source lines, underlines and suggested fixes: an optional line number or
/// `+++`, then `|`.
fn is_snippet(line: &str) -> bool {
    line.starts_with(' ')
        && line
            .trim_start_matches(|c: char| c == ' ' || c == '+' || c.is_ascii_digit())
            .starts_with('|')
}

/// Removes terminal color codes and hyperlinks.
fn strip_escapes(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            result.push(c);
            continue;
        }
        match chars.peek() {
            // Color: ESC [ parameters, then a final byte.
            Some('[') => {
                chars.next();
                while let Some(&next) = chars.peek() {
                    if next == '\n' {
                        break;
                    }
                    chars.next();
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            }
            // Hyperlink: ESC ] text, ended by BEL or ESC \.
            Some(']') => {
                while let Some(&next) = chars.peek() {
                    if next == '\n' {
                        break;
                    }
                    chars.next();
                    if next == '\x07' {
                        break;
                    }
                    if next == '\x1b' {
                        chars.next_if_eq(&'\\');
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    result
}
