use gtk4 as gtk;
use gtk::prelude::*;

mod ui;

fn main() {
    //Init gtk app
    let app = gtk::Application::builder()
        .application_id("dev.potassium.kation")
        .build();
    
    app.connect_activate(ui::window::build);

    app.run();
}
