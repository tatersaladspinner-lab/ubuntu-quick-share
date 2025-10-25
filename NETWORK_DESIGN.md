# Network File Transfer Implementation Design

## Executive Summary

This document outlines a complete architecture for live, reliable network file transfers between devices on a local network. The implementation uses TCP for reliable transport, mDNS for device discovery, and TLS for security.

---

## 1. Architecture Overview

### High-Level Flow

```
Sender Side                     Network                    Receiver Side
┌─────────────────┐           ┌────────┐          ┌──────────────────┐
│ User Selects    │──────────→│ TCP/TLS│──────────→│ Receives File    │
│ Files & Device  │  mDNS     │ Port   │          │ Streams to Disk  │
└─────────────────┘ Discovery │ 6789   │          └──────────────────┘
                               └────────┘
```

### Key Components

1. **Service Discovery (mDNS)**
   - Register device on network as "_quickshare._tcp.local"
   - Browse for other devices
   - Real-time device availability updates

2. **Network Protocol Layer**
   - TCP stream for reliable delivery
   - TLS 1.3 for encryption
   - Binary frame format with checksums
   - Connection pooling and reuse

3. **File Transfer Engine**
   - Async streaming with Tokio
   - Progress tracking (upload + download)
   - Chunked transfers for memory efficiency
   - Resume support for interrupted transfers

4. **Error Handling & Retry**
   - Exponential backoff for failed connections
   - Automatic retry with configurable limits
   - Graceful degradation and error reporting

---

## 2. System Architecture

### 2.1 Layers

```
┌────────────────────────────────────────┐
│      GTK UI Layer                      │
│  (Components from src/ui/)             │
└────────────────────────────────────────┘
              ↓
┌────────────────────────────────────────┐
│      Application Layer                 │
│  - Transfer state machine              │
│  - UI event handlers                   │
│  - File selection & preparation        │
└────────────────────────────────────────┘
              ↓
┌────────────────────────────────────────┐
│      Service Layer                     │
│  - Transfer manager                    │
│  - Device discovery                    │
│  - Connection pool                     │
└────────────────────────────────────────┘
              ↓
┌────────────────────────────────────────┐
│      Protocol Layer                    │
│  - Frame encoding/decoding             │
│  - TLS negotiation                     │
│  - Chunked file streaming              │
└────────────────────────────────────────┘
              ↓
┌────────────────────────────────────────┐
│      Transport Layer                   │
│  - TCP/IP sockets                      │
│  - Async I/O with Tokio                │
└────────────────────────────────────────┘
```

### 2.2 Module Structure

```
src/
├── network/
│   ├── mod.rs                 # Network module exports
│   ├── protocol.rs            # Frame format & encoding
│   ├── tcp_server.rs          # Receiver: TCP listener
│   ├── tcp_client.rs          # Sender: TCP connect & transfer
│   ├── discovery.rs           # mDNS service discovery
│   └── error.rs               # Network error types
├── transfer/
│   ├── mod.rs                 # Transfer management
│   ├── manager.rs             # Transfer orchestration
│   ├── progress.rs            # Progress tracking
│   └── checksum.rs            # File integrity verification
├── security/
│   ├── mod.rs
│   ├── tls.rs                 # TLS setup & certificates
│   └── auth.rs                # Device authentication
├── main.rs                    # Entry point (existing)
├── types.rs                   # Types (existing, extended)
└── ui/                        # UI components (existing)
```

---

## 3. Protocol Specification

### 3.1 Frame Format

All communication uses a framed binary protocol:

```
┌─────────┬────────────┬──────────────┬──────────────┐
│ Version │ Frame Type │ Payload Size │   Payload    │
│ (1 byte)│ (1 byte)   │  (4 bytes)   │  (variable)  │
└─────────┴────────────┴──────────────┴──────────────┘
```

### 3.2 Frame Types

```rust
enum FrameType {
    Handshake = 0x01,      // Device info exchange
    FileStart = 0x02,      // Begin file transfer
    FileData = 0x03,       // File chunk data
    FileEnd = 0x04,        // Transfer complete
    Ack = 0x05,            // Acknowledgment
    Error = 0x06,          // Error message
    Ping = 0x07,           // Keep-alive
    Resume = 0x08,         // Resume transfer
}
```

### 3.3 Handshake Sequence

```
SENDER                              RECEIVER
  │                                    │
  ├─────── HANDSHAKE (sender info) ───→│
  │                                    │
  │←──────── ACK (receiver info) ──────┤
  │                                    │
  ├─────── FILE_START (metadata) ────→│
  │                                    │
  │←─────── ACK (ready) ───────────────┤
  │                                    │
  ├─────── FILE_DATA x N ────→ FILE_DATA x N ─→│
  │  (chunks)                  (chunks)        │
  │                                    │
  │←─────── ACK (progress) ────────────┤
  │                                    │
  ├─────── FILE_END (checksum) ──────→│
  │                                    │
  │←──────── ACK (verified) ──────────┤
```

### 3.4 Data Structures

```rust
struct HandshakeFrame {
    device_id: String,      // UUID
    device_name: String,
    version: String,
    capabilities: u32,      // Bit flags
}

struct FileStartFrame {
    file_id: String,        // UUID for this transfer
    file_name: String,
    file_size: u64,
    file_hash: [u8; 32],    // SHA-256
    chunk_size: u32,        // Default 64KB
}

struct FileDataFrame {
    file_id: String,
    chunk_index: u32,
    chunk_size: u32,
    data: Vec<u8>,          // Up to chunk_size
    checksum: u32,          // CRC-32 per chunk
}

struct FileEndFrame {
    file_id: String,
    total_chunks: u32,
    final_hash: [u8; 32],
}
```

---

## 4. Service Discovery (mDNS)

### 4.1 Service Registration

```rust
// Register device on local network
Service {
    name: "My Ubuntu PC",
    service_type: "_quickshare._tcp.local.",
    port: 6789,
    properties: {
        "version" => "1.0",
        "device_id" => "uuid-xxx-yyy",
        "capabilities" => "file-transfer,resume,tls",
    }
}
```

### 4.2 Service Discovery Flow

```
1. Application starts
2. Register this device as mDNS service
3. Browse for other "_quickshare._tcp" services
4. Cache discovered devices
5. Update UI with available devices
6. Handle device appear/disappear events
```

### 4.3 Implementation Details

**Crate:** `mdns-sd`

```rust
pub async fn discover_devices() -> Result<Receiver<DeviceEvent>> {
    // 1. Create service discovery
    let mdns = ServiceDaemon::new()?;
    
    // 2. Register local device
    let responder = mdns.register(
        ServiceInstance {
            name: device_name.clone(),
            kind: ServiceType::new("quickshare", "tcp")?,
            port,
            properties: HashMap::from([
                ("device_id", device_id),
                ("version", "1.0"),
            ]),
            ..Default::default()
        }
    )?;
    
    // 3. Browse for other devices
    let browser = mdns.browse("_quickshare._tcp.local.")?;
    
    // 4. Return event receiver
    Ok(browser)
}
```

---

## 5. File Transfer Protocol

### 5.1 Sender Implementation (TCP Client)

```
PHASE 1: CONNECTION
├─ Resolve device IP from mDNS
├─ Connect to TCP port 6789
└─ Upgrade to TLS connection

PHASE 2: HANDSHAKE
├─ Send HANDSHAKE frame
├─ Receive ACK with receiver info
└─ Verify device capabilities

PHASE 3: TRANSFER
├─ For each file:
│  ├─ Send FILE_START frame (metadata)
│  ├─ Receive ACK
│  ├─ Stream FILE_DATA chunks:
│  │  ├─ Read 64KB from disk
│  │  ├─ Calculate CRC-32 checksum
│  │  ├─ Send FILE_DATA frame
│  │  ├─ Receive ACK
│  │  └─ Update progress bar
│  ├─ Send FILE_END frame
│  └─ Receive final ACK
└─ Close connection

PHASE 4: CLEANUP
├─ Update transfer status
├─ Log completion
└─ Free resources
```

### 5.2 Receiver Implementation (TCP Server)

```
PHASE 1: LISTEN
├─ Bind to TCP port 6789
├─ Enable TLS listener
└─ Wait for connections

PHASE 2: ACCEPT & HANDSHAKE
├─ Accept connection
├─ Perform TLS negotiation
├─ Receive HANDSHAKE frame
└─ Send ACK with receiver info

PHASE 3: RECEIVE FILES
├─ Receive FILE_START frame
├─ Send ACK
├─ Create output file
├─ Receive FILE_DATA chunks:
│  ├─ Verify chunk checksum
│  ├─ Write to disk
│  ├─ Update progress bar
│  └─ Send ACK
├─ Receive FILE_END frame
├─ Verify final hash
└─ Send final ACK

PHASE 4: CLEANUP
├─ Close connection
├─ Close file handles
└─ Free resources
```

### 5.3 Resume Mechanism

For interrupted transfers:

```rust
struct ResumeInfo {
    file_id: String,
    last_complete_chunk: u32,
    expected_hash: [u8; 32],
}

// On connection loss, sender can:
// 1. Detect connection drop
// 2. Reconnect to receiver
// 3. Send RESUME frame with file_id
// 4. Continue from last_complete_chunk + 1
// 5. Receiver validates against expected_hash
```

---

## 6. Error Handling & Retry Strategy

### 6.1 Error Types

```rust
pub enum NetworkError {
    ConnectionRefused,
    ConnectionTimeout,
    ConnectionInterrupted,
    DeviceNotFound,
    TlsNegotiationFailed,
    FrameEncodingError,
    ChecksumMismatch,
    FileNotFound,
    DiskWriteFailed,
    InsufficientDiskSpace,
}
```

### 6.2 Retry Strategy

```
Initial attempt
     ↓
Fails? → Wait 100ms → Retry 1
     ↓
Fails? → Wait 200ms → Retry 2
     ↓
Fails? → Wait 400ms → Retry 3
     ↓
Fails? → Wait 800ms → Retry 4
     ↓
Fails? → Wait 1600ms → Retry 5
     ↓
Max retries (5) exceeded → Abort transfer
```

**Implementation:**

```rust
pub async fn transfer_with_retry<F>(
    max_retries: usize,
    mut f: F,
) -> Result<(), NetworkError>
where
    F: FnMut() -> BoxFuture<'static, Result<(), NetworkError>>,
{
    let mut delay = Duration::from_millis(100);
    
    for attempt in 0..=max_retries {
        match f().await {
            Ok(()) => return Ok(()),
            Err(e) if attempt < max_retries => {
                eprintln!("Attempt {} failed: {:?}, retrying in {:?}",
                    attempt + 1, e, delay);
                sleep(delay).await;
                delay = Duration::from_millis((delay.as_millis() * 2).min(10_000));
            }
            Err(e) => return Err(e),
        }
    }
    
    Ok(())
}
```

---

## 7. Progress Tracking

### 7.1 Multi-Level Progress

```
Transfer Progress
├─ Overall (all files): 45%
│  ├─ File 1: complete ✓
│  ├─ File 2: 75% (downloading)
│  └─ File 3: queued
└─ Current (File 2)
   ├─ Downloaded: 150 MB / 200 MB
   ├─ Speed: 25 MB/s
   └─ ETA: 2s
```

### 7.2 Tracking Implementation

```rust
pub struct TransferProgress {
    pub transfer_id: String,
    pub total_files: usize,
    pub completed_files: usize,
    pub current_file: String,
    pub current_size: u64,
    pub current_progress: u64,
    pub total_size: u64,
    pub speed_mbps: f64,
    pub eta_seconds: u64,
    pub start_time: Instant,
}

impl TransferProgress {
    pub fn update_chunk(&mut self, chunk_size: u64) {
        self.current_progress += chunk_size;
        self.speed_mbps = self.calculate_speed();
        self.eta_seconds = self.calculate_eta();
    }
    
    pub fn percent_complete(&self) -> f32 {
        (self.current_progress as f32 / self.current_size as f32) * 100.0
    }
}
```

### 7.3 UI Integration

```rust
// Send progress updates to GTK UI
pub async fn transfer_file(
    socket: &mut TcpStream,
    file: &MockFile,
    progress_tx: Sender<TransferProgress>,
) -> Result<()> {
    let mut file_handle = File::open(&file.path)?;
    let mut buffer = vec![0u8; 65536]; // 64KB chunks
    
    loop {
        let n = file_handle.read(&mut buffer)?;
        if n == 0 { break; }
        
        // Send chunk
        socket.write_all(&buffer[..n]).await?;
        
        // Update progress
        progress.update_chunk(n as u64);
        progress_tx.send(progress.clone())?;
    }
    
    Ok(())
}
```

---

## 8. Security Implementation

### 8.1 TLS Configuration

```rust
pub fn create_tls_acceptor() -> Result<TlsAcceptor> {
    let pem = std::fs::read("certs/server.pem")?;
    let certs = rustls_pemfile::certs(&mut &pem[..])
        .collect::<Result<Vec<_>, _>>()?;
    
    let key = std::fs::read("certs/key.pem")?;
    let key = rustls_pemfile::pkcs8_private_keys(&mut &key[..])
        .next()
        .ok_or(Error::NoCertKey)??;
    
    let config = rustls::ServerConfig::builder()
        .with_single_cert(certs, key)?
        .with_no_client_auth();
    
    Ok(TlsAcceptor::from(Arc::new(config)))
}

pub fn create_tls_connector() -> Result<TlsConnector> {
    let mut root_store = rustls::RootCertStore::empty();
    root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    
    let config = rustls::ClientConfig::builder()
        .with_root_certificates(root_store)
        .with_no_client_auth();
    
    Ok(TlsConnector::from(Arc::new(config)))
}
```

### 8.2 Device Authentication

```rust
pub struct DeviceAuth {
    pub device_id: String,      // UUID
    pub device_name: String,
    pub public_key: Vec<u8>,    // Ed25519
    pub registered_at: DateTime<Utc>,
}

pub fn verify_device(device: &Device) -> Result<()> {
    // 1. Check device_id matches mDNS
    // 2. Verify certificate matches device
    // 3. Optional: Check device in whitelist
    // 4. Optional: Verify device signature
    Ok(())
}
```

### 8.3 Security Checklist

- ✅ TLS 1.3 encryption for all transfers
- ✅ Device ID verification in handshake
- ✅ Per-chunk checksums (CRC-32)
- ✅ Final file hash verification (SHA-256)
- ✅ No hardcoded credentials
- ✅ Certificate pinning optional
- ✅ Rate limiting per device
- ✅ Connection timeout handling

---

## 9. Bandwidth Management

### 9.1 Rate Limiting

```rust
pub struct BandwidthLimiter {
    max_bytes_per_sec: u64,
    sent_in_window: u64,
    window_start: Instant,
}

impl BandwidthLimiter {
    pub async fn throttle(&mut self, bytes: u64) -> Result<()> {
        let elapsed = self.window_start.elapsed();
        let should_send = (elapsed.as_secs_f64() * self.max_bytes_per_sec as f64) as u64;
        
        if self.sent_in_window >= should_send {
            let delay = Duration::from_secs_f64(
                (self.sent_in_window as f64 - should_send as f64) /
                self.max_bytes_per_sec as f64
            );
            sleep(delay).await;
        }
        
        self.sent_in_window += bytes;
        Ok(())
    }
}
```

### 9.2 Configuration

```rust
pub struct TransferConfig {
    pub chunk_size: usize,              // 64KB
    pub max_concurrent_transfers: usize, // 4
    pub per_device_limit_mbps: f64,     // Unlimited (0.0)
    pub global_limit_mbps: f64,         // Unlimited (0.0)
    pub connection_timeout_secs: u64,   // 120s
    pub read_timeout_secs: u64,         // 60s
    pub retry_max_attempts: usize,      // 5
    pub retry_backoff_ms: u64,          // 100ms initial
}
```

---

## 10. Implementation Roadmap

### Phase 1: Core Networking (2-3 days)
- [ ] TCP server listener
- [ ] TCP client connector
- [ ] Frame encoding/decoding
- [ ] Handshake protocol
- [ ] Basic file transfer (no resume)

### Phase 2: Discovery & UI (1-2 days)
- [ ] mDNS service registration
- [ ] mDNS service browsing
- [ ] Device list updates
- [ ] Connection address resolution

### Phase 3: Security (1-2 days)
- [ ] TLS setup & certificate handling
- [ ] Device authentication
- [ ] Error handling & validation

### Phase 4: Robustness (1-2 days)
- [ ] Resume mechanism
- [ ] Retry logic
- [ ] Chunk validation
- [ ] File integrity verification

### Phase 5: Performance (1 day)
- [ ] Progress tracking
- [ ] Bandwidth limiting
- [ ] Connection pooling
- [ ] Concurrent transfers

### Phase 6: Polish (1 day)
- [ ] Error messages
- [ ] Logging
- [ ] Testing
- [ ] Documentation

---

## 11. Dependencies

```toml
# Cargo.toml additions

[dependencies]
# Existing
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }

# Network
tokio-util = { version = "0.7", features = ["codec"] }
bytes = "1"
rand = "0.8"

# Service Discovery
mdns-sd = "0.7"

# TLS/Security
tokio-rustls = "0.24"
rustls = "0.21"
rustls-pemfile = "1.0"
webpki-roots = "0.25"

# File I/O
tokio-file = "0.1"
sha2 = "0.10"
crc = "3.0"

# Utilities
chrono = "0.4"
uuid = { version = "1", features = ["v4", "serde"] }
tracing = "0.1"
tracing-subscriber = "0.3"

# Progress
indicatif = "0.17"

# Error Handling
anyhow = "1.0"
thiserror = "1.0"
backoff = { version = "0.4", features = ["tokio"] }
```

---

## 12. File Layout (After Implementation)

```
src/
├── main.rs                      (existing, extend)
├── types.rs                     (extend with network types)
├── network/
│   ├── mod.rs                   (module exports)
│   ├── protocol.rs              (frame format)
│   ├── tcp_server.rs            (receiver)
│   ├── tcp_client.rs            (sender)
│   ├── discovery.rs             (mDNS)
│   ├── error.rs                 (error types)
│   └── tls.rs                   (TLS setup)
├── transfer/
│   ├── mod.rs
│   ├── manager.rs               (orchestration)
│   ├── progress.rs              (tracking)
│   └── checksum.rs              (SHA-256, CRC-32)
├── security/
│   ├── mod.rs
│   └── auth.rs                  (device auth)
├── device.rs                    (extend with discovery)
├── transfer.rs                  (keep existing)
└── ui/                          (extend with progress UI)
    └── transfer_view.rs         (enhanced)

resources/
├── certs/
│   ├── server.pem               (TLS certificate)
│   └── key.pem                  (TLS private key)
└── style.css                    (existing)
```

---

## 13. Testing Strategy

### Unit Tests
```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_frame_encoding() { }
    
    #[test]
    fn test_checksum_validation() { }
    
    #[test]
    fn test_resume_info_serialization() { }
}
```

### Integration Tests
```rust
#[tokio::test]
async fn test_file_transfer_small_file() { }

#[tokio::test]
async fn test_file_transfer_large_file() { }

#[tokio::test]
async fn test_transfer_resume() { }

#[tokio::test]
async fn test_concurrent_transfers() { }

#[tokio::test]
async fn test_network_error_recovery() { }
```

### Manual Testing
- File transfers between VMs
- Large file transfers (>1GB)
- Interrupted transfers (kill process)
- Multiple concurrent transfers
- Various network conditions (throttle, latency)

---

## 14. Configuration & Deployment

### Default Configuration

```toml
[network]
listen_port = 6789
chunk_size = 65536
max_concurrent = 4
connection_timeout_secs = 120

[transfer]
retry_max_attempts = 5
retry_backoff_ms = 100
verify_checksums = true

[discovery]
service_name = "Ubuntu Quick Share"
service_type = "_quickshare._tcp.local."

[tls]
enabled = true
require_valid_cert = false
```

### Environment Variables

```bash
QUICKSHARE_PORT=6789
QUICKSHARE_CHUNK_SIZE=65536
QUICKSHARE_MAX_CONCURRENT=4
QUICKSHARE_LIMIT_MBPS=0  # 0 = unlimited
QUICKSHARE_DEVICE_NAME="My Computer"
QUICKSHARE_LOG_LEVEL=info
```

---

## 15. Monitoring & Logging

### Log Levels

```rust
use tracing::{info, debug, warn, error};

// Connection events
info!("Client connected: {}", peer_addr);
info!("Transfer started: {} -> {}", file_name, device_name);
info!("Transfer completed: {} bytes in {}s", size, duration);

// Errors
error!("Connection failed: {}", error);
warn!("Checksum mismatch for chunk {}", chunk_idx);
debug!("Retrying transfer attempt {}/{}", attempt, max_attempts);
```

### Metrics to Track

- Total transfers (sent/received)
- Total bytes transferred
- Average transfer speed
- Failed transfers + reasons
- Connection uptime
- Device availability
- Error frequency

---

## 16. Future Enhancements

1. **Advanced Features**
   - Batch transfer scheduling
   - Transfer history & logs
   - Device blacklist/whitelist
   - Transfer encryption with password
   - Thumbnail previews

2. **Performance**
   - UDP for LAN optimization
   - Multicast for discovery
   - Compression (gzip/brotli)
   - Parallel chunk transfer (pipelining)

3. **Cross-Platform**
   - Windows native support
   - macOS native support
   - Android/iOS mobile apps

4. **Enterprise Features**
   - Server mode (central hub)
   - Access control lists
   - Audit logging
   - Quota management

---

## 17. Summary

This design provides a production-ready architecture for live network file transfers with:

- ✅ Reliable TCP/TLS transport
- ✅ Automatic device discovery via mDNS
- ✅ Progress tracking and monitoring
- ✅ Resume support for interruptions
- ✅ Robust error handling & retry
- ✅ Security through encryption & authentication
- ✅ Bandwidth management
- ✅ Comprehensive logging

The modular architecture allows incremental implementation while maintaining backward compatibility.
