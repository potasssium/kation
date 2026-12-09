use gtk4 as gtk;
use gtk::prelude::*;
mod clipboard;
mod characters;
mod packs;
mod library;
mod ui;

fn main() {
    // Create the GTK application
    let app = gtk::Application::builder()
        .application_id("dev.potassium.kation")
        .build();

    // Build the window when the application starts
    app.connect_activate(ui::window::build);

    // Run the application
    app.run();
}