// test_webrtc_poc.rs - Standalone test file
use webrtc::api::APIBuilder;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::ice_transport::ice_server::RTCIceServer;
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Step 1: Configure STUN servers
    let config = RTCConfiguration {
        ice_servers: vec![RTCIceServer {
            urls: vec!["stun:stun.l.google.com:19302".to_string()],
            ..Default::default()
        }],
        ..Default::default()
    };

    // Step 2: Create peer connection
    let api = APIBuilder::new().build();
    let pc = api.new_peer_connection(config).await?;

    // Step 3: Create data channel
    let dc = pc.create_data_channel("file-transfer", None).await?;

    // Step 4: Set up event handlers
    dc.on_open(Box::new(|| {
        println!("Data channel opened!");
        Box::pin(async move {})
    }));

    dc.on_message(Box::new(|msg| {
        println!("Received: {:?}", msg.data);
        Box::pin(async move {})
    }));

    // Keep alive
    tokio::signal::ctrl_c().await?;
    Ok(())
}