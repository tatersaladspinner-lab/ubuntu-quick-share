// src/error.rs
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TransferError {
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),

    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Transfer cancelled by user")]
    Cancelled,

    #[error("Network timeout after {0} seconds")]
    Timeout(u64),

    #[error("Peer rejected transfer")]
    Rejected,

    #[error("WebRTC error: {0}")]
    WebRTC(String),

    #[error("Signaling error: {0}")]
    Signaling(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("WebRTC error: {0}")]
    WebRTCFrom(#[from] webrtc::Error),
}

// User-friendly error messages
impl TransferError {
    pub fn user_message(&self) -> String {
        match self {
            Self::ConnectionFailed(details) =>
                format!("Unable to connect to device. {}", details),
            Self::FileNotFound(path) =>
                format!("File not found: {}", path),
            Self::Cancelled =>
                "Transfer was cancelled.".to_string(),
            Self::Timeout(secs) =>
                format!("Connection timed out after {} seconds. Check network connection.", secs),
            Self::Rejected =>
                "The other device declined the transfer.".to_string(),
            Self::WebRTC(details) =>
                format!("Connection error: {}. Try again or use a different network.", details),
            Self::Signaling(details) =>
                format!("Could not reach coordination server: {}", details),
            Self::Io(err) =>
                format!("File error: {}", err),
            Self::WebRTCFrom(err) =>
                format!("WebRTC error: {}", err),
        }
    }

    pub fn recovery_suggestion(&self) -> Option<String> {
        match self {
            Self::ConnectionFailed(_) | Self::Timeout(_) =>
                Some("Check that both devices are online and try again.".to_string()),
            Self::WebRTC(_) =>
                Some("Ensure you're not behind a restrictive firewall.".to_string()),
            Self::Signaling(_) =>
                Some("Check your internet connection and signaling server settings.".to_string()),
            _ => None,
        }
    }
}