// src/ui/app_window.rs
use gtk4::prelude::*;
use gtk4::{Box, Label, ProgressBar, Button};
use std::rc::Rc;
use std::cell::RefCell;

pub struct AppWindow {
    pub window: gtk4::ApplicationWindow,
    pub content_box: Box,

    // Keep references to widgets for incremental updates
    pub file_list: Rc<RefCell<Option<gtk4::ListView>>>,
    pub device_list: Rc<RefCell<Option<gtk4::ListView>>>,
    pub progress_bar: Rc<RefCell<Option<ProgressBar>>>,
    pub status_label: Rc<RefCell<Option<Label>>>,
    pub connection_badge: Rc<RefCell<Option<Label>>>,
}

impl AppWindow {
    pub fn new(app: &gtk4::Application) -> Self {
        let window = gtk4::ApplicationWindow::builder()
            .application(app)
            .title("Quick Share")
            .default_width(600)
            .default_height(700)
            .build();

        let content_box = Box::new(gtk4::Orientation::Vertical, 0);
        window.set_child(Some(&content_box));

        Self {
            window,
            content_box,
            file_list: Rc::new(RefCell::new(None)),
            device_list: Rc::new(RefCell::new(None)),
            progress_bar: Rc::new(RefCell::new(None)),
            status_label: Rc::new(RefCell::new(None)),
            connection_badge: Rc::new(RefCell::new(None)),
        }
    }

    // Incremental update methods
    pub fn update_progress(&self, progress: f64) {
        if let Some(bar) = self.progress_bar.borrow().as_ref() {
            bar.set_fraction(progress);
        }
    }

    pub fn update_status(&self, text: &str) {
        if let Some(label) = self.status_label.borrow().as_ref() {
            label.set_text(text);
        }
    }

    pub fn update_connection_badge(&self, method: &str) {
        if let Some(badge) = self.connection_badge.borrow().as_ref() {
            badge.set_text(&format!("📡 {}", method));

            // Update CSS class based on method
            let style = match method {
                "TCP" => "connection-local",
                "WebRTC Direct" => "connection-p2p",
                "WebRTC Relay" => "connection-relay",
                _ => "connection-unknown",
            };
            badge.set_css_classes(&[style]);
        }
    }
}