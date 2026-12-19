use std::path::Path;

use libdifftastic::{diff_bytes, diff_text, DiffOptions, FileFormat, Language, LanguageOverride};

#[test]
fn detects_structural_rust_change() {
    let old = "fn main() {\n    let value = 1;\n}\n";
    let new = "fn main() {\n    let value = 2;\n}\n";

    let diff = diff_text(Path::new("src/main.rs"), old, new, &DiffOptions::default());

    assert_eq!(diff.format, FileFormat::SupportedLanguage(Language::Rust));
    assert!(diff.has_changes());
    assert!(!diff.old_tokens.is_empty());
    assert!(!diff.new_tokens.is_empty());
    assert!(!diff.hunks.is_empty());
}

#[test]
fn ignores_whitespace_only_changes() {
    let old = "fn main() {\n    let value = 1;\n}\n";
    let new = "fn main(){let value=1;}\n";

    let diff = diff_text(Path::new("src/main.rs"), old, new, &DiffOptions::default());

    assert!(!diff.has_changes());
    assert!(diff.syntactic_equal);
    assert!(diff.hunks.is_empty());
    assert!(diff.old_tokens.is_empty());
    assert!(diff.new_tokens.is_empty());
}

#[test]
fn crlf_normalization_can_suppress_changes() {
    let old = "fn main() {\r\n}\r\n";
    let new = "fn main() {\n}\n";

    let diff = diff_text(Path::new("src/main.rs"), old, new, &DiffOptions::default());

    assert!(!diff.has_changes());
    assert!(!diff.byte_equal);
}

#[test]
fn plain_text_override_uses_line_diff() {
    let options = DiffOptions {
        language_override: Some(LanguageOverride::PlainText),
        ..DiffOptions::default()
    };
    let diff = diff_text(
        Path::new("src/main.rs"),
        "fn main() { let value = 1; }\n",
        "fn main() { let value = 2; }\n",
        &options,
    );

    assert_eq!(diff.format, FileFormat::PlainText);
    assert!(diff.has_changes());
    assert!(!diff.hunks.is_empty());
}

#[test]
fn ignore_comments_option() {
    let old = "fn main() {\n    // before\n    let value = 1;\n}\n";
    let new = "fn main() {\n    // after\n    let value = 1;\n}\n";

    let normal = diff_text(Path::new("src/main.rs"), old, new, &DiffOptions::default());
    assert!(normal.has_changes());

    let options = DiffOptions {
        ignore_comments: true,
        ..DiffOptions::default()
    };
    let ignored = diff_text(Path::new("src/main.rs"), old, new, &options);
    assert!(!ignored.has_changes());
}

#[test]
fn binary_inputs_report_byte_changes() {
    let png_a = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00];
    let png_b = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x01];

    let diff = diff_bytes(
        Path::new("image.png"),
        &png_a,
        &png_b,
        &DiffOptions::default(),
    );

    assert_eq!(diff.format, FileFormat::Binary);
    assert!(diff.has_changes());
    assert!(diff.old_tokens.is_empty());
    assert!(diff.new_tokens.is_empty());
    assert!(diff.hunks.is_empty());
}

#[test]
fn language_lookup_by_name() {
    assert_eq!(Language::from_name("rust"), Some(Language::Rust));
    assert_eq!(
        Language::from_name("JavaScript"),
        Some(Language::JavaScript)
    );
    assert_eq!(Language::from_name("not-a-language"), None);
    assert_eq!(
        LanguageOverride::from_name("text"),
        Some(LanguageOverride::PlainText)
    );
    assert!(Language::all().contains(&Language::Python));
}
