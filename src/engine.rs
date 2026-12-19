//! Core structural diff pipeline shared by all public entry points.

use std::path::Path;

use typed_arena::Arena;

use crate::constants::Side;
use crate::context::opposite_positions;
use crate::diff::changes::ChangeMap;
use crate::diff::shortest_path::{mark_syntax, ExceededGraphLimit};
use crate::diff::sliders::fix_all_sliders;
use crate::diff::unchanged;
use crate::hunks::{matched_pos_to_hunks, merge_adjacent};
use crate::line_parser;
use crate::lines::MaxLine;
use crate::options::DiffOptions;
use crate::parse::guess_language::{guess, Language, LanguageOverride};
use crate::parse::syntax::{self, init_next_prev};
use crate::parse::tree_sitter_parser as tsp;
use crate::result::{changed_tokens, public_hunks, FileDiff, FileFormat};

fn resolve_language(
    path: &Path,
    src_for_guessing: &str,
    options: &DiffOptions,
) -> Option<Language> {
    match options.language_override {
        Some(LanguageOverride::Language(language)) => Some(language),
        Some(LanguageOverride::PlainText) => None,
        None => guess(path, src_for_guessing, &[]),
    }
}

fn normalize(mut src: String, strip_cr: bool) -> String {
    if strip_cr {
        src.retain(|c| c != '\r');
    }
    // Ensure both sides end with a newline, so a missing trailing newline
    // does not look like a content change.
    if !src.is_empty() && !src.ends_with('\n') {
        src.push('\n');
    }
    src
}

fn parse_error_location(
    first_error_pos: Option<(line_numbers::LineNumber, usize, Side)>,
) -> String {
    match first_error_pos {
        Some((line, column, Side::Left)) => {
            format!(", first at {}:{} in initial file", line.display(), column)
        }
        Some((line, column, Side::Right)) => format!(", first at {}:{}", line.display(), column),
        None => String::new(),
    }
}

/// Diff two already-decoded text inputs.
///
/// `path` is used only to detect the language. Returned spans refer to the
/// input text after CR removal (when enabled) and trailing-newline
/// normalization.
pub(crate) fn diff_text(
    path: &Path,
    old_src: &str,
    new_src: &str,
    options: &DiffOptions,
) -> FileDiff {
    let old_byte_len = old_src.len();
    let new_byte_len = new_src.len();
    let byte_equal = old_src == new_src;

    let lhs_src = normalize(old_src.to_owned(), options.strip_cr);
    let rhs_src = normalize(new_src.to_owned(), options.strip_cr);

    let guess_src = if rhs_src.is_empty() {
        lhs_src.as_str()
    } else {
        rhs_src.as_str()
    };
    let language = resolve_language(path, guess_src, options);

    if lhs_src == rhs_src {
        let format = match language {
            Some(language) => FileFormat::SupportedLanguage(language),
            None => FileFormat::PlainText,
        };
        return FileDiff {
            format,
            old_tokens: vec![],
            new_tokens: vec![],
            hunks: vec![],
            old_byte_len,
            new_byte_len,
            byte_equal,
            syntactic_equal: true,
        };
    }

    let lang_config = language.map(|language| (language, tsp::from_language(language)));

    let (format, lhs_positions, rhs_positions) = match lang_config {
        None => {
            let (lhs_positions, rhs_positions) =
                line_parser::change_positions(lhs_src.as_str(), rhs_src.as_str());
            (FileFormat::PlainText, lhs_positions, rhs_positions)
        }
        Some((language, config)) => {
            let arena = Arena::new();
            match tsp::to_tree_with_limit(options, config, lhs_src.as_str(), rhs_src.as_str()) {
                Ok((lhs_tree, rhs_tree)) => match tsp::to_syntax_with_limit(
                    lhs_src.as_str(),
                    rhs_src.as_str(),
                    &lhs_tree,
                    &rhs_tree,
                    &arena,
                    config,
                    options,
                ) {
                    Ok((lhs, rhs)) => {
                        let mut change_map = ChangeMap::default();
                        let possibly_changed =
                            unchanged::mark_unchanged(&lhs, &rhs, &mut change_map);
                        let mut exceeded_graph_limit = false;

                        for (lhs_section_nodes, rhs_section_nodes) in possibly_changed {
                            init_next_prev(&lhs_section_nodes);
                            init_next_prev(&rhs_section_nodes);

                            match mark_syntax(
                                lhs_section_nodes.first().copied(),
                                rhs_section_nodes.first().copied(),
                                &mut change_map,
                                options.graph_limit,
                            ) {
                                Ok(()) => {}
                                Err(ExceededGraphLimit {}) => {
                                    exceeded_graph_limit = true;
                                    break;
                                }
                            }
                        }

                        if exceeded_graph_limit {
                            let (lhs_positions, rhs_positions) =
                                line_parser::change_positions(lhs_src.as_str(), rhs_src.as_str());
                            (
                                FileFormat::TextFallback {
                                    reason: "graph limit exceeded".to_owned(),
                                },
                                lhs_positions,
                                rhs_positions,
                            )
                        } else {
                            fix_all_sliders(language, &lhs, &mut change_map);
                            fix_all_sliders(language, &rhs, &mut change_map);

                            let mut lhs_positions = syntax::change_positions(&lhs, &change_map);
                            let mut rhs_positions = syntax::change_positions(&rhs, &change_map);

                            if options.ignore_comments {
                                let lhs_comments =
                                    tsp::comment_positions(&lhs_tree, lhs_src.as_str(), config);
                                lhs_positions.extend(lhs_comments);

                                let rhs_comments =
                                    tsp::comment_positions(&rhs_tree, rhs_src.as_str(), config);
                                rhs_positions.extend(rhs_comments);
                            }

                            (
                                FileFormat::SupportedLanguage(language),
                                lhs_positions,
                                rhs_positions,
                            )
                        }
                    }
                    Err(tsp::ExceededParseErrorLimit {
                        error_count,
                        first_error_pos,
                    }) => {
                        let location = parse_error_location(first_error_pos);
                        let format = FileFormat::TextFallback {
                            reason: format!(
                                "{error_count} {} parse error{} exceeded parse error limit{}",
                                language.name(),
                                if error_count == 1 { "" } else { "s" },
                                location,
                            ),
                        };
                        let (lhs_positions, rhs_positions) =
                            line_parser::change_positions(lhs_src.as_str(), rhs_src.as_str());
                        (format, lhs_positions, rhs_positions)
                    }
                },
                Err(tsp::ExceededByteLimit(num_bytes)) => {
                    let format = FileFormat::TextFallback {
                        reason: format!("{num_bytes} bytes exceeded byte limit"),
                    };
                    let (lhs_positions, rhs_positions) =
                        line_parser::change_positions(lhs_src.as_str(), rhs_src.as_str());
                    (format, lhs_positions, rhs_positions)
                }
            }
        }
    };

    let opposite_to_lhs = opposite_positions(&lhs_positions);
    let opposite_to_rhs = opposite_positions(&rhs_positions);

    let hunks = matched_pos_to_hunks(&lhs_positions, &rhs_positions);
    let hunks = merge_adjacent(
        &hunks,
        &opposite_to_lhs,
        &opposite_to_rhs,
        lhs_src.max_line(),
        rhs_src.max_line(),
        options.context_lines,
    );
    let syntactic_equal = hunks.is_empty();

    let result_hunks = public_hunks(
        &hunks,
        &opposite_to_lhs,
        &opposite_to_rhs,
        lhs_src.max_line(),
        rhs_src.max_line(),
        options.context_lines,
    );

    FileDiff {
        format,
        old_tokens: changed_tokens(&lhs_positions),
        new_tokens: changed_tokens(&rhs_positions),
        hunks: result_hunks,
        old_byte_len,
        new_byte_len,
        byte_equal,
        syntactic_equal,
    }
}
