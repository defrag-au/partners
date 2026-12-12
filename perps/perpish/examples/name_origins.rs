//! Print the token path's opaque share for a read-through.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example name_origins
//! ```
//!
//! Each line is `label<TAB>filed|bare`. The labels are the real token sequence
//! for seed 1, so this is the share the collection will carry: a filed name
//! takes a short class stem and a role, a bare one is an unfiled designation.

use perpish::{NameOrigin, PerpishCloneBook};

fn main() {
    let book = PerpishCloneBook::new(1);
    for token in 0..1_000 {
        let key = format!("token:{token}");
        let label = book.label_for(&key).expect("label");
        if label.origin == NameOrigin::Opaque {
            let form = if label.filed { "filed" } else { "bare" };
            println!("{}\t{form}", label.value);
        }
    }
}
