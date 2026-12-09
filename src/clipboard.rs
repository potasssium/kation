use gtk4 as gtk;
use gtk::prelude::*;

pub fn copy(text: &str) {
    if let Some(display) = gtk::gdk::Display::default() {
        let clipboard = display.clipboard();
        clipboard.set_text(text);
    }
}