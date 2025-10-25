// src/ui/error_dialog.rs
use gtk4::prelude::*;
use gtk4::{Window, MessageDialog, ButtonsType, MessageType};
use crate::error::TransferError;

pub struct ErrorDialog;

impl ErrorDialog {
    pub fn show(parent: &Window, error: &TransferError) {
        let dialog = MessageDialog::new(
            Some(parent),
            gtk4::DialogFlags::MODAL,
            MessageType::Error,
            ButtonsType::Ok,
            &error.user_message(),
        );

        // Add recovery suggestion if available
        if let Some(suggestion) = error.recovery_suggestion() {
            dialog.set_secondary_text(Some(&suggestion));
        }

        dialog.run_async(|_, _| {});
    }

    pub fn show_with_retry<F>(
        parent: &Window,
        error: &TransferError,
        retry_callback: F,
    ) where
        F: Fn() + 'static,
    {
        let dialog = MessageDialog::new(
            Some(parent),
            gtk4::DialogFlags::MODAL,
            MessageType::Error,
            ButtonsType::OkCancel,
            &error.user_message(),
        );

        if let Some(suggestion) = error.recovery_suggestion() {
            dialog.set_secondary_text(Some(&suggestion));
        }

        dialog.run_async(move |_, response| {
            if response == gtk4::ResponseType::Ok {
                retry_callback();
            }
        });
    }
}