//! Count the Perpish name space, frame by frame.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_capacity
//! ```
//!
//! [`NameBook`](perpish::NameBook) uses a retry sampler, so it can stop before
//! the full space is reached. This example enumerates every combination the
//! current frames allow and reports the deduplicated valid total.
//!
//! The `linked` column is the current generator. `concat` is the same space if
//! the linking vowel were dropped from compounds; it is a planning column, not
//! the runtime behaviour. Use both to decide how much lexicon headroom a 5k
//! collection needs.

use std::collections::BTreeSet;

use perpish::lexicon::{Lexicon, Slot, root_matches};
use perpish::{Frame, morphology, validate};

#[derive(Clone, Copy)]
enum Join {
    Linked,
    Concatenated,
}

fn main() {
    let lexicon = Lexicon::embedded();
    let mut linked_all: BTreeSet<String> = BTreeSet::new();
    let mut concat_all: BTreeSet<String> = BTreeSet::new();
    println!("{:<18} {:>6} {:>6}", "frame", "linked", "concat");
    for frame in &lexicon.frames {
        let linked = frame_names(lexicon, frame, Join::Linked);
        let concat = frame_names(lexicon, frame, Join::Concatenated);
        println!("{:<18} {:>6} {:>6}", frame.id, linked.len(), concat.len());
        linked_all.extend(linked);
        concat_all.extend(concat);
    }
    println!(
        "{:<18} {:>6} {:>6}",
        "unique",
        linked_all.len(),
        concat_all.len()
    );
}

fn frame_names(lexicon: &Lexicon, frame: &Frame, join: Join) -> BTreeSet<String> {
    let root_slots: Vec<Slot> = frame
        .slots
        .iter()
        .copied()
        .filter(|slot| {
            matches!(
                slot,
                Slot::Root | Slot::Body | Slot::Gear | Slot::Food | Slot::Animal
            )
        })
        .collect();
    let affix_slot = frame
        .slots
        .iter()
        .copied()
        .find(|slot| matches!(slot, Slot::Dim | Slot::Agent | Slot::Pej));
    let mut names = BTreeSet::new();

    if frame.slots.contains(&Slot::Loan) {
        let Some(affix_slot) = affix_slot else {
            return names;
        };
        for loan in lexicon
            .roots
            .iter()
            .filter(|root| root_matches(Slot::Loan, root))
        {
            for affix in lexicon.affixes_with_role(affix_role(affix_slot)) {
                let value = morphology::suffix(loan, affix);
                let value = morphology::capitalize(&value);
                if validate::is_valid(&value) {
                    names.insert(value);
                }
            }
        }
        return names;
    }

    match root_slots.as_slice() {
        [one, two] => {
            for first in lexicon.roots.iter().filter(|root| root_matches(*one, root)) {
                for second in lexicon.roots.iter().filter(|root| root_matches(*two, root)) {
                    if first.id == second.id {
                        continue;
                    }
                    let value = match join {
                        Join::Linked => morphology::compound(first, second),
                        Join::Concatenated => {
                            let first_id = &first.id;
                            let second_id = &second.id;
                            format!("{first_id}{second_id}")
                        }
                    };
                    let value = morphology::capitalize(&value);
                    if validate::is_valid(&value) {
                        names.insert(value);
                    }
                }
            }
        }
        [one] => {
            let Some(affix_slot) = affix_slot else {
                return names;
            };
            for root in lexicon.roots.iter().filter(|root| root_matches(*one, root)) {
                for affix in lexicon.affixes_with_role(affix_role(affix_slot)) {
                    let value = morphology::suffix(root, affix);
                    let value = morphology::capitalize(&value);
                    if validate::is_valid(&value) {
                        names.insert(value);
                    }
                }
            }
        }
        _ => {}
    }
    names
}

fn affix_role(slot: Slot) -> &'static str {
    match slot {
        Slot::Dim => "dim",
        Slot::Agent => "agent",
        Slot::Pej => "pej",
        _ => unreachable!("only affix slots reach this function"),
    }
}
