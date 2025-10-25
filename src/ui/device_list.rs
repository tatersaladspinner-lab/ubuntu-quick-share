use crate::types::Device;
use gtk4::prelude::*;
use gtk4::{Box, Button, Label, Orientation};

pub fn show_device_list(content_box: &Box, devices: Vec<Device>) {
    let title = Label::builder()
        .label("Select a device")
        .css_classes(vec!["title-2"])
        .build();

    content_box.append(&title);

    for device in devices {
        if device.on_same_network {
            let device_clone = device.clone();
            let button = Button::builder()
                .label(&format!(
                    "{} ({})",
                    device.name,
                    device.device_type.as_str()
                ))
                .build();

            button.connect_clicked(move |_| {
                println!("Selected device: {}", device_clone.name);
            });

            content_box.append(&button);
        }
    }
}
