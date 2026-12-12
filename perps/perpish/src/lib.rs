//! Perpish — the naming language of Dr. Vape's clones.
//!
//! Two naming paths live here. [`clone::PerpishCloneBook`] is the token
//! strategy: an invented Perpish name plus a unique four-hexadecimal clone
//! label, in the `Kryten 2X4B` tradition. [`clone::CloneNameBook`] is the
//! earlier human-name experiment. [`designation::DesignationBook`] is the
//! Robinhood collection: the same label plus a filing [`roles::Role`] and a
//! four-digit serial, `Splekanu BL-4471`. The Perpish frames are the language
//! layer for the lore and Ascension, and [`phrase`] renders clauses: strict
//! SOV, case particles, pronouns, tense, negation and questions. A relative
//! clause is marked with `ʃ`, spoken `shi`; [`orthography`] owns the sign and
//! accepts a typed `shi` as the same text. A complement clause ends in `ko`, a
//! conditional protasis in `se`, and mood is `ki`/`pi`/`si`, with `pe` as the
//! hedge. The three registers are:
//!
//! - **High Perpish / Vault Cant** — the lab's register, used for batch
//!   designations, not token names.
//! - **Common / Low Perpish** — the clones' street creole; the names in this
//!   crate come from here.
//! - **Dialects** — Genovault, Kraashers and AstroSchism; reserved in the
//!   lexicon but not generated yet.
//!
//! The name grammar has eight frames: personal, street, semantic compounds
//! (body, gear, food, animal) and loan (a borrowed word plus a street ending).
//! The loan layer is thin by design: it supplies the concrete lab/street
//! texture without turning the names into crypto slang. A share of token bases
//! is drawn from `data/name_roots.psv` instead — pronounceable stems with no
//! gloss, so the collection carries names that are not words. A name is
//! deterministic from `(seed, key)`, independent of any trait sheet, and
//! uniqueness is enforced by [`NameBook`].
//!
//! ```no_run
//! use perpish::NameBook;
//!
//! let mut book = NameBook::new(1);
//! let perpish_name = book.name_for("combo-hash").expect("name");
//! let value = perpish_name.value;
//! let gloss = perpish_name
//!     .gloss
//!     .unwrap_or_else(|| "a name with no meaning".to_string());
//! assert!(!value.is_empty());
//! println!("{value} ({gloss})");
//! ```

pub mod clone;
pub mod designation;
pub mod lexicon;
pub mod morphology;
pub mod naming;
pub mod numeral;
pub mod orthography;
pub mod phonology;
pub mod phrase;
pub mod rng;
pub mod roles;
pub mod validate;

pub use clone::{
    BASE_NAMES_PSV, CODE_SPACE, CloneError, CloneName, CloneNameBook, Label, PerpishCloneBook,
};
pub use designation::{Designation, DesignationBook, SERIAL_SPACE, UNFILED_ROLE};
pub use lexicon::{
    Affix, AffixKind, Frame, LexError, Lexicon, NAME_ROOTS_PSV, Register, Root, RootClass, Slot,
};
pub use naming::{Generator, Name, NameBook, NameError, NameOrigin, TokenNameGenerator};
pub use numeral::Numeral;
pub use phrase::{
    Case, Clause, Condition, Connector, Group, Mood, Noun, PhraseError, Pronoun, Quote, Relative,
    Sentence, Tense, Term, Verb,
};
pub use rng::Rng;
pub use roles::{ROLES_PSV, Role, RoleError, Roles};
