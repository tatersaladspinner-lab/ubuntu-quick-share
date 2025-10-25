# Network Transfer - Quick Reference

## Key Concepts

### 1. Frame Format
```
┌─────┬──────────┬──────────┬─────────┐
│ Ver │ FrameType│ Size (BE)│ Payload │
│ 1B  │   1B     │   4B     │  VAR    │
└─────┴──────────┴──────────┴─────────┘
```

### 2. Transfer Flow
```
SENDER              RECEIVER
   │                   │
   ├──HANDSHAKE───────→│
   │                   │
   │←────ACK───────────┤
   │                   │
   ├──FILE_START──────→│
   │                   │
   │←────ACK───────────┤
   │                   │
   ├─FILE_DATA×N──────→│ (64KB chunks)
   │                   │
   │←──ACK(progress)───┤
   │                   │
   ├──FILE_END────────→│
   │                   │
   │←──ACK(verified)───┤
```

### 3. Frame Types

| Type | ID   | Purpose |
|------|------|---------|
| HANDSHAKE | 0x01 | Exchange device info |
| FILE_START | 0x02 | File metadata |
| FILE_DATA | 0x03 | File chunk (64KB) |
| FILE_END | 0x04 | Transfer complete |
| ACK | 0x05 | Acknowledge receipt |
| ERROR | 0x06 | Error notification |
| PING | 0x07 | Keep-alive |
| RESUME | 0x08 | Resume interrupted |

### 4. Discovery Flow
```
1. App starts
   ↓
2. Register service with mDNS
   ├─ Name: "My Device"
   ├─ Type: "_quickshare._tcp.local"
   ├─ Port: 6789
   └─ Properties: device_id, version
   ↓
3. Browse for other devices
   ↓
4. Update device list UI
   ↓
5. Listen for changes
   ├─ Device added
   ├─ Device updated
   └─ Device removed
```

### 5. Error Handling

**Retry Policy:**
```
Attempt 1: Wait 100ms
    ↓ (fail)
Attempt 2: Wait 200ms
    ↓ (fail)
Attempt 3: Wait 400ms
    ↓ (fail)
Attempt 4: Wait 800ms
    ↓ (fail)
Attempt 5: Wait 1600ms
    ↓ (fail)
ABORT - Max retries exceeded
```

**Common Errors:**
```
ConnectionRefused      → Device unreachable
ConnectionTimeout      → Network latency
ChecksumMismatch       → Corruption detected
InsufficientDiskSpace  → Out of storage
TlsError               → Security issue
```

### 6. Progress Tracking

```
Transfer Progress {
    file_name: "video.mp4",
    total_size: 1000 MB,
    transferred: 750 MB,
    percent: 75%,
    speed: 25 MB/s,
    eta: 10s,
}
```

### 7. Checksums

**Per-Chunk:** CRC-32
```
chunk_data = [bytes...]
checksum = crc32(chunk_data)
// Verify on receive
if crc32(received_data) != checksum {
    request_retry()
}
```

**Final File:** SHA-256
```
file_hash = sha256(entire_file)
// Exchange in FILE_END frame
if sha256(received_file) != expected_hash {
    transfer_failed()
}
```

### 8. TLS Setup

**Server (Receiver):**
```rust
let acceptor = create_tls_acceptor()?;
let tls_stream = acceptor.accept(tcp_stream)?;
```

**Client (Sender):**
```rust
let connector = create_tls_connector()?;
let tls_stream = connector.connect("host.local", tcp_stream)?;
```

### 9. Key Data Structures

```rust
struct TransferProgress {
    transfer_id: UUID,
    file_name: String,
    total_size: u64,
    transferred: u64,
    speed_mbps: f64,
    eta_seconds: u64,
}

struct Device {
    id: UUID,
    name: String,
    host: String,
    port: u16,
    on_same_network: bool,
}

struct TransferConfig {
    chunk_size: 65536,      // 64KB
    max_concurrent: 4,
    timeout_secs: 120,
    retry_max: 5,
}
```

## Implementation Timeline

```
Week 1: Foundation
├─ TCP server/client (1 day)
├─ Frame encoding/decoding (1 day)
├─ Handshake protocol (1 day)
└─ Basic file transfer (1 day)

Week 2: Features
├─ mDNS discovery (1 day)
├─ Error handling & retry (1 day)
├─ Progress tracking (1 day)
└─ Resume support (1 day)

Week 3: Quality
├─ TLS/Security (1 day)
├─ Bandwidth limiting (0.5 day)
├─ Logging & monitoring (0.5 day)
└─ Testing & fixes (1 day)
```

## Critical Code Snippets

### Connect to Device
```rust
let addr = format!("{}:{}", device.host, port);
let mut socket = TcpStream::connect(&addr).await?;
let tls_stream = connector.connect(&device.host, socket)?;
```

### Send Handshake
```rust
let handshake = HandshakeFrame { device_id, device_name, version };
let payload = serde_json::to_vec(&handshake)?;
let frame = Frame { frame_type: FrameType::Handshake, payload };
socket.write_all(&frame.encode()).await?;
```

### Stream File
```rust
let mut file = File::open(&path).await?;
let mut buffer = vec![0u8; 65536];

loop {
    let n = file.read(&mut buffer).await?;
    if n == 0 { break; }
    
    let checksum = calculate_checksum(&buffer[..n]);
    send_frame(FrameType::FileData, &buffer[..n]).await?;
}
```

### Update Progress
```rust
progress.transferred += chunk_size;
let percent = (progress.transferred as f32 / progress.total_size as f32) * 100.0;
let speed = progress.speed_mbps();
let eta = progress.eta_seconds();

// Send to UI
ui_sender.send(ProgressUpdate { percent, speed, eta })?;
```

## Testing Scenarios

| Scenario | How to Test |
|----------|-------------|
| Basic transfer | Send small file (1MB) |
| Large file | Send >500MB file |
| Multiple files | Queue 3-5 files |
| Interrupted | Kill sender mid-transfer |
| Resume | Restart after interrupt |
| Slow network | Use `tc qdisc` to throttle |
| No network | Unplug cable |
| Wrong device | Try invalid IP |

## Configuration

**Environment Variables:**
```bash
QUICKSHARE_PORT=6789
QUICKSHARE_CHUNK_SIZE=65536
QUICKSHARE_TIMEOUT_SECS=120
QUICKSHARE_RETRY_MAX=5
QUICKSHARE_LIMIT_MBPS=0
```

**Config File (optional future):**
```toml
[network]
port = 6789
chunk_size = 65536
max_concurrent = 4

[transfer]
timeout_secs = 120
retry_max_attempts = 5
retry_backoff_ms = 100

[discovery]
service_type = "_quickshare._tcp.local."

[tls]
enabled = true
require_valid_cert = false
```

## Performance Targets

| Metric | Target |
|--------|--------|
| File discovery | <5s (mDNS) |
| Connection setup | <2s (TCP + TLS) |
| Transfer speed | >50 MB/s (LAN) |
| Memory per transfer | <100 MB |
| CPU usage | <20% idle |
| Startup time | <1s |

## Dependency Versions

```toml
tokio = "1.35+"
serde_json = "1.0+"
mdns-sd = "0.7+"
tokio-rustls = "0.24+"
sha2 = "0.10+"
crc = "3.0+"
thiserror = "1.0+"
indicatif = "0.17+"
```

## Troubleshooting

**Service not discoverable:**
- Check mDNS daemon running (Avahi on Linux)
- Verify firewall allows mDNS (port 5353 UDP)
- Check device name is ASCII

**Transfer fails at start:**
- Verify TCP port 6789 is open
- Check device IP is reachable
- Ensure TLS certificates valid

**Slow transfers:**
- Check network bandwidth
- Adjust chunk size (try 131072 bytes)
- Check disk write speed

**Frequent disconnects:**
- Increase TCP timeout
- Check network stability
- Enable retry with exponential backoff

## Next Steps

1. Create module structure
2. Implement TCP client/server
3. Add frame protocol
4. Test with small files
5. Integrate mDNS
6. Add error handling
7. Implement progress UI
8. Add TLS security
9. Stress test
10. Deploy

---

**Remember:** This is a live network system - test thoroughly before production use. Prioritize reliability over speed.
