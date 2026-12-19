//! Public result types for structural diff analysis.

use std::fmt::Display;

use line_numbers::LineNumber;

use crate::hash::{DftHashMap, DftHashSet};
use crate::hunks::Hunk;
use crate::parse::guess_language::Language;
use crate::parse::syntax::{AtomKind, MatchKind, MatchedPos, StringKind, TokenKind};

/// How the file was analyzed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileFormat {
    /// A tree-sitter language was used for a structural diff.
    SupportedLanguage(Language),
    /// No grammar was available, so the line-oriented fallback was used.
    PlainText,
    /// A grammar was available, but the structural diff fell back to a line diff.
    TextFallback {
        /// Why the fallback was used.
        reason: String,
    },
    /// At least one side was binary.
    Binary,
}

impl Display for FileFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SupportedLanguage(language) => write!(f, "{}", language.name()),
            Self::PlainText => write!(f, "Text"),
            Self::TextFallback { reason } => write!(f, "Text ({reason})"),
            Self::Binary => write!(f, "Binary"),
        }
    }
}

/// Syntax highlighting category assigned by difftastic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Highlight {
    /// Opening or closing delimiters, such as braces and parentheses.
    Delimiter,
    /// Ordinary identifiers, numbers, and text.
    Normal,
    /// String literals.
    String,
    /// Keywords and operators.
    Keyword,
    /// Type names.
    Type,
    /// Comments.
    Comment,
    /// A tree-sitter error node.
    TreeSitterError,
}

/// The kind of a changed token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenChangeKind {
    /// A whole token was added or removed.
    Novel,
    /// A changed word inside a comment or string literal.
    NovelWord,
    /// The unchanged context portion of a changed comment or string literal.
    PartOfNovelItem,
}

/// A changed token span on one side of the diff.
///
/// `line`, `start_col`, and `end_col` describe a zero-based line and byte
/// columns within the line of the text after CR normalization (when enabled).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChangedToken {
    /// Zero-based line number.
    pub line: u32,
    /// Zero-based byte offset of the token start within the line.
    pub start_col: u32,
    /// Zero-based byte offset of the token end within the line.
    pub end_col: u32,
    /// Whether the change is a whole token, a word, or context inside a changed item.
    pub kind: TokenChangeKind,
    /// The syntax-highlighting category of the token.
    pub highlight: Highlight,
}

/// One aligned pair of line numbers in a hunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlignedLine {
    /// Zero-based line in the old file, if present.
    pub old: Option<u32>,
    /// Zero-based line in the new file, if present.
    pub new: Option<u32>,
}

/// A contiguous region of changed lines and surrounding context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffHunk {
    /// Zero-based old-file lines containing changed tokens.
    pub old_novel_lines: Vec<u32>,
    /// Zero-based new-file lines containing changed tokens.
    pub new_novel_lines: Vec<u32>,
    /// Aligned old/new line pairs, including configured context lines.
    pub aligned_lines: Vec<AlignedLine>,
}

/// Result of analyzing one file pair.
#[derive(Debug, Clone)]
pub struct FileDiff {
    /// How the file was analyzed.
    pub format: FileFormat,
    /// Changed tokens on the old side (removals or changed words).
    pub old_tokens: Vec<ChangedToken>,
    /// Changed tokens on the new side (additions or changed words).
    pub new_tokens: Vec<ChangedToken>,
    /// Changed regions, split and merged according to the options.
    pub hunks: Vec<DiffHunk>,
    /// Size of the old input in bytes before normalization.
    pub old_byte_len: usize,
    /// Size of the new input in bytes before normalization.
    pub new_byte_len: usize,
    /// Whether the two inputs have identical bytes before normalization.
    pub byte_equal: bool,
    /// Whether the analysis found no syntactic or line-oriented changes.
    pub syntactic_equal: bool,
}

impl FileDiff {
    /// Whether this diff should be reported as a change.
    ///
    /// Binary files are compared by bytes. Text files are compared by their
    /// structural diff result, matching difftastic's reporting behavior.
    pub fn has_changes(&self) -> bool {
        if matches!(self.format, FileFormat::Binary) {
            !self.byte_equal
        } else {
            !self.syntactic_equal
        }
    }

    /// Whether at least one input was treated as binary.
    pub fn is_binary(&self) -> bool {
        matches!(self.format, FileFormat::Binary)
    }
}

pub(crate) fn changed_tokens(mps: &[MatchedPos]) -> Vec<ChangedToken> {
    let mut tokens: Vec<ChangedToken> = mps
        .iter()
        .filter_map(|mp| {
            let kind = match &mp.kind {
                MatchKind::Novel { .. } => TokenChangeKind::Novel,
                MatchKind::NovelWord { .. } => TokenChangeKind::NovelWord,
                MatchKind::UnchangedPartOfNovelItem { .. } => TokenChangeKind::PartOfNovelItem,
                MatchKind::UnchangedToken { .. } | MatchKind::Ignored { .. } => return None,
            };
            Some(ChangedToken {
                line: mp.pos.line.0,
                start_col: mp.pos.start_col,
                end_col: mp.pos.end_col,
                kind,
                highlight: highlight_from_match(&mp.kind),
            })
        })
        .collect();

    tokens.sort_unstable_by_key(|token| (token.line, token.start_col, token.end_col));
    tokens
}

fn highlight_from_match(kind: &MatchKind) -> Highlight {
    let highlight = match kind {
        MatchKind::Ignored { highlight, .. }
        | MatchKind::UnchangedToken { highlight, .. }
        | MatchKind::Novel { highlight, .. }
        | MatchKind::NovelWord { highlight, .. }
        | MatchKind::UnchangedPartOfNovelItem { highlight, .. } => highlight,
    };

    match highlight {
        TokenKind::Delimiter => Highlight::Delimiter,
        TokenKind::Atom(AtomKind::String(StringKind::StringLiteral)) => Highlight::String,
        TokenKind::Atom(AtomKind::String(StringKind::Text)) => Highlight::Normal,
        TokenKind::Atom(AtomKind::Keyword) => Highlight::Keyword,
        TokenKind::Atom(AtomKind::Comment) => Highlight::Comment,
        TokenKind::Atom(AtomKind::Type) => Highlight::Type,
        TokenKind::Atom(AtomKind::Normal) | TokenKind::Atom(AtomKind::CanIgnore) => {
            Highlight::Normal
        }
        TokenKind::Atom(AtomKind::TreeSitterError) => Highlight::TreeSitterError,
    }
}

pub(crate) fn public_hunks(
    hunks: &[Hunk],
    opposite_to_lhs: &DftHashMap<LineNumber, DftHashSet<LineNumber>>,
    opposite_to_rhs: &DftHashMap<LineNumber, DftHashSet<LineNumber>>,
    max_lhs_src_line: LineNumber,
    max_rhs_src_line: LineNumber,
    context_lines: usize,
) -> Vec<DiffHunk> {
    hunks
        .iter()
        .map(|hunk| {
            let changed_lines = crate::hunks::extract_lines(hunk);
            let aligned = if context_lines == 0 {
                changed_lines
            } else {
                // `add_context` pads by one extra line internally. Compensate
                // here so the public result has exactly `context_lines` lines.
                crate::context::add_context(
                    &changed_lines,
                    opposite_to_lhs,
                    opposite_to_rhs,
                    max_lhs_src_line,
                    max_rhs_src_line,
                    context_lines - 1,
                )
            };

            let mut old_novel_lines: Vec<u32> = hunk.novel_lhs.iter().map(|line| line.0).collect();
            old_novel_lines.sort_unstable();
            let mut new_novel_lines: Vec<u32> = hunk.novel_rhs.iter().map(|line| line.0).collect();
            new_novel_lines.sort_unstable();

            DiffHunk {
                old_novel_lines,
                new_novel_lines,
                aligned_lines: aligned
                    .into_iter()
                    .map(|(old, new)| AlignedLine {
                        old: old.map(|line| line.0),
                        new: new.map(|line| line.0),
                    })
                    .collect(),
            }
        })
        .collect()
}
