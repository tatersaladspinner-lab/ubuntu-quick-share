# Network Transfer Implementation Guide

This guide provides step-by-step instructions and code examples for implementing the network file transfer system.

---

## Part 1: TCP Networking Foundation

### 1.1 Server (Receiver)

**File: `src/network/tcp_server.rs`**

```rust
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::sync::Arc;
use anyhow::Result;

pub struct TransferServer {
    listener: TcpListener,
    config: Arc<ServerConfig>,
}

pub struct ServerConfig {
    pub port: u16,
    pub chunk_size: usize,
    pub max_connections: usize,
}

impl TransferServer {
    pub async fn new(config: Arc<ServerConfig>) -> Result<Self> {
        let addr = format!("0.0.0.0:{}", config.port);
        let listener = TcpListener::bind(&addr).await?;
        
        println!("Transfer server listening on: {}", addr);
        
        Ok(Self { listener, config })
    }
    
    pub async fn run(&self) -> Result<()> {
        loop {
            let (socket, peer_addr) = self.listener.accept().await?;
            println!("Client connected: {}", peer_addr);
            
            let config = self.config.clone();
            tokio::spawn(async move {
                if let Err(e) = handle_client(socket, config).await {
                    eprintln!("Client error: {}", e);
                }
            });
        }
    }
}

async fn handle_client(
    mut socket: TcpStream,
    config: Arc<ServerConfig>,
) -> Result<()> {
    // Read initial frame
    let mut buffer = vec![0u8; 1024];
    let n = socket.read(&mut buffer).await?;
    
    if n == 0 {
        return Ok(());
    }
    
    // Parse frame (simplified)
    let frame_type = buffer[0];
    let payload_size = u32::from_be_bytes([buffer[1], buffer[2], buffer[3], buffer[4]]) as usize;
    let payload = &buffer[5..5 + payload_size];
    
    match frame_type {
        0x01 => handle_handshake(&mut socket, payload).await?,
        0x02 => handle_file_start(&mut socket, payload, config).await?,
        _ => eprintln!("Unknown frame type: {}", frame_type),
    }
    
    Ok(())
}

async fn handle_handshake(socket: &mut TcpStream, payload: &[u8]) -> Result<()> {
    let handshake_data = String::from_utf8(payload.to_vec())?;
    println!("Received handshake: {}", handshake_data);
    
    // Send ACK
    socket.write_all(b"\x05\x00\x00\x00\x00").await?;
    
    Ok(())
}

async fn handle_file_start(
    socket: &mut TcpStream,
    payload: &[u8],
    config: Arc<ServerConfig>,
) -> Result<()> {
    // Parse file metadata
    // Create output file
    // Send ACK to start receiving chunks
    
    Ok(())
}
```

### 1.2 Client (Sender)

**File: `src/network/tcp_client.rs`**

```rust
use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::path::Path;
use anyhow::Result;

pub struct TransferClient {
    host: String,
    port: u16,
}

impl TransferClient {
    pub fn new(host: String, port: u16) -> Self {
        Self { host, port }
    }
    
    pub async fn transfer_file(
        &self,
        file_path: &Path,
        on_progress: impl Fn(u64) + Send,
    ) -> Result<()> {
        // Connect to receiver
        let mut socket = TcpStream::connect(format!("{}:{}", self.host, self.port))
            .await?;
        
        println!("Connected to {}:{}", self.host, self.port);
        
        // Send handshake
        self.send_handshake(&mut socket).await?;
        
        // Wait for ACK
        let mut buffer = [0u8; 5];
        socket.read_exact(&mut buffer).await?;
        
        if buffer[0] != 0x05 {
            anyhow::bail!("Expected ACK, got: {}", buffer[0]);
        }
        
        // Send file
        self.send_file(&mut socket, file_path, on_progress).await?;
        
        Ok(())
    }
    
    async fn send_handshake(&self, socket: &mut TcpStream) -> Result<()> {
        let device_id = uuid::Uuid::new_v4().to_string();
        let handshake = format!(
            r#"{{"device_id":"{}","device_name":"My Device","version":"1.0"}}"#,
            device_id
        );
        
        // Frame: [version, type, size_be32, payload]
        let frame = [
            vec![0x01],                          // Frame type: HANDSHAKE
            (handshake.len() as u32).to_be_bytes().to_vec(),
            handshake.into_bytes(),
        ].concat();
        
        socket.write_all(&frame).await?;
        Ok(())
    }
    
    async fn send_file(
        &self,
        socket: &mut TcpStream,
        file_path: &Path,
        on_progress: impl Fn(u64),
    ) -> Result<()> {
        let mut file = tokio::fs::File::open(file_path).await?;
        let metadata = tokio::fs::metadata(file_path).await?;
        let file_size = metadata.len();
        
        println!("Sending file: {:?} ({} bytes)", file_path, file_size);
        
        let chunk_size = 65536; // 64KB
        let mut buffer = vec![0u8; chunk_size];
        let mut sent = 0u64;
        
        loop {
            let n = file.read(&mut buffer).await?;
            if n == 0 { break; }
            
            // Send FILE_DATA frame
            let frame = [
                vec![0x03],                        // Frame type: FILE_DATA
                (n as u32).to_be_bytes().to_vec(),
                buffer[..n].to_vec(),
            ].concat();
            
            socket.write_all(&frame).await?;
            
            sent += n as u64;
            on_progress(sent);
            println!("Sent: {}/{} bytes", sent, file_size);
        }
        
        // Send FILE_END frame
        socket.write_all(b"\x04\x00\x00\x00\x00").await?;
        
        Ok(())
    }
}
```

---

## Part 2: Service Discovery (mDNS)

**File: `src/network/discovery.rs`**

```rust
use mdns_sd::{ServiceDaemon, ServiceInstance, ServiceType};
use std::net::{IpAddr, Ipv4Addr};
use std::collections::HashMap;
use anyhow::Result;

pub struct ServiceDiscovery {
    daemon: ServiceDaemon,
    service_type: ServiceType,
}

impl ServiceDiscovery {
    pub fn new(port: u16) -> Result<Self> {
        let daemon = ServiceDaemon::new()?;
        let service_type = ServiceType::new("quickshare", "tcp")?;
        
        Ok(Self { daemon, service_type })
    }
    
    pub fn register_service(
        &self,
        device_id: &str,
        device_name: &str,
        port: u16,
    ) -> Result<()> {
        let instance = ServiceInstance {
            name: device_name.to_string(),
            kind: self.service_type.clone(),
            port,
            addresses: vec![IpAddr::V4(Ipv4Addr::LOCALHOST)],
            properties: HashMap::from([
                ("device_id".to_string(), device_id.to_string()),
                ("version".to_string(), "1.0".to_string()),
                ("capabilities".to_string(), "file-transfer,resume,tls".to_string()),
            ]),
            ..Default::default()
        };
        
        self.daemon.register(instance)?;
        println!("Registered service: {}", device_name);
        
        Ok(())
    }
    
    pub fn browse_services(&self) -> Result<Vec<ServiceInfo>> {
        // This would spawn a listener thread and return discovered services
        // Implementation depends on mdns-sd API
        
        Ok(vec![])
    }
}

pub struct ServiceInfo {
    pub name: String,
    pub device_id: String,
    pub host: String,
    pub port: u16,
}
```

---

## Part 3: Protocol Implementation

**File: `src/network/protocol.rs`**

```rust
use serde::{Deserialize, Serialize};
use bytes::{BytesMut, BufMut};
use anyhow::Result;

#[derive(Debug, Clone, Copy)]
pub enum FrameType {
    Handshake = 0x01,
    FileStart = 0x02,
    FileData = 0x03,
    FileEnd = 0x04,
    Ack = 0x05,
    Error = 0x06,
}

impl From<u8> for FrameType {
    fn from(v: u8) -> Self {
        match v {
            0x01 => FrameType::Handshake,
            0x02 => FrameType::FileStart,
            0x03 => FrameType::FileData,
            0x04 => FrameType::FileEnd,
            0x05 => FrameType::Ack,
            0x06 => FrameType::Error,
            _ => panic!("Unknown frame type: {}", v),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HandshakeFrame {
    pub device_id: String,
    pub device_name: String,
    pub version: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileStartFrame {
    pub file_id: String,
    pub file_name: String,
    pub file_size: u64,
    pub chunk_size: u32,
}

pub struct Frame {
    pub frame_type: FrameType,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn encode(&self) -> Vec<u8> {
        let mut buf = BytesMut::new();
        buf.put_u8(self.frame_type as u8);
        buf.put_u32(self.payload.len() as u32);
        buf.extend_from_slice(&self.payload);
        buf.to_vec()
    }
    
    pub fn decode(data: &[u8]) -> Result<Self> {
        if data.len() < 5 {
            anyhow::bail!("Frame too short");
        }
        
        let frame_type = FrameType::from(data[0]);
        let payload_size = u32::from_be_bytes([data[1], data[2], data[3], data[4]]) as usize;
        
        if data.len() < 5 + payload_size {
            anyhow::bail!("Incomplete frame");
        }
        
        let payload = data[5..5 + payload_size].to_vec();
        
        Ok(Self { frame_type, payload })
    }
}

pub fn calculate_checksum(data: &[u8]) -> u32 {
    let mut crc = crc::crc32::Digest::new(crc::crc32::IEEE);
    crc.write(data);
    crc.sum32()
}

pub fn calculate_file_hash(data: &[u8]) -> [u8; 32] {
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(data);
    let result = hasher.finalize();
    let mut array = [0u8; 32];
    array.copy_from_slice(&result[..]);
    array
}
```

---

## Part 4: Progress Tracking

**File: `src/transfer/progress.rs`**

```rust
use std::time::Instant;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone, Debug)]
pub struct TransferProgress {
    pub transfer_id: String,
    pub file_name: String,
    pub total_size: u64,
    pub transferred: u64,
    pub start_time: Instant,
    pub status: TransferStatus,
}

#[derive(Clone, Debug, Copy)]
pub enum TransferStatus {
    Pending,
    Connecting,
    InProgress,
    Paused,
    Completed,
    Failed,
}

impl TransferProgress {
    pub fn new(transfer_id: String, file_name: String, total_size: u64) -> Self {
        Self {
            transfer_id,
            file_name,
            total_size,
            transferred: 0,
            start_time: Instant::now(),
            status: TransferStatus::Pending,
        }
    }
    
    pub fn update(&mut self, bytes: u64) {
        self.transferred += bytes;
    }
    
    pub fn percent_complete(&self) -> f32 {
        if self.total_size == 0 {
            0.0
        } else {
            (self.transferred as f32 / self.total_size as f32) * 100.0
        }
    }
    
    pub fn speed_mbps(&self) -> f64 {
        let elapsed_secs = self.start_time.elapsed().as_secs_f64();
        if elapsed_secs > 0.0 {
            (self.transferred as f64 / (1024.0 * 1024.0)) / elapsed_secs
        } else {
            0.0
        }
    }
    
    pub fn eta_seconds(&self) -> u64 {
        let speed = self.speed_mbps();
        if speed > 0.0 {
            let remaining_mb = (self.total_size - self.transferred) as f64 / (1024.0 * 1024.0);
            (remaining_mb / speed).ceil() as u64
        } else {
            0
        }
    }
}

pub struct ProgressTracker {
    transfers: Arc<RwLock<std::collections::HashMap<String, TransferProgress>>>,
}

impl ProgressTracker {
    pub fn new() -> Self {
        Self {
            transfers: Arc::new(RwLock::new(std::collections::HashMap::new())),
        }
    }
    
    pub async fn start_transfer(&self, progress: TransferProgress) {
        let mut transfers = self.transfers.write().await;
        transfers.insert(progress.transfer_id.clone(), progress);
    }
    
    pub async fn update_transfer(&self, transfer_id: &str, bytes: u64) {
        let mut transfers = self.transfers.write().await;
        if let Some(progress) = transfers.get_mut(transfer_id) {
            progress.update(bytes);
        }
    }
    
    pub async fn get_progress(&self, transfer_id: &str) -> Option<TransferProgress> {
        let transfers = self.transfers.read().await;
        transfers.get(transfer_id).cloned()
    }
}
```

---

## Part 5: Error Handling & Retry

**File: `src/network/error.rs`**

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TransferError {
    #[error("Connection refused")]
    ConnectionRefused,
    
    #[error("Connection timeout")]
    ConnectionTimeout,
    
    #[error("Device not found")]
    DeviceNotFound,
    
    #[error("TLS negotiation failed: {0}")]
    TlsError(String),
    
    #[error("Checksum mismatch")]
    ChecksumMismatch,
    
    #[error("File not found: {0}")]
    FileNotFound(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    
    #[error("Network error: {0}")]
    NetworkError(String),
}

pub type TransferResult<T> = Result<T, TransferError>;

pub struct RetryPolicy {
    pub max_attempts: usize,
    pub initial_delay_ms: u64,
    pub max_delay_ms: u64,
    pub backoff_multiplier: f64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 5,
            initial_delay_ms: 100,
            max_delay_ms: 10000,
            backoff_multiplier: 2.0,
        }
    }
}

impl RetryPolicy {
    pub async fn execute<F, T, Fut>(&self, mut f: F) -> TransferResult<T>
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = TransferResult<T>>,
    {
        let mut delay_ms = self.initial_delay_ms;
        
        for attempt in 1..=self.max_attempts {
            match f().await {
                Ok(result) => return Ok(result),
                Err(e) if attempt < self.max_attempts => {
                    eprintln!("Attempt {} failed: {}. Retrying in {}ms...",
                        attempt, e, delay_ms);
                    
                    tokio::time::sleep(
                        tokio::time::Duration::from_millis(delay_ms)
                    ).await;
                    
                    delay_ms = ((delay_ms as f64 * self.backoff_multiplier)
                        .min(self.max_delay_ms as f64)) as u64;
                }
                Err(e) => return Err(e),
            }
        }
        
        Err(TransferError::NetworkError("Max retries exceeded".to_string()))
    }
}
```

---

## Part 6: Integration with UI

**File: `src/ui/transfer_view.rs` (Enhanced)**

```rust
use crate::types::{Device, MockFile, TransferStatus};
use crate::transfer::progress::TransferProgress;
use gtk4::prelude::*;
use gtk4::{Box, Label, ProgressBar, Orientation, Button};
use std::sync::Arc;
use tokio::sync::RwLock;

pub fn show_transfer_view_enhanced(
    content_box: &Box,
    device: &Device,
    files: &[MockFile],
    status: TransferStatus,
    progress: Option<Arc<RwLock<TransferProgress>>>,
) {
    content_box.set_property("margin-top", 32);
    content_box.set_property("margin-bottom", 32);
    content_box.set_property("margin-start", 32);
    content_box.set_property("margin-end", 32);
    
    let title = Label::builder()
        .label(&format!("Transferring to {}", device.name))
        .css_classes(vec!["title-2"])
        .build();
    
    content_box.append(&title);
    
    let status_label = Label::builder()
        .label(status.as_str())
        .css_classes(vec!["heading"])
        .build();
    
    content_box.append(&status_label);
    
    // Main progress bar
    let progress_bar = ProgressBar::new();
    content_box.append(&progress_bar);
    
    // Speed label
    let speed_label = Label::builder()
        .label("0 MB/s")
        .build();
    content_box.append(&speed_label);
    
    // ETA label
    let eta_label = Label::builder()
        .label("Calculating...")
        .build();
    content_box.append(&eta_label);
    
    // File list
    let file_list = Label::builder()
        .label(&format!("Sending {} file(s)", files.len()))
        .build();
    content_box.append(&file_list);
    
    // If progress tracking available, spawn update task
    if let Some(progress) = progress {
        let progress_bar = progress_bar.clone();
        let speed_label = speed_label.clone();
        let eta_label = eta_label.clone();
        
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
                
                let prog = progress.read().await;
                let percent = prog.percent_complete() as f64 / 100.0;
                let speed = prog.speed_mbps();
                let eta = prog.eta_seconds();
                
                // Update UI (send to main thread)
                glib::idle_add_local(move || {
                    progress_bar.set_fraction(percent);
                    speed_label.set_text(&format!("{:.1} MB/s", speed));
                    eta_label.set_text(&format!("ETA: {}s", eta));
                    
                    glib::ControlFlow::Continue
                });
            }
        });
    }
    
    // Cancel button
    let cancel_button = Button::builder()
        .label("Cancel")
        .css_classes(vec!["destructive-action"])
        .build();
    
    content_box.append(&cancel_button);
}
```

---

## Part 7: Module Exports

**File: `src/network/mod.rs`**

```rust
pub mod protocol;
pub mod tcp_server;
pub mod tcp_client;
pub mod discovery;
pub mod error;
pub mod tls;

pub use protocol::{Frame, FrameType, calculate_checksum, calculate_file_hash};
pub use tcp_server::TransferServer;
pub use tcp_client::TransferClient;
pub use discovery::ServiceDiscovery;
pub use error::{TransferError, TransferResult, RetryPolicy};
```

**File: `src/transfer/mod.rs`**

```rust
pub mod progress;
pub mod manager;
pub mod checksum;

pub use progress::{TransferProgress, TransferStatus, ProgressTracker};
```

---

## Part 8: Updated Cargo.toml

```toml
[package]
name = "ubuntu-quick-share"
version = "0.2.0"
edition = "2021"

[dependencies]
# Existing
gtk4 = "0.8"
glib = "0.18"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
uuid = { version = "1", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
rand = "0.8"

# New - Networking
tokio-util = { version = "0.7", features = ["codec"] }
bytes = "1"

# New - Service Discovery
mdns-sd = "0.7"

# New - TLS/Security
tokio-rustls = "0.24"
rustls = "0.21"
rustls-pemfile = "1.0"

# New - File I/O & Hashing
sha2 = "0.10"
crc = "3.0"

# New - Error Handling
anyhow = "1.0"
thiserror = "1.0"
backoff = { version = "0.4", features = ["tokio"] }

# New - Logging
tracing = "0.1"
tracing-subscriber = "0.3"

# New - Progress
indicatif = "0.17"
```

---

## Implementation Checklist

### Phase 1: Foundation
- [ ] Set up module structure
- [ ] Create `protocol.rs` with Frame encoding/decoding
- [ ] Implement `tcp_server.rs` basic listener
- [ ] Implement `tcp_client.rs` basic connector
- [ ] Create error types

### Phase 2: Core Transfer
- [ ] Handshake protocol
- [ ] File data streaming (chunks)
- [ ] Acknowledgment handling
- [ ] Basic file integrity checks (CRC-32)

### Phase 3: Discovery
- [ ] Implement mDNS service registration
- [ ] Implement mDNS service browsing
- [ ] Update device list UI
- [ ] Add address resolution

### Phase 4: Robustness
- [ ] Implement retry logic
- [ ] Add resume mechanism
- [ ] Improve error messages
- [ ] Add logging

### Phase 5: Performance
- [ ] Implement progress tracking
- [ ] Add bandwidth limiting
- [ ] Optimize chunk size
- [ ] Support concurrent transfers

### Phase 6: Polish
- [ ] TLS integration
- [ ] Device authentication
- [ ] Comprehensive testing
- [ ] Documentation

---

## Testing the Implementation

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_frame_encoding() {
        let frame = Frame {
            frame_type: FrameType::Handshake,
            payload: b"test".to_vec(),
        };
        
        let encoded = frame.encode();
        let decoded = Frame::decode(&encoded).unwrap();
        
        assert_eq!(frame.payload, decoded.payload);
    }
    
    #[tokio::test]
    async fn test_transfer_small_file() {
        // Create test file
        // Start server
        // Connect client
        // Transfer file
        // Verify
    }
}
```

---

## Running the Code

1. **Add dependencies to Cargo.toml** - See Part 8
2. **Create module files** - See Parts 1-7
3. **Build and test**:
   ```bash
   cargo build
   cargo test
   ```

4. **Run server on one device**:
   ```bash
   cargo run -- --server
   ```

5. **Run client on another device**:
   ```bash
   cargo run -- --client --host 192.168.1.100
   ```

This implementation provides a solid foundation for live network file transfers that can be incrementally enhanced with features like resume support, concurrent transfers, and advanced security.
