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

pub fn get_categories(entries: &[Entry]) -> Vec<String> {
    let mut categories = Vec::new();
    for entry in entries {
        if !categories.contains(&entry.category) {
            categories.push(entry.category.clone());
        }
    }
    categories.sort();
    categories.insert(0, String::from("All"));
    categories
}