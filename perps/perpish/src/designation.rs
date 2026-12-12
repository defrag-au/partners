//! Designations: `Splekanu BL-4471`.
//!
//! A designation is the marketing name for the Robinhood collection — a filing
//! label, the role the lab filed the clone under, and a four-digit serial. It
//! is the `CT-7567` shape: the letters say what the unit was *for*, and the
//! number says which unit it is.
//!
//! ```text
//! Splekanu BL-4471     Kestdara RJ-0028
//! Nesktuli SC-8813     Gaffmuna WG-1204
//! ```
//!
//! [`SERIAL_SPACE`] is 10,000, so a designation is unique while the base name
//! can repeat like a clone line. The serial pool is shuffled, so it never
//! reveals mint order.
//!
//! # The unfiled
//!
//! The small share of labels that are a bare root are Perps the lab never
//! filed: no class, no role, no serial. They carry their Low name —
//! `Harn`, not `Harna` — or a name-only stem such as `Vaktik`, and **bases are
//! dealt one each from a shuffled permutation**, so while the pool lasts no two
//! unfiled Perps can share a name. That is why they need no serial: the name
//! alone identifies them.

use std::fmt;

use crate::clone::{CloneError, CodePool, PerpishCloneBook};
use crate::morphology;
use crate::rng::{Rng, mix};
use crate::roles::{Role, Roles};

/// Four digits: `0..=9999`.
pub const SERIAL_SPACE: u32 = 10_000;

/// Keeps the role stream independent of the base-name stream, so a role cannot
/// correlate with the name that carries it.
const ROLE_SALT: u64 = 0x5DEE_CE66_D1CE_4E5B;

/// Keeps the unfiled-root permutation independent of the serial permutation.
const UNFILED_SALT: u64 = 0x9E37_79B9_7F4A_7C15;

/// The `Role` value an unfiled Perp carries. It is a role in the collection's
/// eyes, not a role the lab assigned — a wildcard that can stand in any slot at
/// a cost, and the only role in the set that never appears in a designation.
pub const UNFILED_ROLE: &str = "Unfiled";

/// A full designation, its parts, and the role it carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Designation {
    /// Marketplace-facing value, e.g. `Splekanu BL-4471`, or the unfiled
    /// `Harn`.
    pub value: String,
    /// The invented Perpish label, e.g. `Splekanu` or the unfiled `Harn`.
    pub base: String,
    /// The filing role, e.g. `BL` / `Builder`. `None` when the lab never filed
    /// it: an unfiled Perp has no role of its own.
    pub role: Option<Role>,
    /// The four-digit serial. `None` for the unfiled, whose name is already
    /// unique.
    pub serial: Option<String>,
}

impl Designation {
    /// Whether the lab filed this Perp. An unfiled one carries its Low name and
    /// no role code.
    pub fn is_filed(&self) -> bool {
        self.role.is_some()
    }

    /// The `Role` attribute value, e.g. `Builder`.
    pub fn role_name(&self) -> Option<&str> {
        self.role.as_ref().map(|role| role.name.as_str())
    }

    /// The two-letter designation prefix, e.g. `BL`.
    pub fn role_code(&self) -> Option<&str> {
        self.role.as_ref().map(|role| role.code.as_str())
    }
}

/// Deals designations in call order. Call [`name_for`](Self::name_for) in the
/// final token order so a plan and its seed reproduce the same designations.
#[derive(Debug)]
pub struct DesignationBook {
    seed: u64,
    names: PerpishCloneBook,
    roles: Roles,
    serials: CodePool,
    /// Common roots and name-only stems, one per unfiled Perp.
    unfiled_bases: Vec<String>,
    unfiled: CodePool,
}

impl DesignationBook {
    pub fn new(seed: u64) -> Self {
        Self::with_roles(seed, Roles::embedded().clone())
    }

    pub fn with_roles(seed: u64, roles: Roles) -> Self {
        // The unfiled pool mixes bare words and name-only stems. Only roots
        // that would pass as a name: a three-letter root is a legal Perpish
        // word but not a legal designation, and the unfiled path does not go
        // through the generated-name gate.
        let lexicon = crate::lexicon::Lexicon::embedded();
        let mut unfiled_bases: Vec<String> = lexicon
            .common_roots()
            .filter(|root| crate::validate::is_valid(&morphology::capitalize(&root.id)))
            .map(|root| root.id.clone())
            .collect();
        unfiled_bases.extend(lexicon.name_roots.iter().cloned());
        let base_count = u32::try_from(unfiled_bases.len()).unwrap_or(u32::MAX);
        Self {
            seed,
            names: PerpishCloneBook::new(seed),
            roles,
            serials: CodePool::with_len(seed, SERIAL_SPACE),
            unfiled: CodePool::with_len(seed ^ UNFILED_SALT, base_count),
            unfiled_bases,
        }
    }

    /// The next designation. `key` selects the label and the role; the serial
    /// and the unfiled root are dealt from shuffled pools, so call order
    /// decides them.
    pub fn name_for(&mut self, key: &str) -> Result<Designation, CloneError> {
        let label = self.names.label_for(key)?;

        if !label.filed {
            let index = self.unfiled.take().ok_or(CloneError::UnfiledExhausted)? as usize;
            let stem = self
                .unfiled_bases
                .get(index)
                .ok_or(CloneError::UnfiledExhausted)?;
            let base = morphology::capitalize(stem);
            return Ok(Designation {
                value: base.clone(),
                base,
                role: None,
                serial: None,
            });
        }

        let base = label.value;
        let serial_value = self.serials.take().ok_or(CloneError::Exhausted)?;
        let serial = format!("{serial_value:04}");

        // The draw is keyed on the token, not on call order, so skipping it for
        // an unfiled Perp moves nothing else.
        let mut rng = Rng::new(mix(self.seed ^ ROLE_SALT, key));
        let role = self.roles.draw(&mut rng).ok_or(CloneError::NoName)?.clone();
        let code = &role.code;
        let value = format!("{base} {code}-{serial}");

        Ok(Designation {
            value,
            base,
            role: Some(role),
            serial: Some(serial),
        })
    }

    /// Serials still available.
    pub fn remaining(&self) -> usize {
        self.serials.remaining()
    }

    /// Unfiled roots still available.
    pub fn unfiled_remaining(&self) -> usize {
        self.unfiled.remaining()
    }

    /// The role table in use.
    pub fn roles(&self) -> &Roles {
        &self.roles
    }
}

impl fmt::Display for Designation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate;

    #[test]
    fn a_filed_designation_is_label_role_serial() {
        let mut book = DesignationBook::new(1);
        let designation = (0..100)
            .find_map(|token| {
                let key = format!("token:{token}");
                let designation = book.name_for(&key).expect("designation");
                designation.is_filed().then_some(designation)
            })
            .expect("a filed designation");
        let role = designation.role.as_ref().expect("role");
        let serial = designation.serial.as_deref().expect("serial");
        let expected = format!("{} {}-{}", designation.base, role.code, serial);
        assert_eq!(designation.value, expected);
        assert!(validate::is_valid(&designation.base));
        assert_eq!(serial.len(), 4);
        assert!(serial.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn an_unfiled_designation_is_its_bare_root() {
        let mut book = DesignationBook::new(1);
        let designation = (0..1_000)
            .find_map(|token| {
                let key = format!("token:{token}");
                let designation = book.name_for(&key).expect("designation");
                (!designation.is_filed()).then_some(designation)
            })
            .expect("an unfiled designation at 1%");
        assert_eq!(designation.value, designation.base);
        assert!(designation.serial.is_none());
        assert!(designation.role_name().is_none());
        assert!(designation.role_code().is_none());
        assert!(validate::is_valid(&designation.base));
    }

    #[test]
    fn unfiled_designations_never_share_a_base() {
        // 60 unfiled Perps from a shuffled base pool: uniqueness has to hold
        // by construction, not by luck.
        let mut book = DesignationBook::new(5);
        let mut seen = std::collections::HashSet::new();
        let mut unfiled = 0;
        for token in 0..30_000 {
            let key = format!("token:{token}");
            let Ok(designation) = book.name_for(&key) else {
                break;
            };
            if designation.is_filed() {
                continue;
            }
            unfiled += 1;
            assert!(
                seen.insert(designation.value.clone()),
                "{} repeated among the unfiled",
                designation.value
            );
            if unfiled == 60 {
                break;
            }
        }
        assert!(unfiled > 0, "no unfiled designation was dealt");
    }

    #[test]
    fn the_unfiled_pool_covers_words_and_names() {
        let book = DesignationBook::new(1);
        let lexicon = crate::lexicon::Lexicon::embedded();
        let words = lexicon
            .common_roots()
            .filter(|root| crate::validate::is_valid(&morphology::capitalize(&root.id)))
            .count();
        assert_eq!(book.unfiled_remaining(), words + lexicon.name_roots.len());
    }

    #[test]
    fn five_thousand_designations_are_unique() {
        let mut book = DesignationBook::new(17);
        let mut seen = std::collections::HashSet::new();
        let mut filed = 0usize;
        for token in 0..5_000 {
            let key = format!("token:{token}");
            let designation = book.name_for(&key).expect("designation");
            if designation.is_filed() {
                filed += 1;
            }
            assert!(
                seen.insert(designation.value.clone()),
                "{} repeated",
                designation.value
            );
        }
        assert_eq!(book.remaining(), SERIAL_SPACE as usize - filed);
    }

    #[test]
    fn the_same_seed_reproduces_the_same_sequence() {
        let mut first = DesignationBook::new(7);
        let mut second = DesignationBook::new(7);
        for token in 0..20 {
            let key = format!("token:{token}");
            assert_eq!(
                first.name_for(&key).expect("first"),
                second.name_for(&key).expect("second")
            );
        }
    }

    #[test]
    fn serials_are_not_in_token_order() {
        let mut book = DesignationBook::new(1);
        let mut out_of_order = false;
        for token in 0..10 {
            let key = format!("token:{token}");
            let designation = book.name_for(&key).expect("designation");
            let serial = designation.serial.unwrap_or_default();
            if serial != format!("{token:04}") {
                out_of_order = true;
            }
        }
        assert!(out_of_order, "the serial pool was not shuffled");
    }

    #[test]
    fn roles_are_not_bound_to_the_name() {
        // The two streams are salted apart, so the same base can carry
        // different roles and the same role can appear on different bases.
        let mut book = DesignationBook::new(3);
        let mut by_base: std::collections::HashMap<String, std::collections::BTreeSet<String>> =
            std::collections::HashMap::new();
        for token in 0..2_000 {
            let key = format!("token:{token}");
            let designation = book.name_for(&key).expect("designation");
            by_base
                .entry(designation.base.clone())
                .or_default()
                .extend(designation.role_code().map(str::to_string));
        }
        let mixed = by_base.values().any(|codes| codes.len() > 1);
        assert!(mixed, "a base name only ever carried one role");
    }

    #[test]
    fn the_pools_run_out() {
        let mut book = DesignationBook::new(1);
        let mut failure = None;
        for token in 0..20_000 {
            let key = format!("token:{token}");
            if let Err(error) = book.name_for(&key) {
                failure = Some(error);
                break;
            }
        }
        assert!(failure.is_some(), "the book dealt past its pools");
    }
}
