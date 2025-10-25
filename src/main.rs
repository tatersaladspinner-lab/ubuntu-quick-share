mod types;
mod ui;
mod device;
mod transfer;
mod config;
mod error;
mod messages;
mod network;

use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Box, Orientation};
use gtk4::glib;
use std::cell::RefCell;
use std::rc::Rc;
use crate::network::{DeviceDiscovery, TransportManager};
use crate::transfer::simulate_transfer;

const APP_ID: &str = "com.ubuntu.quickshare";

fn load_external_css() {
    let provider = gtk4::CssProvider::new();

    // Try to load from resources directory
    if let Ok(css_data) = std::fs::read_to_string("resources/style.css") {
        provider.load_from_data(&css_data);

        gtk4::style_context_add_provider_for_display(
            &gtk4::gdk::Display::default().unwrap(),
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        println!("✅ Loaded external CSS from resources/style.css");
    } else {
        eprintln!("⚠️  Could not load resources/style.css");
    }
}

fn main() {
    let app = Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    // 1. Load CSS styles first
    ui::styles::load_styles();
    load_external_css();

    // 2. Load configuration
    let config = config::AppConfig::load().unwrap_or_else(|_| {
        eprintln!("Failed to load config, using defaults");
        config::AppConfig::test_config()
    });

    // 3. Create message channel
    let (message_tx, message_rx) = messages::create_channel();

    // 4. Initialize state with config
    let state = Rc::new(RefCell::new(AppState::new(message_tx.clone())));

    // 5. Create app window with widget holders
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Quick Share")
        .default_width(600)
        .default_height(700)
        .build();

    let content_box = Box::new(Orientation::Vertical, 12);
    content_box.set_margin_top(8);
    content_box.set_margin_bottom(8);
    content_box.set_margin_start(8);
    content_box.set_margin_end(8);
    window.set_child(Some(&content_box));

    // Add header
    let header = ui::header::create_header();
    content_box.append(&header);

    // Add file selector
    ui::file_selector::show_file_selector(&content_box, state.clone());

    // Add device list with some mock devices for testing
    let mock_devices = vec![
        types::Device {
            id: "device1".to_string(),
            name: "John's Phone".to_string(),
            device_type: types::DeviceType::Phone,
            on_same_network: true,
        },
        types::Device {
            id: "device2".to_string(),
            name: "Sarah's Laptop".to_string(),
            device_type: types::DeviceType::Laptop,
            on_same_network: true,
        },
    ];
    ui::device_list::show_device_list(&content_box, mock_devices);

    // Add status bar
    let status_bar = ui::statusbar::create_status_bar();
    content_box.append(&status_bar);

    // 6. Start device discovery
    let discovery = DeviceDiscovery::new(message_tx.clone()).unwrap();
    if let Err(e) = discovery.register_self("My Computer") {
        eprintln!("Failed to register self: {}", e);
    }
    if let Err(e) = discovery.start() {
        eprintln!("Failed to start discovery: {}", e);
    }

    // 7. Initialize networking
    let transport_manager = Rc::new(RefCell::new(
        TransportManager::new(&config)
    ));

    // 8. Start message processing loop
    setup_message_loop(message_rx, state, &content_box, transport_manager);

    window.present();
}

fn setup_message_loop(
    mut message_rx: messages::MessageReceiver,
    state: Rc<RefCell<AppState>>,
    content_box: &gtk4::Box,
    transport_manager: Rc<RefCell<TransportManager>>,
) {
    glib::spawn_future_local(async move {
        while let Some(msg) = message_rx.recv().await {
            match msg {
                messages::AppMessage::StartTransfer => {
                    let state_borrow = state.borrow();
                    if let Some(device) = &state_borrow.selected_device {
                        // Select best transport
                        let method = transport_manager.borrow()
                            .select_best_transport(device, device)
                            .await;

                        // Start actual transfer
                        simulate_transfer(device.clone(), state_borrow.selected_files.clone(), |status| {
                            println!("Status: {:?}", status);
                        }).await;
                    }
                }

                messages::AppMessage::TransferProgress { bytes_sent, total_bytes } => {
                    let progress = bytes_sent as f64 / total_bytes as f64;
                    println!("Transferring... {:.1}%", progress * 100.0);
                }

                // ... handle other messages
                _ => {}
            }
        }
    });
}

pub struct AppState {
    pub selected_files: Vec<types::MockFile>,
    pub selected_device: Option<types::Device>,
    pub transfer_progress: f64,
    pub connection_method: Option<String>,
    pub message_tx: messages::MessageSender,  // NEW: Send messages
}

impl AppState {
    pub fn new(message_tx: messages::MessageSender) -> Self {
        Self {
            selected_files: Vec::new(),
            selected_device: None,
            transfer_progress: 0.0,
            connection_method: None,
            message_tx,
        }
    }

    // Send messages instead of direct state mutation
    pub fn select_files(&self, files: Vec<std::path::PathBuf>) {
        let _ = self.message_tx.send(messages::AppMessage::FilesSelected(files));
    }

    pub fn start_transfer(&self) {
        let _ = self.message_tx.send(messages::AppMessage::StartTransfer);
    }
}
