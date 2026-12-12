//! The roles a clone was filed under.
//!
//! `data/roles.psv` is `code|name|gloss|weight`. The name is the value the
//! collection emits as a `Role` attribute, so a mission pack derives its roles
//! from the axis instead of inventing vocabulary. The code is what the
//! designation shows: `BL` in `Splekanu BL-4471`.
//!
//! The set is small and closed on purpose. A mission engine gates on the roles
//! a collection actually carries, so a role nobody can match is noise, and a
//! role that is merely a synonym for another is a filter nobody uses.

use std::fmt;
use std::sync::LazyLock;

use crate::rng::Rng;

/// The embedded role table.
pub const ROLES_PSV: &str = include_str!("../data/roles.psv");

/// One filing role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Role {
    /// Two uppercase letters, shown in the designation.
    pub code: String,
    /// The `Role` attribute value, e.g. `Builder`.
    pub name: String,
    /// Designer intent, never player-facing.
    pub gloss: String,
    /// Relative share of the roster.
    pub weight: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoleError {
    /// The source has no data rows.
    NoRoles,
    /// A row is malformed. `line` is 1-based in the source.
    Invalid { line: usize, message: String },
}

impl fmt::Display for RoleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoRoles => write!(f, "the role table is empty"),
            Self::Invalid { line, message } => {
                write!(f, "roles.psv line {line}: {message}")
            }
        }
    }
}

impl std::error::Error for RoleError {}

/// The role table, with its weights precomputed for the weighted draw.
#[derive(Clone, Debug)]
pub struct Roles {
    roles: Vec<Role>,
    weights: Vec<u32>,
    total: u32,
}

impl Roles {
    pub fn embedded() -> &'static Self {
        &EMBEDDED
    }

    /// Parse and validate a role table. The caller supplies the source so a
    /// data edit fails at load rather than producing an unusable roster.
    pub fn from_source(src: &str) -> Result<Self, RoleError> {
        let mut roles: Vec<Role> = Vec::new();
        let mut codes: Vec<&str> = Vec::new();
        let mut names: Vec<&str> = Vec::new();

        for (index, line) in src.lines().enumerate() {
            let line_no = index + 1;
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            if cells[0] == "code" {
                continue;
            }
            if cells.len() != 4 {
                return Err(RoleError::Invalid {
                    line: line_no,
                    message: format!("expected 4 cells, found {}", cells.len()),
                });
            }
            let (code, name, gloss, weight) = (cells[0], cells[1], cells[2], cells[3]);
            if code.len() != 2 || !code.chars().all(|c| c.is_ascii_uppercase()) {
                return Err(RoleError::Invalid {
                    line: line_no,
                    message: format!("code `{code}` is not two uppercase ASCII letters"),
                });
            }
            if codes.contains(&code) {
                return Err(RoleError::Invalid {
                    line: line_no,
                    message: format!("duplicate code `{code}`"),
                });
            }
            if name.is_empty() || !name.is_ascii() {
                return Err(RoleError::Invalid {
                    line: line_no,
                    message: format!("role `{code}` has no ASCII name"),
                });
            }
            if names
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(name))
            {
                return Err(RoleError::Invalid {
                    line: line_no,
                    message: format!("duplicate role name `{name}`"),
                });
            }
            if gloss.is_empty() {
                return Err(RoleError::Invalid {
                    line: line_no,
                    message: format!("role `{code}` has no gloss"),
                });
            }
            let weight: u32 = weight.parse().map_err(|_| RoleError::Invalid {
                line: line_no,
                message: format!("role `{code}` has a non-numeric weight"),
            })?;
            if weight == 0 {
                return Err(RoleError::Invalid {
                    line: line_no,
                    message: format!("role `{code}` has weight 0"),
                });
            }
            codes.push(code);
            names.push(name);
            roles.push(Role {
                code: code.to_string(),
                name: name.to_string(),
                gloss: gloss.to_string(),
                weight,
            });
        }

        if roles.is_empty() {
            return Err(RoleError::NoRoles);
        }
        let weights: Vec<u32> = roles.iter().map(|role| role.weight).collect();
        let total = weights.iter().sum();
        Ok(Self {
            roles,
            weights,
            total,
        })
    }

    pub fn all(&self) -> &[Role] {
        &self.roles
    }

    pub fn len(&self) -> usize {
        self.roles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.roles.is_empty()
    }

    /// Sum of every weight. The shares are relative, not percentages.
    pub fn total_weight(&self) -> u32 {
        self.total
    }

    /// Draw a role by weight. `None` only when the table is empty, which the
    /// loader refuses.
    pub fn draw(&self, rng: &mut Rng) -> Option<&Role> {
        let index = rng.weighted_index(&self.weights)?;
        self.roles.get(index)
    }
}

static EMBEDDED: LazyLock<Roles> = LazyLock::new(|| {
    Roles::from_source(ROLES_PSV)
        .unwrap_or_else(|error| panic!("perpish roles failed to load: {error}"))
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_table_loads() {
        let roles = Roles::embedded();
        assert!(roles.len() >= 10, "a mission pack needs a real axis");
        assert_eq!(
            roles.total_weight(),
            100,
            "weights are shares of the roster"
        );
    }

    #[test]
    fn codes_are_two_uppercase_letters_and_unique() {
        for (index, role) in Roles::embedded().all().iter().enumerate() {
            assert_eq!(role.code.len(), 2);
            assert!(role.code.chars().all(|c| c.is_ascii_uppercase()));
            assert!(
                !Roles::embedded().all()[..index]
                    .iter()
                    .any(|earlier| earlier.code == role.code),
                "{} is duplicated",
                role.code
            );
        }
    }

    #[test]
    fn every_role_can_be_drawn() {
        let roles = Roles::embedded();
        let mut rng = Rng::new(7);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..20_000 {
            seen.insert(roles.draw(&mut rng).expect("role").code.clone());
        }
        assert_eq!(seen.len(), roles.len());
    }

    #[test]
    fn the_same_seed_draws_the_same_roles() {
        let roles = Roles::embedded();
        let mut first = Rng::new(11);
        let mut second = Rng::new(11);
        for _ in 0..50 {
            assert_eq!(
                roles.draw(&mut first).map(|role| &role.code),
                roles.draw(&mut second).map(|role| &role.code)
            );
        }
    }

    #[test]
    fn a_duplicate_code_is_refused() {
        let source = "code|name|gloss|weight\nBL|Builder|raise it|50\nBL|Brewer|tend it|50\n";
        let error = Roles::from_source(source).expect_err("duplicate code");
        assert!(error.to_string().contains("duplicate code"));
    }

    #[test]
    fn a_malformed_code_is_refused() {
        let source = "code|name|gloss|weight\nb|Builder|raise it|50\n";
        let error = Roles::from_source(source).expect_err("short code");
        assert!(error.to_string().contains("two uppercase"));
    }

    #[test]
    fn an_empty_table_is_refused() {
        let error = Roles::from_source("# nothing\n").expect_err("empty table");
        assert_eq!(error, RoleError::NoRoles);
    }
}
