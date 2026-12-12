//! Clone names: an invented Perpish base name plus a four-character
//! hexadecimal clone label.
//!
//! [`PerpishCloneBook`] is the token strategy: the base is invented by the
//! Perpish generator, the code is the individual's clone label. The name can
//! repeat like a clone line; the code is unique, uppercase hex, and drawn from
//! a seeded permutation of the 65,536 possible codes, so it never reveals mint
//! order. Kryten 2X4B-523P is the reference; ours is `Muglet 2F4B`.
//!
//! [`CloneNameBook`] is the earlier human-name experiment: the same code pool
//! with a curated gender-neutral base list in `data/base_names.psv`.
//!
//! Codes are assigned in call order from the shuffled pool. Call [`name_for`]
//! in the final token order, after binning, so the same plan and seed reproduce
//! the same names.

use std::collections::HashSet;
use std::fmt;
use std::sync::LazyLock;

use crate::naming::{NameOrigin, TokenNameGenerator};
use crate::rng::{Rng, mix};

/// Embedded human base-name list for the alternate [`CloneNameBook`] path.
pub const BASE_NAMES_PSV: &str = include_str!("../data/base_names.psv");

/// Four hex digits: 0..=0xFFFF.
pub const CODE_SPACE: usize = 1 << 16;

const MAX_NAME_DRAWS: usize = 64;

/// A full clone name, its base and its individual code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloneName {
    /// Marketplace-facing full name, e.g. `Muglet 2F4B`.
    pub value: String,
    /// The invented or human base name, e.g. `Muglet`.
    pub base: String,
    /// The four-character uppercase hex qualifier, e.g. `2F4B`.
    pub code: String,
}

/// An invented label, whether the lab filed it, and where the base came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    /// The label itself, e.g. `Splekanu`, or the unfiled `Splek` / `Vaktik`.
    pub value: String,
    /// False for the bare share: the lab never logged a class for it, so there
    /// is nothing to file it under.
    pub filed: bool,
    /// A word with a gloss, or a name-only stem with none.
    pub origin: NameOrigin,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CloneError {
    /// Every code in the 65,536 space has been dealt.
    Exhausted,
    /// Every unfiled base is already carried by a Perp. The unfiled share has
    /// to stay under the size of the root plus name-root inventory.
    UnfiledExhausted,
    /// The human base list is empty.
    NoBaseNames,
    /// The Perpish generator could not produce a name.
    NoName,
    /// A human base name is not title-case ASCII or is outside the length range.
    InvalidBaseName { line: usize, name: String },
    /// The same human base name appears more than once.
    DuplicateBaseName { line: usize, name: String },
}

impl fmt::Display for CloneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exhausted => write!(f, "all {CODE_SPACE} clone codes are assigned"),
            Self::UnfiledExhausted => {
                write!(f, "every unfiled base is already carried by a Perp")
            }
            Self::NoBaseNames => write!(f, "the base name list is empty"),
            Self::NoName => write!(f, "the Perpish generator produced no name"),
            Self::InvalidBaseName { line, name } => {
                write!(
                    f,
                    "base name line {line}: `{name}` is not a title-case ASCII name"
                )
            }
            Self::DuplicateBaseName { line, name } => {
                write!(f, "base name line {line}: duplicate `{name}`")
            }
        }
    }
}

impl std::error::Error for CloneError {}

/// A shuffled pool of integers, dealt in call order.
#[derive(Debug)]
pub(crate) struct CodePool {
    codes: Vec<u32>,
    next: usize,
}

impl CodePool {
    fn new(seed: u64) -> Self {
        Self::with_len(seed, CODE_SPACE as u32)
    }

    /// A shuffled pool over `0..len`. The clone label uses `CODE_SPACE`; a
    /// designation serial uses [`SERIAL_SPACE`](crate::designation::SERIAL_SPACE).
    pub(crate) fn with_len(seed: u64, len: u32) -> Self {
        let mut codes: Vec<u32> = (0..len).collect();
        let mut rng = Rng::new(seed);
        for index in (1..codes.len()).rev() {
            let swap = rng.index(index + 1);
            codes.swap(index, swap);
        }
        Self { codes, next: 0 }
    }

    pub(crate) fn take(&mut self) -> Option<u32> {
        let code = *self.codes.get(self.next)?;
        self.next += 1;
        Some(code)
    }

    pub(crate) fn remaining(&self) -> usize {
        self.codes.len().saturating_sub(self.next)
    }
}

/// The token strategy: an invented Perpish name plus a clone label.
#[derive(Debug)]
pub struct PerpishCloneBook {
    seed: u64,
    generator: TokenNameGenerator,
    pool: CodePool,
}

impl PerpishCloneBook {
    pub fn new(seed: u64) -> Self {
        Self::with_generator(seed, TokenNameGenerator::embedded())
    }

    pub fn with_generator(seed: u64, generator: TokenNameGenerator) -> Self {
        Self {
            seed,
            generator,
            pool: CodePool::new(seed),
        }
    }

    /// The next invented clone name. `key` selects the name; the code is dealt
    /// from the shuffled pool, so call order decides the label.
    pub fn name_for(&mut self, key: &str) -> Result<CloneName, CloneError> {
        if self.pool.remaining() == 0 {
            return Err(CloneError::Exhausted);
        }
        let base = self.invented_label(key).ok_or(CloneError::NoName)?.value;
        let code_value = self.pool.take().expect("pool checked above");
        let code = format!("{code_value:04X}");
        let value = format!("{base} {code}");
        Ok(CloneName { value, base, code })
    }

    /// Codes still available in the pool.
    pub fn remaining(&self) -> usize {
        self.pool.remaining()
    }

    /// The invented base for `key`, without dealing a clone label.
    ///
    /// The designation path supplies its own serial and role, so it uses this
    /// rather than [`name_for`](Self::name_for) and never consumes the label
    /// pool.
    pub fn base_for(&self, key: &str) -> Result<String, CloneError> {
        self.label_for(key).map(|label| label.value)
    }

    /// The invented label for `key`, and whether the lab filed it.
    ///
    /// `filed == false` is the bare-root share: the lab never logged a class,
    /// so the label is the Low form and there is no role to file it under.
    pub fn label_for(&self, key: &str) -> Result<Label, CloneError> {
        self.invented_label(key).ok_or(CloneError::NoName)
    }

    fn invented_label(&self, key: &str) -> Option<Label> {
        let base_key = mix(self.seed, key);
        for attempt in 0..MAX_NAME_DRAWS {
            let seed = base_key.wrapping_add((attempt as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut rng = Rng::new(seed);
            if let Some(name) = self.generator.draw(&mut rng) {
                return Some(Label {
                    filed: name.filed,
                    origin: name.origin,
                    value: name.value,
                });
            }
        }
        None
    }
}

/// The earlier path: a curated gender-neutral human name plus a clone label.
#[derive(Debug)]
pub struct CloneNameBook {
    seed: u64,
    bases: Vec<String>,
    pool: CodePool,
}

impl CloneNameBook {
    /// Use the embedded human base list.
    pub fn new(seed: u64) -> Self {
        Self::with_bases(seed, BASE_NAMES.clone()).expect("embedded base names are valid")
    }

    /// Use a caller-supplied base list. The list is validated rather than
    /// trusted, so a bad data edit fails at construction.
    pub fn with_bases(seed: u64, bases: Vec<String>) -> Result<Self, CloneError> {
        if bases.is_empty() {
            return Err(CloneError::NoBaseNames);
        }
        let mut seen = HashSet::new();
        for (index, base) in bases.iter().enumerate() {
            if !is_base_name(base) {
                return Err(CloneError::InvalidBaseName {
                    line: index + 1,
                    name: base.clone(),
                });
            }
            if !seen.insert(base.clone()) {
                return Err(CloneError::DuplicateBaseName {
                    line: index + 1,
                    name: base.clone(),
                });
            }
        }

        Ok(Self {
            seed,
            bases,
            pool: CodePool::new(seed),
        })
    }

    /// The next human clone name. `key` selects the line; the code is dealt
    /// from the shuffled pool.
    pub fn name_for(&mut self, key: &str) -> Result<CloneName, CloneError> {
        let Some(code_value) = self.pool.take() else {
            return Err(CloneError::Exhausted);
        };
        let base_index = (mix(self.seed, key) % self.bases.len() as u64) as usize;
        let base = self.bases[base_index].clone();
        let code = format!("{code_value:04X}");
        let value = format!("{base} {code}");
        Ok(CloneName { value, base, code })
    }

    /// Codes still available in the pool.
    pub fn remaining(&self) -> usize {
        self.pool.remaining()
    }

    /// How many base lines the book can draw from.
    pub fn base_count(&self) -> usize {
        self.bases.len()
    }
}

fn is_base_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_uppercase()
        && chars.all(|character| character.is_ascii_lowercase())
        && (2..=12).contains(&name.len())
}

fn parse_base_names(src: &str) -> Result<Vec<String>, CloneError> {
    let mut names = Vec::new();
    let mut seen = HashSet::new();
    for (index, line) in src.lines().enumerate() {
        let line_no = index + 1;
        let name = line.trim();
        if name.is_empty() || name.starts_with('#') {
            continue;
        }
        if !is_base_name(name) {
            return Err(CloneError::InvalidBaseName {
                line: line_no,
                name: name.to_string(),
            });
        }
        if !seen.insert(name.to_string()) {
            return Err(CloneError::DuplicateBaseName {
                line: line_no,
                name: name.to_string(),
            });
        }
        names.push(name.to_string());
    }
    if names.is_empty() {
        return Err(CloneError::NoBaseNames);
    }
    Ok(names)
}

static BASE_NAMES: LazyLock<Vec<String>> = LazyLock::new(|| {
    parse_base_names(BASE_NAMES_PSV)
        .unwrap_or_else(|error| panic!("perpish base names failed to load: {error}"))
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate;

    #[test]
    fn base_names_are_unique_and_shaped() {
        assert!(BASE_NAMES.len() >= 100);
        let mut seen = HashSet::new();
        for name in BASE_NAMES.iter() {
            assert!(is_base_name(name), "{name} is not a valid base name");
            assert!(seen.insert(name.clone()), "{name} is duplicated");
        }
    }

    #[test]
    fn five_thousand_invented_names_are_unique() {
        let mut book = PerpishCloneBook::new(17);
        let mut seen = HashSet::new();
        for token in 0..5_000 {
            let key = format!("token:{token}");
            let name = book.name_for(&key).expect("invented clone name");
            assert!(seen.insert(name.value.clone()), "{} repeated", name.value);
            assert!(name.base.len() >= 4);
            assert!(
                validate::is_valid(&name.base),
                "{} is not a shaped Perpish name",
                name.base
            );
            assert_eq!(name.code.len(), 4);
            assert!(name
                .code
                .chars()
                .all(|character| character.is_ascii_digit() || ('A'..='F').contains(&character)));
        }
        assert_eq!(book.remaining(), CODE_SPACE - 5_000);
    }

    #[test]
    fn invented_same_seed_same_sequence() {
        let mut first = PerpishCloneBook::new(7);
        let mut second = PerpishCloneBook::new(7);
        for token in 0..20 {
            let key = format!("token:{token}");
            assert_eq!(
                first.name_for(&key).expect("first name"),
                second.name_for(&key).expect("second name")
            );
        }
    }

    #[test]
    fn labels_can_be_opaque() {
        let book = PerpishCloneBook::new(3);
        let mut opaque = 0;
        for token in 0..200 {
            let key = format!("token:{token}");
            let label = book.label_for(&key).expect("label");
            if label.origin == NameOrigin::Opaque {
                opaque += 1;
            }
        }
        assert!(opaque > 0, "no opaque label in 200 draws");
    }

    #[test]
    fn invented_codes_are_not_in_token_order() {
        let mut book = PerpishCloneBook::new(1);
        let mut out_of_order = false;
        for token in 0..10 {
            let key = format!("token:{token}");
            let name = book.name_for(&key).expect("invented clone name");
            let expected = format!("{token:04X}");
            if name.code != expected {
                out_of_order = true;
            }
        }
        assert!(out_of_order, "the code pool was not shuffled");
    }

    #[test]
    fn five_thousand_human_names_are_unique() {
        let mut book = CloneNameBook::new(11);
        let mut seen = HashSet::new();
        for token in 0..5_000 {
            let key = format!("token:{token}");
            let name = book.name_for(&key).expect("human clone name");
            assert!(seen.insert(name.value.clone()), "{} repeated", name.value);
            assert_eq!(name.code.len(), 4);
            let base = &name.base;
            let code = &name.code;
            assert_eq!(&name.value, &format!("{base} {code}"));
        }
        assert_eq!(book.remaining(), CODE_SPACE - 5_000);
    }

    #[test]
    fn human_same_seed_same_sequence() {
        let mut first = CloneNameBook::new(7);
        let mut second = CloneNameBook::new(7);
        for token in 0..20 {
            let key = format!("token:{token}");
            assert_eq!(
                first.name_for(&key).expect("first name"),
                second.name_for(&key).expect("second name")
            );
        }
    }

    #[test]
    fn human_codes_are_not_in_token_order() {
        let mut book = CloneNameBook::new(1);
        let mut out_of_order = false;
        for token in 0..10 {
            let key = format!("token:{token}");
            let name = book.name_for(&key).expect("human clone name");
            let expected = format!("{token:04X}");
            if name.code != expected {
                out_of_order = true;
            }
        }
        assert!(out_of_order, "the code pool was not shuffled");
    }

    #[test]
    fn exhaustion_is_reported() {
        let mut book = CloneNameBook::new(1);
        for token in 0..CODE_SPACE {
            let key = format!("token:{token}");
            book.name_for(&key).expect("human clone name");
        }
        assert_eq!(book.name_for("one-more"), Err(CloneError::Exhausted));
    }

    #[test]
    fn a_duplicate_base_is_refused() {
        let error = CloneNameBook::with_bases(1, vec!["Alex".to_string(), "Alex".to_string()])
            .expect_err("duplicate base");
        assert_eq!(
            error,
            CloneError::DuplicateBaseName {
                line: 2,
                name: "Alex".to_string()
            }
        );
    }

    #[test]
    fn an_invalid_base_is_refused() {
        let error =
            CloneNameBook::with_bases(1, vec!["alex".to_string()]).expect_err("lowercase base");
        assert_eq!(
            error,
            CloneError::InvalidBaseName {
                line: 1,
                name: "alex".to_string()
            }
        );
    }

    #[test]
    fn an_empty_base_list_is_refused() {
        assert_eq!(
            CloneNameBook::with_bases(1, Vec::new()).expect_err("empty base list"),
            CloneError::NoBaseNames
        );
    }
}
