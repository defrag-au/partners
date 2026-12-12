//! Perpish phonology and romanization.
//!
//! The inventory is deliberately small and the romanization is ASCII-only:
//! names have to survive a marketplace, a wallet and a spreadsheet. The sound
//! target is clipped and guttural with a lab-clinical edge; `th`, `kh`, `gh`,
//! `dh`, `q` and `x` are excluded because they pull the language toward
//! fantasy or transliteration.

/// Allowed onset clusters. `spl`/`spr`/`str`/`skr` are the only triple onsets.
pub const ONSET_CLUSTERS: &[&str] = &[
    "sk", "sp", "st", "spl", "spr", "str", "skr", "gr", "kr", "tr", "dr", "br", "pr", "fl", "sl",
    "sn", "gl", "kl", "bl", "pl",
];

/// Allowed codas. Stops and liquids lead; nasals are allowed but not dominant.
pub const CODAS: &[&str] = &["k", "t", "p", "g", "d", "b", "m", "n", "ng", "l", "r", "s"];

/// Vowels and diphthongs.
pub const VOWELS: &[&str] = &["a", "e", "i", "o", "u", "ai", "au", "ei", "ou"];

/// True when `word` uses only the romanization Perpish allows.
pub fn is_legal_romanization(word: &str) -> bool {
    if word.is_empty() {
        return false;
    }
    let lower = word.to_ascii_lowercase();
    if !lower.bytes().all(|byte| byte.is_ascii_lowercase()) {
        return false;
    }
    if lower.contains('q') || lower.contains('x') {
        return false;
    }
    for banned in ["th", "dh", "kh", "gh"] {
        if lower.contains(banned) {
            return false;
        }
    }
    // `c` is only legal in `ch`.
    let bytes = lower.as_bytes();
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b'c' && bytes.get(index + 1) != Some(&b'h') {
            return false;
        }
    }
    true
}

/// Count vowel groups, treating adjacent vowels as one syllable.
pub fn syllable_count(word: &str) -> usize {
    let lower = word.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut count = 0;
    let mut index = 0;
    while index < bytes.len() {
        if is_vowel(bytes[index]) {
            count += 1;
            index += 1;
            while index < bytes.len() && is_vowel(bytes[index]) {
                index += 1;
            }
        } else {
            index += 1;
        }
    }
    count
}

fn is_vowel(byte: u8) -> bool {
    matches!(byte, b'a' | b'e' | b'i' | b'o' | b'u')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_legal_alphabet() {
        assert!(is_legal_romanization("splikevek"));
        assert!(is_legal_romanization("mokash"));
        assert!(is_legal_romanization("chub"));
    }

    #[test]
    fn rejects_fantasy_and_transliteration_letters() {
        for word in ["thug", "dhak", "khal", "ghost", "qarn", "xek"] {
            assert!(!is_legal_romanization(word), "{word} should be refused");
        }
    }

    #[test]
    fn rejects_bare_c() {
        assert!(!is_legal_romanization("cog"));
        assert!(is_legal_romanization("chog"));
    }

    #[test]
    fn counts_vowel_groups() {
        assert_eq!(syllable_count("gubit"), 2);
        assert_eq!(syllable_count("vatagrist"), 3);
        assert_eq!(syllable_count("splikevek"), 3);
        assert_eq!(syllable_count("mooket"), 2);
    }
}
