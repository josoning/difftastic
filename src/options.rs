//! Configuration for structural diffing.

use crate::parse::guess_language::LanguageOverride;

/// Default maximum input size, in bytes, before falling back to a line diff.
pub const DEFAULT_BYTE_LIMIT: usize = 1_000_000;
/// Default maximum number of graph vertices before falling back to a line diff.
pub const DEFAULT_GRAPH_LIMIT: usize = 3_000_000;
/// Default maximum number of tree-sitter parse errors before falling back to a line diff.
pub const DEFAULT_PARSE_ERROR_LIMIT: usize = 0;
/// Default number of unchanged lines kept around each hunk.
pub const DEFAULT_CONTEXT_LINES: usize = 3;

/// Options controlling structural diffing.
///
/// The defaults follow the safe defaults used by difftastic's command-line
/// interface: CRLF line endings are normalized, parse errors cause a line diff
/// fallback, and hunks include three lines of context.
#[derive(Debug, Clone)]
pub struct DiffOptions {
    /// Maximum number of graph vertices before falling back to a line diff.
    pub graph_limit: usize,
    /// Maximum size of either input, in bytes, before falling back to a line diff.
    pub byte_limit: usize,
    /// Maximum number of parse errors tolerated before falling back to a line diff.
    /// A value of zero falls back on any parse error.
    pub parse_error_limit: usize,
    /// Ignore comments when deciding whether the two inputs differ.
    pub ignore_comments: bool,
    /// Remove `\r` characters before diffing.
    pub strip_cr: bool,
    /// Number of unchanged lines included around each hunk.
    pub context_lines: usize,
    /// Force a language instead of detecting it from the path and contents.
    pub language_override: Option<LanguageOverride>,
}

impl Default for DiffOptions {
    fn default() -> Self {
        Self {
            graph_limit: DEFAULT_GRAPH_LIMIT,
            byte_limit: DEFAULT_BYTE_LIMIT,
            parse_error_limit: DEFAULT_PARSE_ERROR_LIMIT,
            ignore_comments: false,
            strip_cr: true,
            context_lines: DEFAULT_CONTEXT_LINES,
            language_override: None,
        }
    }
}
