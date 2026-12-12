//! Report the embedded lexicon by register and class.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_lexicon
//! ```

use std::collections::BTreeMap;

use perpish::{Lexicon, Roles};

fn main() {
    let lexicon = Lexicon::embedded();
    let mut by_register: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_class: BTreeMap<String, usize> = BTreeMap::new();
    for root in lexicon.roots.iter().chain(lexicon.lore_roots.iter()) {
        *by_register
            .entry(format!("{:?}", root.register))
            .or_insert(0) += 1;
        *by_class.entry(format!("{:?}", root.class)).or_insert(0) += 1;
    }

    println!("# Perpish lexicon report\n");
    println!("| | Count |");
    println!("|---|---:|");
    println!("| Roots | {} |", lexicon.roots.len());
    println!("| Lore roots | {} |", lexicon.lore_roots.len());
    println!(
        "| All words | {} |",
        lexicon.roots.len() + lexicon.lore_roots.len()
    );
    println!(
        "| Naming pool (common roots) | {} |",
        lexicon.common_roots().count()
    );
    println!("| Name-only stems | {} |", lexicon.name_roots.len());
    println!("| Affixes | {} |", lexicon.affixes.len());
    println!("| Roles | {} |", Roles::embedded().len());

    println!("\n## By register\n");
    println!("| Register | Roots |");
    println!("|---|---:|");
    for (register, count) in &by_register {
        println!("| {register} | {count} |");
    }

    println!("\n## By class\n");
    println!("| Class | Roots |");
    println!("|---|---:|");
    for (class, count) in &by_class {
        println!("| {class} | {count} |");
    }

    println!("\n## Thin classes\n");
    let mut thin: Vec<_> = by_class.iter().filter(|(_, count)| **count < 15).collect();
    thin.sort_by_key(|(_, count)| **count);
    for (class, count) in thin {
        println!("- {class}: {count}");
    }
}
