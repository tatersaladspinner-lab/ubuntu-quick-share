use crate::types::Device;
use gtk4::prelude::*;
use gtk4::{Box, Button, Label};

pub fn show_device_list(content_box: &Box, devices: Vec<Device>) {
    // Create a container for the device list with proper margins
    let device_list_box = Box::new(gtk4::Orientation::Vertical, 8);
    device_list_box.set_margin_top(16);
    device_list_box.set_margin_bottom(16);
    device_list_box.set_margin_start(32);
    device_list_box.set_margin_end(32);

    let title = Label::builder()
        .label("Select a device")
        .css_classes(vec!["title-2"])
        .build();

    device_list_box.append(&title);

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

            device_list_box.append(&button);
        }
    }

    // Add the device list box to the main content box
    content_box.append(&device_list_box);
}
