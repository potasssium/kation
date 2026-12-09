use gtk4 as gtk;
use gtk::prelude::*;
use gtk::{gio, glib};
use std::rc::Rc;
use std::cell::RefCell;
use crate::characters::Entry;
use crate::clipboard;

pub fn build(search: &gtk::SearchEntry, sidebar: &gtk::ListBox, entries: Vec<Entry>) -> gtk::ScrolledWindow {
    let model = gio::ListStore::new::<glib::BoxedAnyObject>();
    for entry in entries {
        model.append(&glib::BoxedAnyObject::new(entry));
    }

    let query = Rc::new(RefCell::new(String::new()));
    let filter_query = Rc::clone(&query);
    let category = Rc::new(RefCell::new(String::from("All")));
    let filter_category = Rc::clone(&category);
    let filter = gtk::CustomFilter::new(move |object| {
        let object = object.downcast_ref::<glib::BoxedAnyObject>().unwrap();
        let character = object.borrow::<Entry>();
        let query = filter_query.borrow();
        let category = filter_category.borrow();
        if category.as_str() != "All" && character.category.as_str() != category.as_str() {
            return false;
        }
        if query.is_empty() {
            return true;
        }

        character.name.to_lowercase().contains(query.as_str())
            || character.text.to_lowercase().contains(query.as_str())
            || character.category.to_lowercase().contains(query.as_str())
            || character.tags.iter().any(|tag| {
                tag.to_lowercase().contains(query.as_str())
            })
            || character.codepoint.is_some_and(|codepoint| {
                format!("U+{:04X}", codepoint).to_lowercase().contains(query.as_str())
            })
    });

    let filtered_model = gtk::FilterListModel::new(Some(model), Some(filter.clone()));
    filtered_model.set_incremental(true);
    let search_filter = filter.clone();
    search.connect_search_changed(move |entry| {
        *query.borrow_mut() = entry.text().to_lowercase(); //replace previous query with current text
        search_filter.changed(gtk::FilterChange::Different);
    });

    sidebar.connect_row_selected(move |_, row| {
        if let Some(row) = row {
            let label = row.child().unwrap().downcast::<gtk::Label>().unwrap();
            *category.borrow_mut() = label.text().to_string();
        } else {
            *category.borrow_mut() = String::from("All");
        }
        filter.changed(gtk::FilterChange::Different);
    });

    let selection = gtk::SingleSelection::new(Some(filtered_model));
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().unwrap();
        let label = gtk::Label::new(None);
        label.set_size_request(48, 48);
        label.add_css_class("character");
        item.set_child(Some(&label));
    });

    factory.connect_bind(|_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().unwrap();
        let label = item.child().unwrap().downcast::<gtk::Label>().unwrap();
        let object = item.item().unwrap().downcast::<glib::BoxedAnyObject>().unwrap();
        let character = object.borrow::<Entry>();
        label.set_text(&character.text);
        label.set_tooltip_text(Some(&character.name));
    });

    let grid = gtk::GridView::new(Some(selection), Some(factory));
    grid.set_min_columns(4);
    grid.set_max_columns(10);
    grid.set_single_click_activate(true);
    grid.connect_activate(|grid, position| {
        if let Some(model) = grid.model() {
            if let Some(item) = model.item(position) {
                let object = item.downcast::<glib::BoxedAnyObject>().unwrap();
                let character = object.borrow::<Entry>();
                clipboard::copy(&character.text);
            }
        }
    });
    let scroll = gtk::ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_child(Some(&grid));

    scroll
}