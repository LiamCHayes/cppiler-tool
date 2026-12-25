//! Types shared by every component.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity {
    Error,
    Warning,
}

/// A position as GCC printed it. Relative paths start from
/// [`Diagnostic::directory`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Location {
    pub file: String,
    pub line: u32,
    pub column: Option<u32>,
}

/// One step between an error and the code that caused it, such as
/// "required from here" or "inlined from".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub message: String,
    pub location: Option<Location>,
}

/// Extra detail that GCC attached to a diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub message: String,
    pub location: Option<Location>,
    /// Nesting level. Always 0 in the flat layout.
    pub depth: usize,
    pub include_chain: Vec<Location>,
    pub origin_chain: Vec<Frame>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    /// `None` when the compiler itself failed, for example on a bad option.
    pub location: Option<Location>,
    /// The `#include` lines that led to this file, nearest first.
    pub include_chain: Vec<Location>,
    /// The template, `constexpr` or inlining steps that led here, nearest first.
    pub origin_chain: Vec<Frame>,
    pub notes: Vec<Note>,
    /// The directory the build tool said it was in. `None` when it didn't say.
    pub directory: Option<String>,
    /// GCC's text for this diagnostic and its notes, without color codes.
    /// Chains that GCC printed only for an earlier diagnostic aren't in it.
    pub raw: String,
}
