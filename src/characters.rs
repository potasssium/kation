use unicode_names2::name;

#[derive(Debug, Clone)]
pub struct Entry {
    pub text: String,          
    pub name: String,           
    pub category: String,       
    pub tags: Vec<String>,      
    pub codepoint: Option<u32>, // Optional Unicode code point
}

pub fn generate_characters() -> Vec<Entry> {
    let mut entries = Vec::new();
    for codepoint in 0..=0x10FFFF {
        if let Some(symbol) = char::from_u32(codepoint) {
            if symbol.is_control() {
                continue;
            }
            if let Some(character_name) = name(symbol) {
                entries.push(Entry {
                    text: symbol.to_string(),
                    name: character_name.to_string(),
                    category: String::from("Unicode"),
                    tags: Vec::new(),
                    codepoint: Some(codepoint),
                });
            }
        }
    }
    
    entries
}