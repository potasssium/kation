use gtk4 as gtk;
use gtk::prelude::*;

use crate::characters::generate_chars;

pub fn build() -> gtk::ScrolledWindow { //scrollable
    let characters = generate_chars();
    let model = gtk::StringList::new(&[]);

    //add each symbol to the model
    for character in &characters {
        model.append(&character.symbol.to_string());
    }
    let selection = gtk::SingleSelection::new(Some(model));
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {

        let item = item.downcast_ref::<gtk::ListItem>().unwrap();
        let label = gtk::Label::new(None);
        label.set_size_request(48, 48);
        label.add_css_class("character");
        item.set_child(Some(&label));
    });

    //update grid cell when assigned char
    factory.connect_bind(|_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().unwrap();
        let label = item.child().unwrap().downcast::<gtk::Label>().unwrap();
        let character = item.item().unwrap().downcast::<gtk::StringObject>().unwrap();
        label.set_text(&character.string());    //display char
    });

    //create grid using selection model and factory
    let grid = gtk::GridView::new(Some(selection), Some(factory));

    grid.set_min_columns(4);
    grid.set_max_columns(10);

    let scroll = gtk::ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_child(Some(&grid));

    scroll
}