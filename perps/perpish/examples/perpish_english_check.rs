//! One-off authoring check: which lore roots are English words?
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_english_check
//! ```
//!
//! Reads the macOS system dictionary. This is a taste pass, not part of the
//! crate; its output is folded into `BLOCKED_ROOTS` in `lexicon.rs`. A hit is a
//! false friend unless its gloss matches the English meaning, so fixed cognates
//! belong in `data/lore_words.psv` rather than in the generated inventory.
//! The dictionary is not exhaustive (it omits some plurals), and a clean run is
//! evidence about familiar forms, not a proof of no collision.

use std::collections::HashSet;
use std::fs;

use perpish::Lexicon;

fn main() {
    let words: HashSet<String> = fs::read_to_string("/usr/share/dict/words")
        .expect("the system dictionary")
        .lines()
        .map(|line| line.trim().to_ascii_lowercase())
        .filter(|word| (3..=6).contains(&word.len()))
        .collect();

    for root in &Lexicon::embedded().lore_roots {
        if words.contains(&root.id) {
            println!("{}|{}", root.id, root.gloss);
        }
    }
}
