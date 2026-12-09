use gtk4 as gtk;
use gtk::prelude::*;

pub fn build(app: &gtk::Application) {
    load_css();

    //create the app window
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Kation")
        .default_width(550)
        .default_height(400)
        .resizable(true)
        .build();

    //creates the main container
    let container = gtk::Box::new(gtk::Orientation::Vertical, 10);

    //search bar
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some("Search characters..."));

    //add search bar to the container
    container.append(&search);
    let grid = super::grid::build(&search);
    container.append(&grid);

    //adds the container to the window
    window.set_child(Some(&container));

    //Header to allow dragging
    let header = gtk::HeaderBar::new();
    let title = gtk::Label::new(Some("Kation"));
    header.set_title_widget(Some(&title));
    window.set_titlebar(Some(&header));

    //display
    window.present();

    //focus search bar
    search.grab_focus();
}


fn load_css() {
    //css provider
    let provider = gtk::CssProvider::new();

    //loads stylesheet
    provider.load_from_data(
        include_str!("../../resources/styles.css")
    );

    //applies css
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}