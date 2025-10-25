// Simple WebSocket client for testing signaling server
use tokio_tungstenite::{connect_async, tungstenite::Message};
use futures_util::{StreamExt, SinkExt};
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = "ws://localhost:9001";
    let (ws_stream, _) = connect_async(url).await?;
    let (mut write, mut read) = ws_stream.split();

    // Register device
    let register_msg = json!({
        "type": "Register",
        "device_id": "test-device-1",
        "device_name": "Test Device 1"
    });

    write.send(Message::Text(register_msg.to_string())).await?;

    // Listen for messages
    while let Some(msg) = read.next().await {
        let msg = msg?;
        if msg.is_text() {
            println!("Received: {}", msg.to_text()?);
        }
    }

    Ok(())
}