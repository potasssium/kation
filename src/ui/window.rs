use gtk4 as gtk;
use gtk::prelude::*;

pub fn build(app: &gtk::Application) {
    load_css();

    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Kation")
        .default_width(700)
        .default_height(450)
        .resizable(true)
        .build();

    let entries = crate::library::load_library();
    let categories = crate::library::get_categories(&entries);
    let container = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    let sidebar = super::sidebar::build(&categories);
    let sidebar_scroll = gtk::ScrolledWindow::new();
    sidebar_scroll.set_size_request(150, -1);
    sidebar_scroll.set_child(Some(&sidebar));

    let content = gtk::Box::new(gtk::Orientation::Vertical, 10);
    content.add_css_class("content");
    content.set_hexpand(true);

    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some("Search symbols..."));

    let grid = super::grid::build(&search, &sidebar, entries);
    sidebar.select_row(sidebar.row_at_index(0).as_ref());
    content.append(&search);
    content.append(&grid);

    container.append(&sidebar_scroll);
    container.append(&content);

    window.set_child(Some(&container));
    window.present();
    search.grab_focus();
}

fn load_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(
        include_str!("../../resources/styles.css")
    );

    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}