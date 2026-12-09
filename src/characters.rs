use unicode_names2::name;

pub struct Character {
    pub symbol: char,
    pub name: String,
    pub codepoint: u32  //num unicode value
}

//gen a vector containing named unicode chars

pub fn generate_chars() -> Vec<Character> {
    //create empty vector to store the chars
    let mut characters = Vec::new();

    //Iterate through the entire code point range
    for codepoint in 0..=0x10FFFF {
        //convert the numerical code point into a valid char
        if let Some(symbol) = char::from_u32(codepoint) {
            if symbol.is_control() {
                continue;
            }

            if let Some(char_name) = name(symbol){
                characters.push(Character {
                    symbol, name: char_name.to_string(), codepoint
                });
            }
        }
    }
    characters
}