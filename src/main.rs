use gtk4 as gtk;
use gtk::prelude::*;

mod ui;
mod characters;

fn main() {

    // Generate the Unicode character database
    let database = characters::generate_chars();

// Print the total number of generated characters
    println!("Loaded {} characters", database.len());

// Print the first 20 characters
    for characters in database.iter().take(20) {

    // Display the symbol, hexadecimal code point and name
    println!(
        "{} | U+{:04X} | {}",
        characters.symbol,
        characters.codepoint,
        characters.name
    );
    }
    //Init gtk app
    let app = gtk::Application::builder()
        .application_id("dev.potassium.kation")
        .build();
    
    app.connect_activate(ui::window::build);

    app.run();
}
