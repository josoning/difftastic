//! Syntax-aware structural diffing, extracted from difftastic 0.72.0.
//!
//! This crate exposes difftastic's analyzer without its command-line
//! interface or terminal renderer. Feed it two versions of a file and it
//! returns changed token spans, line hunks, and language/fallback metadata.
//!
//! # Example
//!
//! ```
//! use std::path::Path;
//! use libdifftastic::{diff_text, DiffOptions};
//!
//! let old = "fn main() { println!(\"hello\"); }\n";
//! let new = "fn main() { println!(\"hello, world\"); }\n";
//! let diff = diff_text(Path::new("main.rs"), old, new, &DiffOptions::default());
//!
//! assert!(diff.has_changes());
//! assert!(!diff.hunks.is_empty());
//! ```

// The upstream source has these lints allowed for readability.
#![allow(renamed_and_removed_lints)]
#![allow(clippy::type_complexity)]
#![allow(clippy::comparison_to_empty)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::if_same_then_else)]
#![allow(clippy::mutable_key_type)]
#![allow(unknown_lints)]
#![allow(clippy::manual_unwrap_or_default)]
#![allow(clippy::implicit_saturating_sub)]
#![allow(clippy::needless_as_bytes)]
#![warn(clippy::str_to_string)]
#![warn(clippy::string_to_string)]
#![warn(clippy::todo)]
#![warn(clippy::dbg_macro)]

#[macro_use]
extern crate log;

mod constants;
mod context;
mod diff;
mod engine;
mod files;
mod hash;
mod hunks;
mod line_parser;
mod lines;
mod options;
mod parse;
mod result;
mod words;

use std::fs;
use std::io;
use std::path::Path;

use crate::files::{guess_content, ProbableFileKind};

pub use crate::options::{
    DiffOptions, DEFAULT_BYTE_LIMIT, DEFAULT_CONTEXT_LINES, DEFAULT_GRAPH_LIMIT,
    DEFAULT_PARSE_ERROR_LIMIT,
};
pub use crate::parse::guess_language::{Language, LanguageOverride};
pub use crate::result::{
    AlignedLine, ChangedToken, DiffHunk, FileDiff, FileFormat, Highlight, TokenChangeKind,
};

/// Analyze two text versions of a file.
///
/// `path` is used to detect the language. The result's byte lengths and
/// `byte_equal` flag refer to the inputs before CR normalization, while token
/// positions refer to the text after CR removal (when [`DiffOptions::strip_cr`]
/// is enabled) and trailing-newline normalization.
///
/// If the inputs are identical after normalization, the result is empty and
/// `syntactic_equal` is `true`.
pub fn diff_text(path: &Path, old_src: &str, new_src: &str, options: &DiffOptions) -> FileDiff {
    engine::diff_text(path, old_src, new_src, options)
}

/// Analyze two byte buffers.
///
/// If both buffers decode as text, this behaves like [`diff_text`]. If either
/// buffer looks binary, the result is a binary `FileDiff` with no token or hunk
/// data; use [`FileDiff::has_changes`] to detect modifications.
pub fn diff_bytes(
    path: &Path,
    old_bytes: &[u8],
    new_bytes: &[u8],
    options: &DiffOptions,
) -> FileDiff {
    match (guess_content(old_bytes), guess_content(new_bytes)) {
        (ProbableFileKind::Text(old_src), ProbableFileKind::Text(new_src)) => {
            engine::diff_text(path, &old_src, &new_src, options)
        }
        _ => {
            let byte_equal = old_bytes == new_bytes;
            FileDiff {
                format: FileFormat::Binary,
                old_tokens: vec![],
                new_tokens: vec![],
                hunks: vec![],
                old_byte_len: old_bytes.len(),
                new_byte_len: new_bytes.len(),
                byte_equal,
                syntactic_equal: byte_equal,
            }
        }
    }
}

/// Read two files and analyze them.
///
/// Language detection uses `new_path`; use [`diff_bytes`] or [`diff_text`] when
/// a separate logical repository path should be used.
pub fn diff_files(old_path: &Path, new_path: &Path, options: &DiffOptions) -> io::Result<FileDiff> {
    let old_bytes = fs::read(old_path)?;
    let new_bytes = fs::read(new_path)?;
    Ok(diff_bytes(new_path, &old_bytes, &new_bytes, options))
}
