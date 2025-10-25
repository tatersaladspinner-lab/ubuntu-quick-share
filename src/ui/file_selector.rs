use crate::types::MockFile;
use gtk4::prelude::*;
use gtk4::{Box, Button, Label};
use std::cell::RefCell;
use std::rc::Rc;

pub fn show_file_selector<T>(content_box: &Box, _state: Rc<RefCell<T>>) {
    // Create a container for the file selector with proper margins
    let file_selector_box = Box::new(gtk4::Orientation::Vertical, 8);
    file_selector_box.set_margin_top(32);
    file_selector_box.set_margin_bottom(32);
    file_selector_box.set_margin_start(32);
    file_selector_box.set_margin_end(32);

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

    file_selector_box.append(&instructions);
    file_selector_box.append(&file_button);

    // Add the file selector box to the main content box
    content_box.append(&file_selector_box);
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
