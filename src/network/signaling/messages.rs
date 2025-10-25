// src/network/signaling/messages.rs
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone)]
#[serde(tag = "type")]
pub enum SignalMessage {
    Register { device_id: String, device_name: String },
    ListDevices,
    Offer { to: String, from: String, sdp: String },
    Answer { to: String, from: String, sdp: String },
    IceCandidate { to: String, from: String, candidate: String },
}