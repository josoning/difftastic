use std::path::Path;

use libdifftastic::{diff_text, DiffOptions};

fn main() {
    let old = "fn greet(name: &str) {\n    println!(\"hello, {name}\");\n}\n";
    let new = "fn greet(name: &str) {\n    println!(\"hello, {name}!\");\n}\n";

    let diff = diff_text(Path::new("src/greet.rs"), old, new, &DiffOptions::default());

    println!("format: {}", diff.format);
    println!("changes: {}", diff.has_changes());
    println!("old tokens: {:?}", diff.old_tokens);
    println!("new tokens: {:?}", diff.new_tokens);
    println!("hunks: {:#?}", diff.hunks);
}
