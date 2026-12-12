//! A twenty-line Perpish scene, printed for reading aloud.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_phrases
//! ```
//!
//! The warden speaks High Perpish — the lab's filed register — and the reject
//! answers in Low: `Splekanu` against `Splek`, `mokna` against `mok`. Pronouns
//! are shared, and so is every particle.
//!
//! Each line prints the Perpish, a literal gloss in the order the words are
//! spoken, and the English. The gloss names every particle — `NOM`, `ACC`,
//! `GEN`, `DAT`, `LOC`, `ABL`, `ALL`, `INS`, `COM`, `PART`, `CAUS`, `VOC` — and
//! marks the sentient object with `PERSON`. Names are built with `Noun::name`
//! (High) or `Noun::low_name` (Low); common nouns with `Noun::new` or
//! `Noun::low`. The scene also carries a predicate (`Moknan i gontnan`), a
//! stative verb (`zilmem`) and a numeral (`skop`).

use perpish::{Case, Clause, Noun, Numeral, Pronoun, Tense, Verb};

struct Line {
    speaker: &'static str,
    register: &'static str,
    clause: Clause,
    gloss: &'static str,
    english: &'static str,
}

fn main() {
    println!("Perpish — a scene from the vat hall\n");
    for (index, line) in scene().iter().enumerate() {
        let number = index + 1;
        let rendered = match line.clause.render() {
            Ok(rendered) => rendered,
            Err(error) => {
                eprintln!("line {number}: {error}");
                std::process::exit(1);
            }
        };
        let speaker = line.speaker;
        let register = line.register;
        let gloss = line.gloss;
        let english = line.english;
        println!("{number:>3}. {speaker:<9} {register:<5} {rendered}");
        println!("     {:<9} {:<5} {gloss}", "", "");
        println!("     {:<9} {:<5} \"{english}\"", "", "");
        println!();
    }
}

fn scene() -> Vec<Line> {
    vec![
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Noun::new("vot", "ku"))
                .verb(Verb::new("sprok").tense(Tense::Present)),
            gloss: "vat-NOM wake-PRS",
            english: "The vat wakes.",
        },
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Noun::name("splek", "kanu"))
                .verb(Verb::new("plen").tense(Tense::Past)),
            gloss: "Splekanu-NOM enter-PST",
            english: "Splekanu entered.",
        },
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .object(Noun::name("splek", "kanu").case(Case::Accusative))
                .verb(Verb::new("glot").tense(Tense::Present).sentient_object()),
            gloss: "Woltku-NOM Splekanu-ACC see-PRS-PERSON",
            english: "Woltku sees Splekanu.",
        },
        Line {
            speaker: "WOLTKU",
            register: "High",
            clause: Clause::new()
                .subject(Pronoun::you())
                .object(Pronoun::i().case(Case::Accusative))
                .verb(Verb::new("kund").tense(Tense::Present).sentient_object())
                .question(),
            gloss: "you-NOM I-ACC know-PRS-PERSON Q",
            english: "Do you know me?",
        },
        Line {
            speaker: "SPLEKANU",
            register: "Low",
            clause: Clause::new()
                .subject(Pronoun::i())
                .object(Pronoun::you().case(Case::Accusative))
                .verb(Verb::new("kund").tense(Tense::Present).sentient_object())
                .negated(),
            gloss: "I-NOM you-ACC NEG know-PRS-PERSON",
            english: "I do not know you.",
        },
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Noun::name("splek", "kanu"))
                .verb(Verb::new("zilm").tense(Tense::Present)),
            gloss: "Splekanu-NOM quiet-PRS",
            english: "Splekanu is quiet.",
        },
        Line {
            speaker: "WOLTKU",
            register: "High",
            clause: Clause::new()
                .subject(Pronoun::i())
                .object(
                    Noun::new("mok", "na")
                        .numeral(Numeral::new(3))
                        .adjective("glim")
                        .plural()
                        .case(Case::Accusative),
                )
                .adjunct(Pronoun::you().case(Case::Dative))
                .verb(Verb::new("dant").tense(Tense::Present)),
            gloss: "I-NOM three gleaming coin-PL-ACC you-DAT give-PRS",
            english: "I give three gleaming coins to you.",
        },
        Line {
            speaker: "WOLTKU",
            register: "High",
            clause: Clause::new()
                .subject(Noun::new("mok", "na").plural())
                .predicate(Noun::new("gont", "na").plural()),
            gloss: "coin-PL-NOM gift-PL",
            english: "The coins are gifts.",
        },
        Line {
            speaker: "SPLEKANU",
            register: "Low",
            clause: Clause::new()
                .subject(Pronoun::i())
                .object(Noun::low("mok").case(Case::Partitive))
                .verb(Verb::new("kapt").tense(Tense::Present)),
            gloss: "I-NOM coin-PART take-PRS",
            english: "I take some of the coins.",
        },
        Line {
            speaker: "WOLTKU",
            register: "High",
            clause: Clause::new()
                .subject(Pronoun::you())
                .object(Noun::new("mok", "na").plural().case(Case::Accusative))
                .verb(Verb::new("huld").tense(Tense::Present))
                .question(),
            gloss: "you-NOM coin-PL-ACC hold-PRS Q",
            english: "Do you hold the coins?",
        },
        Line {
            speaker: "SPLEKANU",
            register: "Low",
            clause: Clause::new()
                .subject(Pronoun::i())
                .object(Pronoun::it().plural().case(Case::Accusative))
                .verb(Verb::new("huld").tense(Tense::Present)),
            gloss: "I-NOM it-PL-ACC hold-PRS",
            english: "I hold them.",
        },
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .object(
                    Noun::new("mok", "na")
                        .possessor(Noun::name("splek", "kanu"))
                        .plural()
                        .case(Case::Accusative),
                )
                .verb(Verb::new("kapt").tense(Tense::Present)),
            gloss: "Woltku-NOM Splekanu-GEN coin-PL-ACC take-PRS",
            english: "Woltku takes Splekanu's coins.",
        },
        Line {
            speaker: "SPLEKANU",
            register: "Low",
            clause: Clause::new()
                .subject(Pronoun::i())
                .adjunct(Noun::low_name("wolt").case(Case::Dative))
                .verb(Verb::new("tesk").tense(Tense::Future))
                .negated(),
            gloss: "I-NOM Wolt-DAT NEG work-FUT",
            english: "I will not work for Wolt.",
        },
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .adjunct(Noun::name("splek", "kanu").case(Case::Comitative))
                .adjunct(Noun::new("vult", "ku").case(Case::Allative))
                .verb(Verb::new("vand").tense(Tense::Present)),
            gloss: "Woltku-NOM Splekanu-COM vault-ALL walk-PRS",
            english: "Woltku walks with Splekanu to the vault.",
        },
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Noun::name("splek", "kanu"))
                .object(Noun::name("wolt", "ku").case(Case::Accusative))
                .verb(Verb::new("slont").tense(Tense::Present).sentient_object()),
            gloss: "Splekanu-NOM Woltku-ACC follow-PRS-PERSON",
            english: "Splekanu follows Woltku.",
        },
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Pronoun::they().plural())
                .adjunct(Noun::new("vult", "ku").case(Case::Locative))
                .verb(Verb::new("bost").tense(Tense::Present)),
            gloss: "they-PL-NOM vault-LOC wait-PRS",
            english: "They wait in the vault.",
        },
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .object(Noun::new("golt", "ku").case(Case::Accusative))
                .verb(Verb::new("huld").tense(Tense::Present)),
            gloss: "Woltku-NOM door-ACC hold-PRS",
            english: "Woltku holds the door.",
        },
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Noun::name("splek", "kanu"))
                .adjunct(Noun::new("faum", "na").case(Case::Causal))
                .verb(Verb::new("skold").tense(Tense::Past)),
            gloss: "Splekanu-NOM hunger-CAUS shout-PST",
            english: "Splekanu shouted because of hunger.",
        },
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Noun::name("splek", "kanu"))
                .object(Noun::new("golt", "ku").case(Case::Accusative))
                .adjunct(Noun::new("halp", "na").case(Case::Instrumental))
                .verb(Verb::new("brek").tense(Tense::Present)),
            gloss: "Splekanu-NOM door-ACC hand-INS break-PRS",
            english: "Splekanu breaks the door with a hand.",
        },
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .object(Noun::name("splek", "kanu").case(Case::Accusative))
                .verb(Verb::new("grob").tense(Tense::Present).sentient_object()),
            gloss: "Woltku-NOM Splekanu-ACC grab-PRS-PERSON",
            english: "Woltku grabs Splekanu.",
        },
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Noun::name("splek", "kanu"))
                .adjunct(Noun::new("vult", "ku").case(Case::Ablative))
                .verb(Verb::new("frop").tense(Tense::Present)),
            gloss: "Splekanu-NOM vault-ABL flee-PRS",
            english: "Splekanu flees from the vault.",
        },
        Line {
            speaker: "NARRATOR",
            register: "High",
            clause: Clause::new()
                .subject(Noun::name("wolt", "ku").adjective("slom"))
                .verb(Verb::new("slont").tense(Tense::Future))
                .negated(),
            gloss: "slow Woltku-NOM NEG follow-FUT",
            english: "Slow Woltku will not follow.",
        },
        Line {
            speaker: "SPLEKANU",
            register: "Low",
            clause: Clause::new()
                .address(Noun::low_name("wolt"))
                .subject(Pronoun::i())
                .verb(Verb::new("drend").tense(Tense::Present))
                .negated(),
            gloss: "Wolt-VOC I-NOM NEG fear-PRS",
            english: "Wolt, I do not fear.",
        },
    ]
}
