use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum DeviceType {
    #[serde(rename = "PHONE")]
    Phone,
    #[serde(rename = "LAPTOP")]
    Laptop,
    #[serde(rename = "TABLET")]
    Tablet,
    #[serde(rename = "DESKTOP")]
    Desktop,
}

impl DeviceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            DeviceType::Phone => "Phone",
            DeviceType::Laptop => "Laptop",
            DeviceType::Tablet => "Tablet",
            DeviceType::Desktop => "Desktop",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub device_type: DeviceType,
    pub on_same_network: bool,
}

#[derive(Debug, Clone)]
pub struct MockFile {
    pub name: String,
    pub size: u64,
    pub file_type: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransferStatus {
    Idle,
    Connecting,
    Transferring,
    Success,
    Failed,
}

impl TransferStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TransferStatus::Idle => "Idle",
            TransferStatus::Connecting => "Connecting...",
            TransferStatus::Transferring => "Transferring...",
            TransferStatus::Success => "Success",
            TransferStatus::Failed => "Failed",
        }
    }
}
