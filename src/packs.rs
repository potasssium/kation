use serde::Deserialize;
use std::fs;
use std::path::Path;
use crate::characters::Entry;

#[derive(Debug, Deserialize)]
pub struct PackEntry {
    pub text: String,
    pub name: String,
    pub category: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Pack {
    pub name: String,
    pub author: String,
    pub version: String,
    pub description: String,
    pub entries: Vec<PackEntry>,
}

pub fn load_pack(path: &Path) -> Result<Pack, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(path)?;
    let pack: Pack = serde_json::from_str(&contents)?;
    Ok(pack)
}

pub fn pack_to_entries(pack: Pack) -> Vec<Entry> {
    let mut entries = Vec::new();
    for item in pack.entries {
        let mut chars = item.text.chars();
        let codepoint = match (chars.next(), chars.next()) {
            (Some(symbol), None) => Some(symbol as u32),_ => None,
        };

        entries.push(Entry {
            text: item.text,
            name: item.name,
            category: item.category,
            tags: item.tags,
            codepoint,
        });
    }

    entries
}