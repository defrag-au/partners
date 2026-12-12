//! Print or generate the Perpish dictionary as Markdown.
//!
//! ```sh
//! # the whole dictionary on stdout
//! direnv exec . cargo run -p perpish --example perpish_dictionary
//!
//! # the reference pages the language book carries, from a partners checkout
//! # beside docs-and-strategy
//! direnv exec . cargo run -p perpish --example perpish_dictionary -- \
//!     --out ../docs-and-strategy/books/perpish/reference
//!
//! # fail when the checked-in reference has drifted from the data
//! direnv exec . cargo run -p perpish --example perpish_dictionary -- \
//!     --check ../docs-and-strategy/books/perpish/reference
//! ```
//!
//! The open-class entries come from the data files; the closed-class tables are
//! part of the language and are printed here so a reader has one artefact.

use std::fmt::Write as _;
use std::path::Path;

use perpish::lexicon::{
    AFFIXES_PSV, CONCEPTS_PSV, CONCEPTS2_PSV, LORE_WORDS_PSV, NAME_ROOTS_PSV, ROOTS_PSV,
};
use perpish::roles::ROLES_PSV;
use perpish::{AffixKind, Case, Lexicon, Roles, Root};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if let Some(index) = args
        .iter()
        .position(|arg| arg == "--out" || arg == "--check")
    {
        let check = args[index] == "--check";
        let Some(dir) = args.get(index + 1) else {
            eprintln!("{} needs a directory", args[index]);
            std::process::exit(2);
        };
        let files = reference();
        if check {
            check_files(Path::new(dir), &files);
        } else {
            write_files(Path::new(dir), &files);
        }
        return;
    }

    let lexicon = Lexicon::embedded();
    if args.iter().any(|arg| arg == "--lore") {
        let lore: Vec<&Root> = lexicon.lore_roots.iter().collect();
        let mut out = String::new();
        roots(&mut out, &lore, None);
        print!("{out}");
        return;
    }

    let mut out = String::new();
    writeln!(out, "# Perpish dictionary\n").unwrap();
    writeln!(
        out,
        "Generated from `data/roots.psv`, `data/affixes.psv` and `data/roles.psv`.\n\n\
         {} roots · {} lore roots · {} affixes · {} name-only stems · {} roles\n",
        lexicon.roots.len(),
        lexicon.lore_roots.len(),
        lexicon.affixes.len(),
        lexicon.name_roots.len(),
        Roles::embedded().len()
    )
    .unwrap();
    grammar(&mut out);
    let all: Vec<&Root> = lexicon
        .roots
        .iter()
        .chain(lexicon.lore_roots.iter())
        .collect();
    roots(&mut out, &all, Some("Roots"));
    affixes(&mut out, lexicon);
    role_table(&mut out);
    print!("{out}");
}

/// The split reference pages the language book carries.
fn reference() -> Vec<(&'static str, String)> {
    let lexicon = Lexicon::embedded();
    let note = generated_note();

    let mut grammar_page = String::new();
    writeln!(grammar_page, "# Perpish grammar reference\n").unwrap();
    writeln!(grammar_page, "{note}\n").unwrap();
    grammar(&mut grammar_page);

    let mut roots_page = String::new();
    writeln!(roots_page, "# Perpish common roots\n").unwrap();
    writeln!(roots_page, "{note}\n").unwrap();
    let common: Vec<&Root> = lexicon.roots.iter().collect();
    roots(&mut roots_page, &common, None);

    let mut lore_page = String::new();
    writeln!(lore_page, "# Perpish lore lexicon\n").unwrap();
    writeln!(lore_page, "{note}\n").unwrap();
    writeln!(
        lore_page,
        "Phrase-only vocabulary. These roots never enter a token name.\n"
    )
    .unwrap();
    let lore: Vec<&Root> = lexicon.lore_roots.iter().collect();
    roots(&mut lore_page, &lore, None);

    let mut affixes_page = String::new();
    writeln!(affixes_page, "# Perpish affixes\n").unwrap();
    writeln!(affixes_page, "{note}\n").unwrap();
    affixes(&mut affixes_page, lexicon);

    let mut roles_page = String::new();
    writeln!(roles_page, "# Perpish role codes\n").unwrap();
    writeln!(roles_page, "{note}\n").unwrap();
    role_table(&mut roles_page);

    let mut names_page = String::new();
    writeln!(names_page, "# Perpish name-only stems\n").unwrap();
    writeln!(names_page, "{note}\n").unwrap();
    name_stems(&mut names_page, lexicon);

    vec![
        ("grammar.md", grammar_page),
        ("roots.md", roots_page),
        ("lore-roots.md", lore_page),
        ("affixes.md", affixes_page),
        ("roles.md", roles_page),
        ("name-stems.md", names_page),
    ]
}

fn generated_note() -> String {
    format!(
        "<!-- Generated from `crates/perpish/data/*.psv` (fingerprint `{:#018x}`) by \
         `cargo run -p perpish --example perpish_dictionary -- --out <dir>`. \
         Do not edit by hand. -->",
        fingerprint()
    )
}

/// A stable FNV-1a fingerprint of the data the reference is built from. It is
/// a drift marker, not a security hash.
fn fingerprint() -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for source in [
        ROOTS_PSV,
        AFFIXES_PSV,
        NAME_ROOTS_PSV,
        CONCEPTS_PSV,
        CONCEPTS2_PSV,
        LORE_WORDS_PSV,
        ROLES_PSV,
    ] {
        for byte in source.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}

fn write_files(dir: &Path, files: &[(&str, String)]) {
    if let Err(error) = std::fs::create_dir_all(dir) {
        eprintln!("creating {}: {error}", dir.display());
        std::process::exit(1);
    }
    for (name, body) in files {
        let path = dir.join(name);
        if let Err(error) = std::fs::write(&path, body) {
            eprintln!("writing {}: {error}", path.display());
            std::process::exit(1);
        }
        println!("wrote {}", path.display());
    }
}

fn check_files(dir: &Path, files: &[(&str, String)]) {
    let mut failures = 0;
    for (name, body) in files {
        let path = dir.join(name);
        match std::fs::read_to_string(&path) {
            Ok(existing) if existing == *body => {}
            Ok(_) => {
                eprintln!("stale: {}", path.display());
                failures += 1;
            }
            Err(error) => {
                eprintln!("missing: {} ({error})", path.display());
                failures += 1;
            }
        }
    }
    if failures == 0 {
        println!("{} generated file(s) are current", files.len());
        return;
    }
    eprintln!(
        "{failures} generated file(s) stale; rerun with --out {}",
        dir.display()
    );
    std::process::exit(1);
}

fn grammar(out: &mut String) {
    writeln!(out, "## Grammar words\n").unwrap();
    writeln!(out, "### Cases\n").unwrap();
    writeln!(out, "| Particle | Case | Gloss |").unwrap();
    writeln!(out, "|---|---|---|").unwrap();
    for (case, gloss) in [
        (Case::Nominative, "the subject"),
        (Case::Accusative, "the object"),
        (Case::Genitive, "of, belonging to"),
        (Case::Dative, "to, for a recipient"),
        (Case::Locative, "at, in, on"),
        (Case::Ablative, "from, out of"),
        (Case::Allative, "to, toward a place"),
        (Case::Instrumental, "using, by means of"),
        (Case::Comitative, "together with"),
        (Case::Partitive, "some of, part of"),
        (Case::Vocative, "addressing"),
        (Case::Causal, "because of"),
    ] {
        writeln!(out, "| `{}` | {case:?} | {gloss} |", case.particle()).unwrap();
    }
    writeln!(out).unwrap();
    writeln!(out, "### Pronouns\n").unwrap();
    writeln!(out, "| Word | Meaning |").unwrap();
    writeln!(out, "|---|---|").unwrap();
    writeln!(out, "| `va` | I |").unwrap();
    writeln!(out, "| `vu` | you |").unwrap();
    writeln!(out, "| `ve` | they — a person |").unwrap();
    writeln!(out, "| `vo` | it — a thing |").unwrap();
    writeln!(
        out,
        "\nPlurals add `-n`: `van`, `vun`, `ven`, `von`. Pronouns take no case inflection.\n"
    )
    .unwrap();
    writeln!(out, "### Particles and connectors\n").unwrap();
    writeln!(out, "| Word | Meaning |").unwrap();
    writeln!(out, "|---|---|").unwrap();
    writeln!(out, "| `nu` | not |").unwrap();
    writeln!(out, "| `ka` / `to` / `po` | and / but / or |").unwrap();
    writeln!(out, "| `ke` | question, clause-final |").unwrap();
    writeln!(out, "| `ko` | complementizer, after a reported clause |").unwrap();
    writeln!(out, "| `se` | conditional, after a protasis |").unwrap();
    writeln!(out, "| `ki` / `pi` / `si` | can / may / must |").unwrap();
    writeln!(out, "| `pe` | perhaps — the hedge |").unwrap();
    writeln!(out, "| `ʃ` | relative, after the clause |").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "### Numerals\n").unwrap();
    writeln!(out, "| 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |").unwrap();
    writeln!(out, "|---|---|---|---|---|---|---|---|---|---|---|").unwrap();
    writeln!(
        out,
        "| `gub` | `pik` | `tav` | `skop` | `mek` | `sun` | `krip` | `dol` | `vash` | `zom` | `dun` |"
    )
    .unwrap();
    writeln!(
        out,
        "\n`sarn` is 100 and a batch; `vot` is 1000 and a vat.\n"
    )
    .unwrap();
}

fn roots(out: &mut String, display: &[&Root], heading: Option<&str>) {
    if let Some(heading) = heading {
        writeln!(out, "## {heading}\n").unwrap();
    }
    let mut classes: Vec<String> = display
        .iter()
        .map(|root| format!("{:?}", root.class))
        .collect();
    classes.sort();
    classes.dedup();
    for class in classes {
        writeln!(out, "### {class}\n").unwrap();
        writeln!(out, "| Root | Gloss | Register | Roles |").unwrap();
        writeln!(out, "|---|---|---|---|").unwrap();
        let mut roots: Vec<&&Root> = display
            .iter()
            .filter(|root| format!("{:?}", root.class) == class)
            .collect();
        roots.sort_by(|left, right| left.id.cmp(&right.id));
        for root in roots {
            writeln!(
                out,
                "| `{}` | {} | {:?} | {} |",
                root.id,
                root.gloss,
                root.register,
                root.roles.join(", ")
            )
            .unwrap();
        }
        writeln!(out).unwrap();
    }
}

fn affixes(out: &mut String, lexicon: &Lexicon) {
    writeln!(out, "## Affixes\n").unwrap();
    for (kind, title) in [
        (AffixKind::Suffix, "High suffixes"),
        (AffixKind::NameSuffix, "Naming suffixes"),
    ] {
        writeln!(out, "### {title}\n").unwrap();
        writeln!(out, "| Affix | Gloss | Register | Roles |").unwrap();
        writeln!(out, "|---|---|---|---|").unwrap();
        let mut affixes: Vec<_> = lexicon
            .affixes
            .iter()
            .filter(|affix| affix.kind == kind)
            .collect();
        affixes.sort_by(|left, right| left.id.cmp(&right.id));
        for affix in affixes {
            writeln!(
                out,
                "| `{}` | {} | {:?} | {} |",
                affix.id,
                affix.gloss,
                affix.register,
                affix.roles.join(", ")
            )
            .unwrap();
        }
        writeln!(out).unwrap();
    }
}

fn role_table(out: &mut String) {
    writeln!(out, "## Roles\n").unwrap();
    writeln!(out, "| Code | Role | Gloss | Weight |").unwrap();
    writeln!(out, "|---|---|---|---:|").unwrap();
    for role in Roles::embedded().all() {
        writeln!(
            out,
            "| `{}` | {} | {} | {} |",
            role.code, role.name, role.gloss, role.weight
        )
        .unwrap();
    }
}

fn name_stems(out: &mut String, lexicon: &Lexicon) {
    writeln!(out, "## Stems\n").unwrap();
    writeln!(
        out,
        "Pronounceable bases with no gloss. They never fill a frame slot; only \
         naming and the phrase layer's proper nouns reach them.\n"
    )
    .unwrap();
    writeln!(out, "| Stem |").unwrap();
    writeln!(out, "|---|").unwrap();
    let mut stems = lexicon.name_roots.clone();
    stems.sort();
    for stem in stems {
        writeln!(out, "| `{stem}` |").unwrap();
    }
}
