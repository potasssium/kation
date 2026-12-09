use crate::characters::{Entry, generate_characters};
use crate::packs::{load_pack, pack_to_entries};
use std::path::Path;

pub fn load_library() -> Vec<Entry> {
    let mut entries = generate_characters();
    let path = Path::new("resources/packs/deviders.json");

    match load_pack(path) {
        Ok(pack) => {
            entries.extend(pack_to_entries(pack));
        }
        Err(error) => {
            eprintln!("Failed to load pack: {}", error);
        }
    }

    entries
}