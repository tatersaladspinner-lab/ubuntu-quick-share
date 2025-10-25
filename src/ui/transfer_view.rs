use crate::types::{Device, MockFile, TransferStatus};
use gtk4::prelude::*;
use gtk4::{Box, Label, ProgressBar, Orientation};

pub fn show_transfer_view(
    content_box: &Box,
    device: &Device,
    files: &[MockFile],
    status: TransferStatus,
) {
    let title = Label::builder()
        .label(&format!("Transferring to {}", device.name))
        .css_classes(vec!["title-2"])
        .build();

    content_box.append(&title);

    let status_label = Label::builder()
        .label(status.as_str())
        .css_classes(vec!["heading"])
        .build();

    content_box.append(&status_label);

    let progress = ProgressBar::new();
    progress.set_fraction(match status {
        TransferStatus::Connecting => 0.3,
        TransferStatus::Transferring => 0.6,
        TransferStatus::Success => 1.0,
        TransferStatus::Failed => 1.0,
        TransferStatus::Idle => 0.0,
    });

    content_box.append(&progress);

    let files_label = Label::builder()
        .label(&format!("Sending {} file(s)", files.len()))
        .build();
    content_box.append(&files_label);
}
