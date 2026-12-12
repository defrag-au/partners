//! How Perpish roots and affixes join.
//!
//! Suffixes attach directly, except that a consonant repeated at the seam is
//! not doubled: `harn` + `na` is `harna`, not `harnna`. Compounds take a
//! linking vowel chosen by the first root's last vowel: `a` after back vowels,
//! `e` after front vowels. The linker is omitted when either side already
//! provides a vowel at the seam. These are the only allomorphy rules a name
//! needs; the same functions can be reused by the future phrase layer.

use crate::lexicon::{Affix, Root};

pub fn suffix(root: &Root, affix: &Affix) -> String {
    suffix_str(&root.id, affix)
}

/// Join an arbitrary base to an affix with the same seam rule as [`suffix`].
/// A name-only root carries no `Root`, but it takes a filing stem the same way
/// a word does.
pub fn suffix_str(base: &str, affix: &Affix) -> String {
    let affix_id = &affix.id;
    let seam = match (base.chars().last(), affix_id.chars().next()) {
        (Some(left), Some(right)) if left == right => &affix_id[right.len_utf8()..],
        _ => affix_id.as_str(),
    };
    format!("{base}{seam}")
}

pub fn compound(first: &Root, second: &Root) -> String {
    let linker = linker(&first.id, &second.id);
    let first_id = &first.id;
    let second_id = &second.id;
    format!("{first_id}{linker}{second_id}")
}

pub fn linker(first: &str, second: &str) -> &'static str {
    if ends_with_vowel(first) || starts_with_vowel(second) {
        ""
    } else if last_vowel_is_front(first) {
        "e"
    } else {
        "a"
    }
}

pub fn gloss(root: &Root, affix: &Affix) -> String {
    let root_gloss = &root.gloss;
    let affix_gloss = &affix.gloss;
    format!("{root_gloss}-{affix_gloss}")
}

pub fn compound_gloss(first: &Root, second: &Root) -> String {
    let first_gloss = &first.gloss;
    let second_gloss = &second.gloss;
    format!("{first_gloss}-{second_gloss}")
}

pub fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn ends_with_vowel(word: &str) -> bool {
    word.chars().last().is_some_and(is_vowel)
}

fn starts_with_vowel(word: &str) -> bool {
    word.chars().next().is_some_and(is_vowel)
}

fn is_vowel(character: char) -> bool {
    matches!(character, 'a' | 'e' | 'i' | 'o' | 'u')
}

fn last_vowel_is_front(word: &str) -> bool {
    word.chars()
        .rev()
        .find(|character| is_vowel(*character))
        .is_some_and(|character| matches!(character, 'e' | 'i'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(id: &str, gloss: &str) -> Root {
        Root {
            id: id.to_string(),
            gloss: gloss.to_string(),
            class: crate::lexicon::RootClass::Body,
            register: crate::lexicon::Register::Common,
            roles: vec!["root".to_string()],
        }
    }

    fn affix(id: &str, gloss: &str) -> Affix {
        Affix {
            id: id.to_string(),
            gloss: gloss.to_string(),
            kind: crate::lexicon::AffixKind::Suffix,
            register: crate::lexicon::Register::Common,
            roles: vec!["dim".to_string()],
        }
    }

    #[test]
    fn suffixes_attach_directly() {
        assert_eq!(
            suffix(&root("gub", "defect"), &affix("it", "little")),
            "gubit"
        );
    }

    #[test]
    fn a_repeated_consonant_at_the_seam_is_not_doubled() {
        assert_eq!(
            suffix(&root("harn", "harness"), &affix("na", "substance")),
            "harna"
        );
        assert_eq!(
            suffix(&root("splik", "splice"), &affix("ku", "vessel")),
            "spliku"
        );
        assert_eq!(
            suffix(&root("klag", "cling"), &affix("gu", "voice")),
            "klagu"
        );
    }

    #[test]
    fn back_vowel_takes_a() {
        assert_eq!(linker("vot", "grist"), "a");
    }

    #[test]
    fn front_vowel_takes_e() {
        assert_eq!(linker("splik", "vek"), "e");
    }

    #[test]
    fn a_vowel_at_the_seam_needs_no_linker() {
        assert_eq!(linker("vek", "ast"), "");
        assert_eq!(linker("vula", "grist"), "");
        assert_eq!(linker("vul", "grist"), "a");
    }

    #[test]
    fn compounds_use_the_linker() {
        assert_eq!(
            compound(&root("vot", "vat"), &root("grist", "grit")),
            "votagrist"
        );
        assert_eq!(
            compound(&root("splik", "splice"), &root("vek", "cell")),
            "splikevek"
        );
    }

    #[test]
    fn glosses_read_as_designer_intent() {
        assert_eq!(
            gloss(&root("gub", "defect"), &affix("it", "little")),
            "defect-little"
        );
        assert_eq!(
            compound_gloss(&root("vot", "vat"), &root("grist", "grit")),
            "vat-grit"
        );
    }

    #[test]
    fn capitalization_touches_only_the_first_letter() {
        assert_eq!(capitalize("gubit"), "Gubit");
        assert_eq!(capitalize("vatagrist"), "Vatagrist");
        assert_eq!(capitalize(""), "");
    }
}
