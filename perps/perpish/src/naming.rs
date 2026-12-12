//! Deterministic name generation.
//!
//! A name is chosen from the lexicon by a weighted frame, then validated and
//! checked for uniqueness. The seed is mixed with a stable key (the token's
//! combination hash), so a token keeps its name when the plan is rebinned or
//! reordered. Use [`NameBook`] for a whole collection: pass keys in a stable
//! order (sorted by key, not generation order) so the result is reproducible.

use std::collections::BTreeSet;
use std::fmt;

use crate::lexicon::{Affix, Frame, Lexicon, Root, Slot};
use crate::morphology;
use crate::rng::{Rng, mix};
use crate::validate;

const MAX_ATTEMPTS: usize = 256;
const MAX_DRAWS: usize = 64;

/// Token base shapes. The filed share keeps the designation grammar; the bare
/// share is the unfiled. Two per cent (2026-12-12, from one) matches the role
/// table's Unfiled share.
const FILED_WEIGHT: u32 = 98;
const BARE_WEIGHT: u32 = 2;

/// Base origin. A little over a third of the collection carries a name that is
/// not a word, the way a real population's names drift away from meaning.
const LEXICAL_WEIGHT: u32 = 65;
const OPAQUE_WEIGHT: u32 = 35;

/// Where a name's base came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameOrigin {
    /// A lexicon root: the name has a designer gloss.
    Lexical,
    /// A name-only stem: a sound with no meaning.
    Opaque,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub value: String,
    pub frame: String,
    /// Whether the lab filed it: a class stem and, in a designation, a role
    /// code. The language-frame names are unfiled shapes.
    pub filed: bool,
    pub origin: NameOrigin,
    /// The designer gloss. `None` for an opaque name, which has no meaning.
    pub gloss: Option<String>,
    /// The roots that produced the name, in selection order. Empty for an
    /// opaque name. Provenance for the taste harness and for auditing a
    /// generated corpus.
    pub roots: Vec<String>,
    /// The chosen suffix, when the frame is personal or street.
    pub suffix: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameError {
    Exhausted,
}

impl fmt::Display for NameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exhausted => write!(f, "no unique valid name left for this key"),
        }
    }
}

impl std::error::Error for NameError {}

#[derive(Debug)]
pub struct Generator {
    lexicon: Lexicon,
}

impl Default for Generator {
    fn default() -> Self {
        Self::embedded()
    }
}

impl Generator {
    pub fn embedded() -> Self {
        Self {
            lexicon: Lexicon::embedded().clone(),
        }
    }

    pub fn new(lexicon: Lexicon) -> Self {
        Self { lexicon }
    }

    /// One draw from the grammar, without uniqueness. Useful for tests and for
    /// the taste harness; collection naming should go through [`NameBook`].
    pub fn draw(&self, rng: &mut Rng) -> Option<Name> {
        for _ in 0..MAX_DRAWS {
            let frame = self.pick_frame(rng)?;
            let Some(name) = self.fill(frame, rng) else {
                continue;
            };
            if validate::is_valid(&name.value) {
                return Some(name);
            }
        }
        None
    }

    fn pick_frame<'a>(&'a self, rng: &mut Rng) -> Option<&'a Frame> {
        let weights: Vec<u32> = self
            .lexicon
            .frames
            .iter()
            .map(|frame| frame.weight)
            .collect();
        let index = rng.weighted_index(&weights)?;
        self.lexicon.frames.get(index)
    }

    fn fill(&self, frame: &Frame, rng: &mut Rng) -> Option<Name> {
        let mut roots: Vec<&Root> = Vec::new();
        let mut loan: Option<&Root> = None;
        let mut joined: Option<(&Root, &Affix)> = None;
        let mut previous: Option<&Root> = None;

        for slot in &frame.slots {
            match *slot {
                Slot::Root | Slot::Body | Slot::Gear | Slot::Food | Slot::Animal => {
                    let root = self.pick_root(rng, *slot, previous)?;
                    roots.push(root);
                    previous = Some(root);
                }
                Slot::Loan => {
                    loan = Some(self.pick_root(rng, Slot::Loan, None)?);
                }
                Slot::Dim => {
                    let word = match loan {
                        Some(loan) => loan,
                        None => roots.last().copied()?,
                    };
                    joined = Some((word, self.pick_affix(rng, "dim")?));
                }
                Slot::Agent => {
                    let word = match loan {
                        Some(loan) => loan,
                        None => roots.last().copied()?,
                    };
                    joined = Some((word, self.pick_affix(rng, "agent")?));
                }
                Slot::Pej => {
                    let word = match loan {
                        Some(loan) => loan,
                        None => roots.last().copied()?,
                    };
                    joined = Some((word, self.pick_affix(rng, "pej")?));
                }
            }
        }

        let (value, gloss, root_ids, suffix_id) = if let Some((word, affix)) = joined {
            (
                morphology::suffix(word, affix),
                morphology::gloss(word, affix),
                vec![word.id.clone()],
                Some(affix.id.clone()),
            )
        } else if let Some(loan) = loan {
            (
                loan.id.clone(),
                loan.gloss.clone(),
                vec![loan.id.clone()],
                None,
            )
        } else if roots.len() == 2 {
            let first = roots[0];
            let second = roots[1];
            (
                morphology::compound(first, second),
                morphology::compound_gloss(first, second),
                vec![first.id.clone(), second.id.clone()],
                None,
            )
        } else {
            return None;
        };

        Some(Name {
            value: morphology::capitalize(&value),
            frame: frame.id.clone(),
            filed: false,
            origin: NameOrigin::Lexical,
            gloss: Some(gloss),
            roots: root_ids,
            suffix: suffix_id,
        })
    }

    fn pick_root<'a>(
        &'a self,
        rng: &mut Rng,
        slot: Slot,
        avoid: Option<&Root>,
    ) -> Option<&'a Root> {
        let roots: Vec<&Root> = self
            .lexicon
            .roots
            .iter()
            .filter(|root| crate::lexicon::root_matches(slot, root))
            .collect();
        if roots.is_empty() {
            return None;
        }
        for _ in 0..MAX_DRAWS {
            let root = roots[rng.index(roots.len())];
            let different = match avoid {
                Some(avoid) => root.id != avoid.id,
                None => true,
            };
            if different {
                return Some(root);
            }
        }
        None
    }

    fn pick_affix<'a>(&'a self, rng: &mut Rng, role: &str) -> Option<&'a Affix> {
        let affixes: Vec<&Affix> = self.lexicon.affixes_with_role(role).collect();
        if affixes.is_empty() {
            return None;
        }
        Some(affixes[rng.index(affixes.len())])
    }
}

/// Token names use a narrower shape than the language frames: an invented
/// common root plus one class stem, or a bare invented root. No loans, no
/// semantic compounds and no loan-plus-stem strings — English loanwords read
/// as a different language beside the filing layer, and the invented names
/// carry the collection better on their own.
///
/// The class stem is Dr. Vape's filing system. Every creation is logged under
/// a class the way a drug is filed under its stem, and the stems are Perpish
/// rather than Latin: open syllables against the closed roots, `a e i u` and
/// never `o`, so the filing is audible at the end of the word. `Vekna`,
/// `Sarnmuna`, `Gubtuli`.
#[derive(Debug)]
pub struct TokenNameGenerator {
    lexicon: Lexicon,
}

impl TokenNameGenerator {
    pub fn embedded() -> Self {
        Self {
            lexicon: Lexicon::embedded().clone(),
        }
    }

    pub fn new(lexicon: Lexicon) -> Self {
        Self { lexicon }
    }

    pub fn draw(&self, rng: &mut Rng) -> Option<Name> {
        for _ in 0..MAX_DRAWS {
            let Some(name) = self.draw_once(rng) else {
                continue;
            };
            if validate::is_valid(&name.value) {
                return Some(name);
            }
        }
        None
    }

    fn draw_once(&self, rng: &mut Rng) -> Option<Name> {
        // A lexicon with no name roots keeps the old draw sequence: the origin
        // axis is skipped, not merely weighted to zero.
        let opaque =
            self.has_name_roots() && rng.weighted_index(&[LEXICAL_WEIGHT, OPAQUE_WEIGHT])? == 1;
        let shape = rng.weighted_index(&[FILED_WEIGHT, BARE_WEIGHT])?;
        match (opaque, shape) {
            (false, 0) => self.filed_lexical(rng),
            (false, _) => self.bare_lexical(rng),
            (true, 0) => self.filed_opaque(rng),
            (true, _) => self.bare_opaque(rng),
        }
    }

    fn filed_lexical(&self, rng: &mut Rng) -> Option<Name> {
        let root = self.pick_root(rng, Slot::Root)?;
        let affix = self.pick_affix(rng, &["token_filing"])?;
        Some(self.suffixed("filed", root, affix))
    }

    fn bare_lexical(&self, rng: &mut Rng) -> Option<Name> {
        let root = self.pick_root(rng, Slot::Root)?;
        Some(Name {
            value: morphology::capitalize(&root.id),
            frame: "bare".to_string(),
            filed: false,
            origin: NameOrigin::Lexical,
            gloss: Some(root.gloss.clone()),
            roots: vec![root.id.clone()],
            suffix: None,
        })
    }

    fn filed_opaque(&self, rng: &mut Rng) -> Option<Name> {
        // A name root is two syllables, so only a one-syllable filing stem
        // keeps the composed name inside the gate's three-syllable ceiling.
        let affix = self.pick_short_filing(rng)?;
        for _ in 0..MAX_DRAWS {
            let stem = self.pick_name_root(rng)?;
            let value = morphology::capitalize(&morphology::suffix_str(stem, affix));
            if !validate::is_valid(&value) {
                continue;
            }
            return Some(Name {
                value,
                frame: "opaque".to_string(),
                filed: true,
                origin: NameOrigin::Opaque,
                gloss: None,
                roots: Vec::new(),
                suffix: Some(affix.id.clone()),
            });
        }
        None
    }

    fn bare_opaque(&self, rng: &mut Rng) -> Option<Name> {
        let stem = self.pick_name_root(rng)?;
        Some(Name {
            value: morphology::capitalize(stem),
            frame: "opaque".to_string(),
            filed: false,
            origin: NameOrigin::Opaque,
            gloss: None,
            roots: Vec::new(),
            suffix: None,
        })
    }

    fn suffixed(&self, frame: &str, root: &Root, affix: &Affix) -> Name {
        Name {
            value: morphology::capitalize(&morphology::suffix(root, affix)),
            frame: frame.to_string(),
            filed: true,
            origin: NameOrigin::Lexical,
            gloss: Some(morphology::gloss(root, affix)),
            roots: vec![root.id.clone()],
            suffix: Some(affix.id.clone()),
        }
    }

    fn has_name_roots(&self) -> bool {
        !self.lexicon.name_roots.is_empty()
    }

    fn pick_name_root<'a>(&'a self, rng: &mut Rng) -> Option<&'a str> {
        let stems = &self.lexicon.name_roots;
        if stems.is_empty() {
            return None;
        }
        Some(stems[rng.index(stems.len())].as_str())
    }

    fn pick_short_filing<'a>(&'a self, rng: &mut Rng) -> Option<&'a Affix> {
        let affixes: Vec<&Affix> = self
            .lexicon
            .affixes_with_role("token_filing")
            .filter(|affix| affix.id.len() <= 2)
            .collect();
        if affixes.is_empty() {
            return None;
        }
        Some(affixes[rng.index(affixes.len())])
    }

    fn pick_root<'a>(&'a self, rng: &mut Rng, slot: Slot) -> Option<&'a Root> {
        let roots: Vec<&Root> = self
            .lexicon
            .roots
            .iter()
            .filter(|root| crate::lexicon::root_matches(slot, root))
            .collect();
        if roots.is_empty() {
            return None;
        }
        Some(roots[rng.index(roots.len())])
    }

    fn pick_affix<'a>(&'a self, rng: &mut Rng, roles: &[&str]) -> Option<&'a Affix> {
        let mut affixes = Vec::new();
        for role in roles {
            affixes.extend(self.lexicon.affixes_with_role(role));
        }
        if affixes.is_empty() {
            return None;
        }
        Some(affixes[rng.index(affixes.len())])
    }
}

pub struct NameBook {
    seed: u64,
    generator: Generator,
    used: BTreeSet<String>,
}

impl NameBook {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            generator: Generator::embedded(),
            used: BTreeSet::new(),
        }
    }

    pub fn with_generator(seed: u64, generator: Generator) -> Self {
        Self {
            seed,
            generator,
            used: BTreeSet::new(),
        }
    }

    pub fn name_for(&mut self, key: &str) -> Result<Name, NameError> {
        let base = mix(self.seed, key);
        for attempt in 0..MAX_ATTEMPTS {
            let seed = base.wrapping_add((attempt as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut rng = Rng::new(seed);
            let Some(name) = self.generator.draw(&mut rng) else {
                continue;
            };
            if self.used.insert(name.value.clone()) {
                return Ok(name);
            }
        }
        Err(NameError::Exhausted)
    }

    pub fn len(&self) -> usize {
        self.used.len()
    }

    pub fn is_empty(&self) -> bool {
        self.used.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexicon::{AffixKind, Register, RootClass};

    fn tiny_lexicon() -> Lexicon {
        Lexicon {
            roots: vec![Root {
                id: "gub".to_string(),
                gloss: "defect".to_string(),
                class: RootClass::Defect,
                register: Register::Common,
                roles: vec!["root".to_string()],
            }],
            lore_roots: Vec::new(),
            affixes: vec![Affix {
                id: "it".to_string(),
                gloss: "little".to_string(),
                kind: AffixKind::Suffix,
                register: Register::Common,
                roles: vec!["dim".to_string()],
            }],
            frames: vec![Frame {
                id: "personal".to_string(),
                slots: vec![Slot::Root, Slot::Dim],
                weight: 1,
            }],
            name_roots: Vec::new(),
        }
    }

    #[test]
    fn token_generator_has_its_own_suffixes() {
        let lexicon = Lexicon::embedded();
        assert!(lexicon.affixes_with_role("token_dim").next().is_some());
        assert!(lexicon.affixes_with_role("token_street").next().is_some());
    }

    #[test]
    fn the_filing_stems_are_a_closed_set() {
        let lexicon = Lexicon::embedded();
        let stems: Vec<&str> = lexicon
            .affixes_with_role("token_filing")
            .map(|affix| affix.id.as_str())
            .collect();
        assert_eq!(stems.len(), 24, "the filing system is a closed class");
        // Open syllables and no `o`: the filing has to sound unlike the roots.
        for stem in &stems {
            assert!(stem.ends_with(['a', 'i', 'u']), "{stem} is not open");
            assert!(!stem.contains('o'), "{stem} uses a root vowel");
        }
    }

    #[test]
    fn same_key_same_name() {
        let mut first = NameBook::new(7);
        let mut second = NameBook::new(7);
        assert_eq!(
            first.name_for("combo").expect("first name"),
            second.name_for("combo").expect("second name")
        );
    }

    #[test]
    fn different_keys_differ() {
        let mut book = NameBook::new(7);
        let first = book.name_for("one").expect("first name");
        let second = book.name_for("two").expect("second name");
        assert_ne!(first.value, second.value);
    }

    #[test]
    fn five_hundred_names_are_unique_and_shaped() {
        let mut book = NameBook::new(11);
        for token in 0..500 {
            let key = format!("token:{token}");
            let name = book.name_for(&key).expect("name");
            let value = &name.value;
            assert!(validate::is_valid(value), "{value} failed the naming gate");
        }
        assert_eq!(book.len(), 500);
    }

    #[test]
    fn reserved_roots_never_ship() {
        let mut book = NameBook::new(13);
        for token in 0..500 {
            let key = format!("token:{token}");
            let name = book.name_for(&key).expect("name");
            let value = &name.value;
            for reserved in ["vap", "gen", "kraas", "ast"] {
                assert!(
                    !name.roots.iter().any(|root| root == reserved),
                    "{value} used reserved root {reserved}"
                );
            }
        }
    }

    #[test]
    fn exhaustion_is_reported() {
        let generator = Generator::new(tiny_lexicon());
        let mut book = NameBook::with_generator(3, generator);
        let first = book.name_for("one").expect("first name");
        assert_eq!(first.value, "Gubit");
        assert_eq!(book.name_for("two"), Err(NameError::Exhausted));
    }

    #[test]
    fn opaque_names_are_drawn_with_no_gloss() {
        let generator = TokenNameGenerator::embedded();
        let mut rng = Rng::new(5);
        let mut lexical = 0usize;
        let mut opaque = 0usize;
        for _ in 0..2_000 {
            let name = generator.draw(&mut rng).expect("a name");
            match name.origin {
                NameOrigin::Lexical => {
                    lexical += 1;
                    assert!(name.gloss.is_some(), "{} lost its gloss", name.value);
                }
                NameOrigin::Opaque => {
                    opaque += 1;
                    assert!(name.gloss.is_none(), "{} invented a gloss", name.value);
                    assert!(name.roots.is_empty(), "{} invented roots", name.value);
                    assert!(
                        validate::is_valid(&name.value),
                        "{} failed the gate",
                        name.value
                    );
                }
            }
        }
        let total = lexical + opaque;
        let share = opaque * 100 / total;
        assert!(
            (30..=40).contains(&share),
            "opaque share {share}% outside the 30-40% band"
        );
    }

    #[test]
    fn an_opaque_filed_name_carries_a_filing_stem() {
        let generator = TokenNameGenerator::embedded();
        let mut rng = Rng::new(9);
        let mut found = None;
        for _ in 0..200 {
            let name = generator.draw(&mut rng).expect("a name");
            if name.origin == NameOrigin::Opaque && name.filed {
                found = Some(name);
                break;
            }
        }
        let name = found.expect("an opaque filed name");
        assert!(name.suffix.is_some(), "{} has no filing stem", name.value);
    }
}
