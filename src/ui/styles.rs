// src/ui/styles.rs
pub const APP_STYLES: &str = r#"
.connection-local {
    background-color: #4caf50;
    color: white;
    padding: 4px 12px;
    border-radius: 12px;
    font-weight: bold;
}

.connection-p2p {
    background-color: #2196f3;
    color: white;
    padding: 4px 12px;
    border-radius: 12px;
    font-weight: bold;
}

.connection-relay {
    background-color: #ff9800;
    color: white;
    padding: 4px 12px;
    border-radius: 12px;
    font-weight: bold;
}

.transfer-progress {
    min-height: 24px;
}

.error-banner {
    background-color: #f44336;
    color: white;
    padding: 12px;
    border-radius: 6px;
}
"#;

pub fn load_styles() {
    let provider = gtk4::CssProvider::new();
    provider.load_from_data(APP_STYLES);

    gtk4::style_context_add_provider_for_display(
        &gtk4::gdk::Display::default().unwrap(),
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}