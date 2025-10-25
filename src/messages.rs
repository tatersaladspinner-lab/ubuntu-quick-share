// src/messages.rs
use crate::types::Device;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum AppMessage {
    // File selection
    FilesSelected(Vec<PathBuf>),
    FilesCleared,

    // Device selection
    DeviceSelected(Device),
    DeviceListUpdated(Vec<Device>),

    // Transfer control
    StartTransfer,
    CancelTransfer,
    PauseTransfer,
    ResumeTransfer,

    // Transfer state updates
    TransferProgress { bytes_sent: u64, total_bytes: u64 },
    TransferCompleted,
    TransferFailed(String),

    // Connection state
    ConnectionEstablished(String),  // transport method
    ConnectionLost,

    // UI navigation
    NavigateToFileSelect,
    NavigateToDeviceList,
    NavigateToStaging,
    NavigateToTransfer,
}

// Message channel
pub type MessageSender = tokio::sync::mpsc::UnboundedSender<AppMessage>;
pub type MessageReceiver = tokio::sync::mpsc::UnboundedReceiver<AppMessage>;

pub fn create_channel() -> (MessageSender, MessageReceiver) {
    tokio::sync::mpsc::unbounded_channel()
}