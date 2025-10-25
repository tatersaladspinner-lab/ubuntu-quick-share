use gtk4::prelude::*;
use gtk4::{Box, Label, Orientation};

pub fn create_header() -> Box {
    let header_box = Box::new(Orientation::Vertical, 4);
    header_box.set_margin_top(16);
    header_box.set_margin_bottom(16);
    header_box.set_margin_start(16);
    header_box.set_margin_end(16);

    let title = Label::builder()
        .label("Gemini File Drop")
        .css_classes(vec!["title-1"])
        .build();

    let subtitle = Label::builder()
        .label("Send files to nearby devices on the same network.")
        .css_classes(vec!["subtitle"])
        .build();

    header_box.append(&title);
    header_box.append(&subtitle);

    header_box
}
