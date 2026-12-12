//! Every sentence written on the PERPS world-map drafts, asserted against the
//! grammar.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_map_notes
//! ```
//!
//! The maps carry no English: the lab's labels are High Perpish and the
//! Surveyors' and Runners' notes are Low. The English lives only in the key in
//! the compositor's `docs/perps-world-map.md`, which is this example's output. A note that stops
//! rendering after a lexicon or grammar change fails here, not on a map.
//!
//! Proposed material, not founder canon.

use perpish::{Case, Clause, Lexicon, Mood, Noun, Numeral, Pronoun, Sentence, Tense, Verb};

struct Note {
    sheet: &'static str,
    sentence: Sentence,
    perpish: &'static str,
    english: &'static str,
}

fn note(sheet: &'static str, clause: Clause, perpish: &'static str, english: &'static str) -> Note {
    Note {
        sheet,
        sentence: Sentence::new(clause),
        perpish,
        english,
    }
}

fn low(root: &str) -> Noun {
    Noun::low(root)
}

fn verb(root: &str, tense: Tense) -> Verb {
    Verb::new(root).tense(tense)
}

fn notes() -> Vec<Note> {
    use Tense::{Future, Past, Present};
    vec![
        // Sheet 1 — the Surveyors' sheet. Low Perpish, red chalk.
        note(
            "walked",
            Clause::new().subject(low("spub")).verb(verb("klom", Past)),
            "Spub i klomek.",
            "The outpost emptied.",
        ),
        note(
            "walked",
            Clause::new()
                .subject(low("skalf"))
                .object(low("naub").case(Case::Accusative))
                .verb(verb("makt", Past)),
            "Skalf i naub u maktek.",
            "The fight made the craters.",
        ),
        note(
            "walked",
            Clause::new()
                .subject(Pronoun::i())
                .object(Pronoun::it().case(Case::Accusative))
                .adjunct(low("zaul").numeral(Numeral::new(1)).case(Case::Locative))
                .verb(verb("vand", Past)),
            "Va i vo u pik zaul o vandek.",
            "I walked it in one shift.",
        ),
        note(
            "walked",
            Clause::new()
                .subject(low("trar"))
                .negated()
                .verb(verb("splut", Present)),
            "Trar i nu splutem.",
            "The scaffold does not end.",
        ),
        Note {
            sheet: "walked",
            sentence: Sentence::new(
                Clause::new()
                    .subject(low("krung").adjective("grav"))
                    .verb(verb("zorp", Present)),
            )
            .but(
                Clause::new()
                    .subject(Pronoun::it())
                    .verb(verb("slosk", Present)),
            ),
            perpish: "Gravsk krung i zorpem to vo i sloskem.",
            english: "The old map is dry, but it is wet.",
        },
        note(
            "walked",
            Clause::new()
                .subject(Pronoun::i())
                .adjunct(Pronoun::it().case(Case::Locative))
                .verb(verb("grair", Past)),
            "Va i vo o grairek.",
            "I stood on it.",
        ),
        note(
            "walked",
            Clause::new().subject(low("sneim")).predicate(low("glid")),
            "Sneim i glid.",
            "The filing is a lie.",
        ),
        note(
            "walked",
            Clause::new().negated().verb(Verb::new("dulp")),
            "Nu dulp.",
            "Do not dig.",
        ),
        note(
            "walked",
            Clause::new()
                .subject(low("relm"))
                .adjunct(low("skan").case(Case::Locative))
                .verb(verb("glim", Present)),
            "Relm i skan o glimem.",
            "A light gleams at night.",
        ),
        note(
            "walked",
            Clause::new()
                .subject(Pronoun::i())
                .negated()
                .verb(verb("draud", Past)),
            "Va i nu draudek.",
            "I wrote nothing.",
        ),
        note(
            "walked",
            Clause::new()
                .subject(Pronoun::i())
                .object(low("krund").case(Case::Accusative))
                .negated()
                .verb(verb("klim", Past)),
            "Va i krund u nu klimek.",
            "I did not climb the spine.",
        ),
        note(
            "walked",
            Clause::new()
                .subject(Pronoun::i())
                .object(low("vult").numeral(Numeral::new(3)).case(Case::Accusative))
                .verb(verb("trep", Past)),
            "Va i skop vult u trepek.",
            "I found three vaults.",
        ),
        note(
            "walked",
            Clause::new()
                .subject(low("shaug"))
                .negated()
                .verb(verb("plom", Future)),
            "Shaug i nu plomun.",
            "The guard will not say.",
        ),
        note(
            "walked",
            Clause::new()
                .object(low("krung").case(Case::Accusative))
                .negated()
                .verb(Verb::new("trost")),
            "Krung u nu trost.",
            "Do not believe the map.",
        ),
        // Sheet 2 — the lab's sheet. High Perpish.
        note(
            "filed",
            Clause::new()
                .subject(Noun::new("brog", "na"))
                .verb(verb("brend", Present)),
            "Brogna i brendem.",
            "The city rises.",
        ),
        note(
            "filed",
            Clause::new()
                .subject(Noun::new("tesk", "na"))
                .predicate(Noun::new("gont", "na")),
            "Teskna i gontna.",
            "The task is a gift.",
        ),
        // Sheet 3 — the old sheet. The lab's stamp, then one Runner's note.
        note(
            "old",
            Clause::new()
                .subject(Noun::new("krung", "na"))
                .predicate(Noun::new("sneim", "na")),
            "Krungna i sneimna.",
            "The map is filed.",
        ),
        note(
            "old",
            Clause::new()
                .subject(low("plon"))
                .adjunct(low("vasp").case(Case::Locative))
                .verb(verb("splut", Present)),
            "Plon i vasp o splutem.",
            "The road ends in the water.",
        ),
        // The section through Sarnom — a Surveyor's pencil.
        note(
            "section",
            Clause::new()
                .subject(low("turm"))
                .verb(verb("glups", Present)),
            "Turm i glupsem.",
            "The tower is short.",
        ),
        note(
            "section",
            Clause::new()
                .subject(low("relm"))
                .verb(verb("plen", Present)),
            "Relm i plenem.",
            "Light gets in.",
        ),
        note(
            "section",
            Clause::new()
                .object(low("golt").case(Case::Accusative))
                .negated()
                .verb(verb("spold", Past)),
            "Golt u nu spoldek.",
            "Nobody fixed the door.",
        ),
        note(
            "section",
            Clause::new()
                .subject(Pronoun::i())
                .object(Pronoun::it().case(Case::Accusative))
                .negated()
                .verb(verb("spet", Past)),
            "Va i vo u nu spetek.",
            "I did not look at it.",
        ),
        note(
            "section",
            Clause::new()
                .object(Pronoun::they().plural().case(Case::Accusative))
                .negated()
                .verb(Verb::new("klev")),
            "Ven u nu klev.",
            "Do not ask them.",
        ),
        note(
            "section",
            Clause::new()
                .subject(low("pulv"))
                .verb(verb("brend", Present)),
            "Pulv i brendem.",
            "The ash rises.",
        ),
        note(
            "section",
            Clause::new()
                .object(low("krung").numeral(Numeral::new(1)).case(Case::Accusative))
                .verb(Verb::new("bluk")),
            "Pik krung u bluk.",
            "Look at the first map.",
        ),
        note(
            "section",
            Clause::new()
                .subject(Pronoun::it())
                .verb(verb("bein", Present)),
            "Vo i beinem.",
            "It moves.",
        ),
        note(
            "section",
            Clause::new()
                .subject(Pronoun::they().plural())
                .adjunct(low("skan").case(Case::Locative))
                .verb(verb("plen", Present)),
            "Ven i skan o plenem.",
            "They go in at night.",
        ),
        note(
            "section",
            Clause::new()
                .subject(Pronoun::i())
                .object(low("vult").numeral(Numeral::new(6)).case(Case::Accusative))
                .verb(verb("trep", Past)),
            "Va i krip vult u trepek.",
            "I found six vaults.",
        ),
        note(
            "section",
            Clause::new()
                .subject(Pronoun::they().plural())
                .object(Pronoun::it().case(Case::Accusative))
                .verb(verb("hurn", Present)),
            "Ven i vo u hurnem.",
            "They hear it.",
        ),
        note(
            "section",
            Clause::new()
                .object(low("vasp").case(Case::Accusative))
                .verb(Verb::new("slont")),
            "Vasp u slont.",
            "Follow the water.",
        ),
        note(
            "section",
            Clause::new()
                .subject(low("klen"))
                .adjunct(low("skan").case(Case::Locative))
                .verb(verb("plosk", Present)),
            "Klen i skan o ploskem.",
            "Bread goes down at night.",
        ),
        note(
            "section",
            Clause::new()
                .subject(low("speip"))
                .verb(verb("plun", Present)),
            "Speip i plunem.",
            "The heat is coming.",
        ),
        note(
            "section",
            Clause::new()
                .object(low("vasp").case(Case::Accusative))
                .negated()
                .verb(Verb::new("smer")),
            "Vasp u nu smer.",
            "Do not foul the water.",
        ),
        note(
            "section",
            Clause::new()
                .object(low("krung").case(Case::Accusative))
                .mood(Mood::Must)
                .verb(verb("spreik", Present))
                .negated(),
            "Krung u si nu spreikem.",
            "A map must not be copied.",
        ),
    ]
}

/// Single words and short labels that sit on the sheets without a clause: each
/// root must exist in the lexicon.
const LABELS: &[(&str, &str, &str)] = &[
    ("walked", "krung", "map — the sheet title, KRUNG PIK"),
    ("walked", "prakt", "built — legend: raised"),
    ("walked", "stake", "bound to a contract — legend: staked"),
    ("walked", "vand", "walked — legend: filed"),
    ("walked", "trep", "found — legend: vault found"),
    ("walked", "gliv", "lives — legend: somebody is there"),
    ("walked", "plon", "road — legend: sea lane, vasp a plon"),
    ("section", "brend", "rise — toward the lab"),
    ("section", "plosk", "fall — toward the wall"),
    ("section", "floor", "the street's name for Flotom"),
    ("section", "grav", "old"),
    ("section", "blun", "hill — pik blun, one hill"),
    ("section", "sking", "ink — the lab's lines"),
    ("section", "kreik", "chalk — the walker's lines"),
    ("section", "sept", "seal — the lab's mark on a shut door"),
    ("section", "chot", "lift"),
    ("section", "zaul", "shift — the scale, pik zaul"),
    ("section", "speip", "heat — the filed depth of heat"),
    ("section", "nesk", "nest — the street's name for Gubom"),
    ("section", "brog", "city — brogna ha, out of the city"),
    ("walked", "vult", "vault — legend"),
    ("walked", "vasp", "water — legend: sea lane, vasp a plon"),
    ("old", "grav", "old — the sheet title, KRUNG GRAV"),
];

fn main() {
    for (index, note) in notes().iter().enumerate() {
        let rendered = note.sentence.render().unwrap_or_else(|error| {
            eprintln!("note {} ({}): {error}", index + 1, note.english);
            std::process::exit(1);
        });
        assert_eq!(rendered, note.perpish, "note {}", index + 1);
        println!("| {} | `{rendered}` | {} |", note.sheet, note.english);
    }
    let lexicon = Lexicon::embedded();
    for (sheet, root, english) in LABELS {
        assert!(
            lexicon.find_root(root).is_some(),
            "`{root}` is not a Perpish root"
        );
        println!("| {sheet} | `{root}` | {english} |");
    }
}
