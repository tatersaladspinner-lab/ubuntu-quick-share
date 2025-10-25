// src/network/webrtc_client.rs
use webrtc::api::APIBuilder;
use webrtc::peer_connection::RTCPeerConnection;
use webrtc::data_channel::RTCDataChannel;
use webrtc::ice_transport::ice_server::RTCIceServer;
use std::sync::Arc;
use tokio::sync::mpsc;
use std::path::Path;
use anyhow::Result;
use crate::config::AppConfig;
use crate::error::TransferError;
use tokio::io::AsyncReadExt;
use bytes::Bytes;

pub struct WebRTCTransfer {
    peer_connection: Arc<RTCPeerConnection>,
    data_channel: Option<Arc<RTCDataChannel>>,
    signaling_url: String,
}

impl WebRTCTransfer {
    pub async fn new(app_config: &AppConfig) -> Result<Self> {
        let ice_servers = app_config.stun_servers
            .iter()
            .map(|url| RTCIceServer {
                urls: vec![url.clone()],
                ..Default::default()
            })
            .chain(
                app_config.turn_servers.iter().map(|turn| RTCIceServer {
                    urls: vec![turn.url.clone()],
                    username: turn.username.clone().unwrap_or_default(),
                    credential: turn.credential.clone().unwrap_or_default(),
                    ..Default::default()
                })
            )
            .collect();

        let config = webrtc::peer_connection::configuration::RTCConfiguration {
            ice_servers,
            ..Default::default()
        };

        let api = APIBuilder::new().build();
        let pc = Arc::new(api.new_peer_connection(config).await?);

        Ok(Self {
            peer_connection: pc,
            data_channel: None,
            signaling_url: app_config.signaling.server_url.clone(),
        })
    }

    pub async fn send_file(&mut self, path: &Path) -> Result<(), TransferError> {
        // Create data channel
        let dc = self.peer_connection
            .create_data_channel("file-transfer", None)
            .await?;

        let dc_clone = Arc::clone(&dc);

        // Wait for channel to open
        let (open_tx, mut open_rx) = mpsc::channel(1);
        dc.on_open(Box::new(move || {
            let tx = open_tx.clone();
            Box::pin(async move {
                let _ = tx.send(()).await;
            })
        }));

        // Create offer and exchange via signaling
        let offer = self.peer_connection.create_offer(None).await
            .map_err(|e| TransferError::WebRTC(e.to_string()))?;
        self.peer_connection.set_local_description(offer).await
            .map_err(|e| TransferError::WebRTC(e.to_string()))?;

        // Send offer via signaling server (implement signaling client)
        // ...

        // Wait for channel to open
        open_rx.recv().await;

        // Read and send file in chunks
        let mut file = tokio::fs::File::open(path).await
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    TransferError::FileNotFound(path.display().to_string())
                } else {
                    TransferError::Io(e)
                }
            })?;

        let mut buffer = vec![0u8; 16_000]; // 16KB chunks (WebRTC limit)

        loop {
            let n = file.read(&mut buffer).await
                .map_err(TransferError::Io)?;
            if n == 0 { break; }

            // Check buffered amount to avoid memory overflow
            while dc_clone.buffered_amount().await > 1_000_000 {
                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
            }

            dc_clone.send(&Bytes::copy_from_slice(&buffer[..n])).await
                .map_err(|e| TransferError::WebRTC(e.to_string()))?;
        }

        Ok(())
    }
}