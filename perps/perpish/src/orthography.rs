//! Orthography — the sign for the relative marker.
//!
//! The relative clause ends in a word written `ʃ` (U+0283, the IPA esh) and
//! spoken `shi`. The sign is the canonical spelling, but a hand-typed `shi` in
//! the marker's place is the same language: [`canonicalize`] rewrites it to the
//! sign, so a text can be typed either way and stored one way.
//!
//! ```rust
//! use perpish::orthography::canonicalize;
//!
//! assert_eq!(
//!     canonicalize("Goltku u brekek shi gubna i plenek."),
//!     "Goltku u brekek ʃ gubna i plenek."
//! );
//! ```

/// The relative-clause marker, written as the IPA esh (U+0283).
pub const MARKER: &str = "ʃ";

/// The spoken form of [`MARKER`], accepted as an alternative input spelling.
pub const SPOKEN: &str = "shi";

/// Rewrite every standalone `shi` to [`MARKER`].
///
/// Words are split on single spaces and rejoined the same way, so spacing is
/// preserved and a longer word containing `shi` (`shikmor`) is untouched.
/// Matching is case-insensitive because a hand-written line may capitalise the
/// marker.
pub fn canonicalize(text: &str) -> String {
    text.split(' ')
        .map(|word| {
            if word.eq_ignore_ascii_case(SPOKEN) {
                MARKER
            } else {
                word
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::{MARKER, canonicalize};

    #[test]
    fn a_typed_shi_becomes_the_sign() {
        assert_eq!(
            canonicalize("Goltku u brekek shi gubna i plenek."),
            "Goltku u brekek ʃ gubna i plenek."
        );
        assert_eq!(
            canonicalize("Goltku u brekek Shi gubna i plenek."),
            "Goltku u brekek ʃ gubna i plenek."
        );
    }

    #[test]
    fn canonical_text_is_unchanged() {
        let canonical = "Goltku u brekek ʃ gubna i plenek.";
        assert_eq!(canonicalize(canonical), canonical);
    }

    #[test]
    fn a_word_containing_shi_is_not_the_marker() {
        assert_eq!(canonicalize("shikmor shi"), "shikmor ʃ");
    }

    #[test]
    fn spacing_is_preserved() {
        assert_eq!(canonicalize("brekek  shi  gubna"), "brekek  ʃ  gubna");
    }

    #[test]
    fn the_marker_is_one_character() {
        assert_eq!(MARKER.chars().count(), 1);
    }
}
