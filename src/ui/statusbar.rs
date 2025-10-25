use gtk4::prelude::*;
use gtk4::{Box, Label, Orientation, ScrolledWindow};

pub fn create_status_bar() -> Box {
    let status_box = Box::new(Orientation::Vertical, 0);
    status_box.set_margin_top(8);
    status_box.set_margin_bottom(8);
    status_box.set_margin_start(8);
    status_box.set_margin_end(8);

    let scrolled = ScrolledWindow::new();
    scrolled.set_hexpand(true);
    scrolled.set_vexpand(true);
    scrolled.set_max_content_height(150);
    scrolled.set_propagate_natural_height(true);

    let logs_label = Label::builder()
        .label("No activity yet...")
        .wrap(true)
        .selectable(true)
        .build();

    scrolled.set_child(Some(&logs_label));
    status_box.append(&scrolled);

    status_box
}
