use crate::types::MockFile;
use gtk4::prelude::*;
use gtk4::{Box, Button, Label, Orientation};
use std::cell::RefCell;
use std::rc::Rc;

pub fn show_file_selector<T>(content_box: &Box, _state: Rc<RefCell<T>>) {
    content_box.set_property("margin-top", 32);
    content_box.set_property("margin-bottom", 32);
    content_box.set_property("margin-start", 32);
    content_box.set_property("margin-end", 32);

    let instructions = Label::builder()
        .label("Select files to share")
        .css_classes(vec!["title-2"])
        .build();

    let file_button = Button::builder()
        .label("Choose Files")
        .css_classes(vec!["suggested-action"])
        .build();

    file_button.connect_clicked(|_| {
        show_file_dialog();
    });

    content_box.append(&instructions);
    content_box.append(&file_button);
}

fn show_file_dialog() {
    let demo_files = vec![
        MockFile {
            name: "document.pdf".to_string(),
            size: 2048000,
            file_type: "application/pdf".to_string(),
        },
        MockFile {
            name: "image.png".to_string(),
            size: 5120000,
            file_type: "image/png".to_string(),
        },
    ];

    for file in demo_files {
        println!("Selected: {}", file.name);
    }
}
