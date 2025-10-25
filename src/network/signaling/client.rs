// src/network/signaling/client.rs
use tokio_tungstenite::{connect_async, tungstenite::Message};
use futures_util::{StreamExt, SinkExt};
use crate::network::signaling::messages::SignalMessage;
use anyhow::Result;

pub struct SignalingClient {
    url: String,
}

impl SignalingClient {
    pub fn new(url: String) -> Self {
        Self { url }
    }

    pub async fn register(&self, device_id: &str, device_name: &str) -> Result<()> {
        let (ws_stream, _) = connect_async(&self.url).await?;
        let (mut write, mut read) = ws_stream.split();

        let register_msg = SignalMessage::Register {
            device_id: device_id.to_string(),
            device_name: device_name.to_string(),
        };

        let msg_str = serde_json::to_string(&register_msg)?;
        write.send(Message::Text(msg_str)).await?;

        // Handle responses
        while let Some(msg) = read.next().await {
            let msg = msg?;
            if msg.is_text() {
                let signal: SignalMessage = serde_json::from_str(msg.to_text()?)?;
                // Process incoming signals
            }
        }

        Ok(())
    }
}