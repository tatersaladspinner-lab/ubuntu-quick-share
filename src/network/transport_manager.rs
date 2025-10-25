// src/network/transport_manager.rs
use crate::types::Device;
use crate::config::AppConfig;
use anyhow::Result;

#[derive(Debug, Clone, Copy)]
pub enum TransportMethod {
    DirectTCP,      // Same network: 50-100 MB/s
    WebRTCDirect,   // Cross-network P2P: 10-50 MB/s
    WebRTCRelay,    // TURN fallback: 5-25 MB/s
}

pub struct TransportManager {
    config: AppConfig,
}

impl TransportManager {
    pub fn new(config: &AppConfig) -> Self {
        Self {
            config: config.clone(),
        }
    }

    pub async fn select_best_transport(
        &self,
        local_device: &Device,
        remote_device: &Device,
    ) -> TransportMethod {
        // Priority 1: Same network = use your existing TCP design
        if self.is_same_subnet(local_device, remote_device) {
            return TransportMethod::DirectTCP;
        }

        // Priority 2: Different networks = WebRTC
        // Most connections (75-80%) will succeed with direct P2P
        TransportMethod::WebRTCDirect

        // Note: TURN relay is automatic fallback in webrtc-rs
        // if direct P2P fails during ICE negotiation
    }

    fn is_same_subnet(&self, local: &Device, remote: &Device) -> bool {
        // Placeholder: Implement subnet check logic
        // For now, assume same if both on_same_network
        local.on_same_network && remote.on_same_network
    }
}