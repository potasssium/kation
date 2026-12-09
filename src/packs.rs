use serde::Deserialize;
use std::fs;
use std::path::Path;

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