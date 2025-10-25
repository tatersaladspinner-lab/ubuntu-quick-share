use crate::types::{Device, MockFile};
use gtk4::prelude::*;
use gtk4::{Box, Button, Label, Orientation};

pub fn show_staging_view(
    content_box: &Box,
    device: &Device,
    files: &[MockFile],
    on_start_transfer: impl Fn() + 'static,
) {
    let title = Label::builder()
        .label(&format!("Ready to send to {}", device.name))
        .css_classes(vec!["title-2"])
        .build();

    content_box.append(&title);

    let files_label = Label::builder()
        .label(&format!("Files to transfer: {}", files.len()))
        .build();
    content_box.append(&files_label);

    for file in files {
        let file_label = Label::builder()
            .label(&format!("  • {} ({} bytes)", file.name, file.size))
            .build();
        content_box.append(&file_label);
    }

    let start_button = Button::builder()
        .label("Start Transfer")
        .css_classes(vec!["suggested-action"])
        .build();

    start_button.connect_clicked(move |_| {
        on_start_transfer();
    });

    content_box.append(&start_button);
}
