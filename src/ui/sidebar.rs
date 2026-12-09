use gtk4 as gtk;
use gtk::prelude::*;

pub fn build(categories: &[String]) -> gtk::ListBox {
    let sidebar = gtk::ListBox::new();
    sidebar.set_selection_mode(gtk::SelectionMode::Single);
    sidebar.add_css_class("sidebar");
    for category in categories {
        let row = gtk::ListBoxRow::new();
        let label = gtk::Label::new(Some(category));
        label.set_xalign(0.0);
        row.set_child(Some(&label));
        sidebar.append(&row);
    }
    sidebar
}