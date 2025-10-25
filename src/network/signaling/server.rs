// src/network/signaling/server.rs
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use futures_util::{StreamExt, SinkExt};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Serialize, Deserialize, Clone)]
#[serde(tag = "type")]
enum SignalMessage {
    Register { device_id: String, device_name: String },
    ListDevices,
    Offer { to: String, from: String, sdp: String },
    Answer { to: String, from: String, sdp: String },
    IceCandidate { to: String, from: String, candidate: String },
}

type DeviceRegistry = Arc<Mutex<HashMap<String, tokio::sync::mpsc::Sender<String>>>>;

pub async fn run_server(port: u16) -> Result<(), anyhow::Error> {
    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr).await?;
    let devices: DeviceRegistry = Arc::new(Mutex::new(HashMap::new()));

    println!("📡 Signaling server running on {}", addr);

    while let Ok((stream, peer_addr)) = listener.accept().await {
        let devices_clone = devices.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_connection(stream, devices_clone).await {
                eprintln!("Connection error from {}: {}", peer_addr, e);
            }
        });
    }

    Ok(())
}

async fn handle_connection(
    stream: tokio::net::TcpStream,
    devices: DeviceRegistry,
) -> Result<(), anyhow::Error> {
    let ws = accept_async(stream).await?;
    let (mut ws_tx, mut ws_rx) = ws.split();
    let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(32);

    let mut device_id = String::new();

    // Spawn sender task
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let _ = ws_tx.send(msg.into()).await;
        }
    });

    // Handle incoming messages
    while let Some(msg) = ws_rx.next().await {
        let msg = msg?;
        if msg.is_text() {
            let signal: SignalMessage = serde_json::from_str(msg.to_text()?)?;

            match signal {
                SignalMessage::Register { device_id: id, device_name } => {
                    device_id = id.clone();
                    devices.lock().await.insert(id.clone(), tx.clone());
                    println!("✅ Registered device: {} ({})", device_name, id);
                }
                SignalMessage::Offer { to, from, sdp } |
                SignalMessage::Answer { to, from, sdp } |
                SignalMessage::IceCandidate { to, from, candidate: sdp } => {
                    // Relay message to target device
                    if let Some(target_tx) = devices.lock().await.get(&to) {
                        let _ = target_tx.send(msg.to_text()?.to_string()).await;
                    }
                }
                _ => {}
            }
        }
    }

    // Cleanup on disconnect
    devices.lock().await.remove(&device_id);
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    let port = 9001;
    run_server(port).await
}