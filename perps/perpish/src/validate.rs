//! The final gate: what a token name may look like.
//!
//! Orthography and phonotactics are checked here rather than in the generator,
//! so a future syntax layer or a hand-authored 1/1 can use the same gate.

use crate::phonology::{is_legal_romanization, syllable_count};

pub const MIN_LEN: usize = 4;
pub const MAX_LEN: usize = 12;
pub const MIN_SYLLABLES: usize = 1;
pub const MAX_SYLLABLES: usize = 3;

/// Terms the base name generator must never produce. The first group is
/// orthographic; the second is canon and crypto vocabulary that would either
/// claim a character or break the fiction.
const BANNED_SUBSTRINGS: &[&str] = &[
    "th",
    "dh",
    "kh",
    "gh",
    "q",
    "x",
    "rekt",
    "ngmi",
    "wagmi",
    "fren",
    "kek",
    "degen",
    "coin",
    "vape",
    "herpy",
    "daking",
    "ghost",
    "matriarch",
    "muggle",
    "purl",
    "shady",
];

/// True when a generated name passes the naming gate.
pub fn is_valid(name: &str) -> bool {
    let length = name.len();
    if !(MIN_LEN..=MAX_LEN).contains(&length) {
        return false;
    }
    if !name
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_uppercase())
    {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    if !is_legal_romanization(&lower) {
        return false;
    }
    let syllables = syllable_count(&lower);
    if !(MIN_SYLLABLES..=MAX_SYLLABLES).contains(&syllables) {
        return false;
    }
    if has_long_consonant_run(&lower) {
        return false;
    }
    if BANNED_SUBSTRINGS
        .iter()
        .any(|banned| lower.contains(banned))
    {
        return false;
    }
    true
}

/// Four consonants in a row is where a name stops being sayable. Three is
/// legal because `spl`, `spr`, `str` and `skr` are the sanctioned onsets.
fn has_long_consonant_run(word: &str) -> bool {
    let mut run = 0;
    for byte in word.bytes() {
        if matches!(byte, b'a' | b'e' | b'i' | b'o' | b'u') {
            run = 0;
        } else {
            run += 1;
            if run >= 4 {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_shaped_name() {
        assert!(is_valid("Gubit"));
        assert!(is_valid("Vatagrist"));
        assert!(is_valid("Splikevek"));
    }

    #[test]
    fn refuses_lowercase() {
        assert!(!is_valid("gubit"));
    }

    #[test]
    fn refuses_short_and_long_names() {
        assert!(!is_valid("Gub"));
        assert!(!is_valid("Gubitgubitgubit"));
    }

    #[test]
    fn refuses_four_syllables() {
        assert!(!is_valid("Vatagrista"));
    }

    #[test]
    fn refuses_unpronounceable_runs() {
        assert!(!is_valid("Bbbb"));
        assert!(!is_valid("Gbbbb"));
        assert!(is_valid("Splikevek"));
    }

    #[test]
    fn refuses_reserved_and_crypto_vocabulary() {
        assert!(!is_valid("Vape"));
        assert!(!is_valid("Rektub"));
        assert!(!is_valid("Ngmik"));
    }
}
