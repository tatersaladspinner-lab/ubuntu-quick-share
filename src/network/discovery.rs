// src/network/discovery.rs
use mdns_sd::{ServiceDaemon, ServiceEvent};
use crate::types::Device;
use crate::messages::{AppMessage, MessageSender};
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::collections::HashMap;

pub struct DeviceDiscovery {
    daemon: Arc<Mutex<ServiceDaemon>>,
    service_type: String,
    message_tx: MessageSender,
}

impl DeviceDiscovery {
    pub fn new(message_tx: MessageSender) -> Result<Self> {
        let daemon = ServiceDaemon::new()?;
        Ok(Self {
            daemon: Arc::new(Mutex::new(daemon)),
            service_type: "_quickshare._tcp.local.".to_string(),
            message_tx,
        })
    }

    // Run discovery in a dedicated Tokio runtime (separate from GTK)
    pub fn start(&self) -> Result<()> {
        let daemon = Arc::clone(&self.daemon);
        let service_type = self.service_type.clone();
        let message_tx = self.message_tx.clone();

        // Spawn in a separate thread with its own Tokio runtime
        std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async move {
                let daemon_lock = daemon.lock().await;
                let receiver = daemon_lock.browse(&service_type)
                    .expect("Failed to start mDNS browse");
                drop(daemon_lock); // Release lock

                let mut devices = Vec::new();

                loop {
                    match receiver.recv_async().await {
                        Ok(ServiceEvent::ServiceResolved(info)) => {
                            let props = info.get_properties();
                            let device = Device {
                                id: info.get_fullname().to_string(),
                                name: props.get("name")
                                    .unwrap_or(&"Unknown Device".to_string())
                                    .clone(),
                                device_type: crate::types::DeviceType::Desktop,  // Placeholder
                                on_same_network: true,  // Assuming mDNS means same network
                            };

                            devices.push(device);
                            let _ = message_tx.send(AppMessage::DeviceListUpdated(devices.clone()));
                        }
                        Ok(ServiceEvent::ServiceRemoved(_, fullname)) => {
                            devices.retain(|d| d.id != fullname);
                            let _ = message_tx.send(AppMessage::DeviceListUpdated(devices.clone()));
                        }
                        Err(e) => {
                            eprintln!("mDNS error: {}", e);
                            break;
                        }
                        _ => {}
                    }
                }
            });
        });

        Ok(())
    }

    pub fn register_self(&self, device_name: &str) -> Result<()> {
        let daemon = Arc::clone(&self.daemon);
        let device_name = device_name.to_string();
        let service_type = self.service_type.clone();

        // Registration also needs separate thread
        std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async move {
                let daemon_lock = daemon.lock().await;

                let mut props = HashMap::new();
                props.insert("type".to_string(), "Computer".to_string());
                props.insert("version".to_string(), "1.0".to_string());

                let my_service = mdns_sd::ServiceInfo::new(
                    &service_type,
                    &device_name,
                    &device_name,
                    "127.0.0.1",
                    6789,
                    Some(props),
                ).expect("Failed to create service info");

                daemon_lock.register(my_service)
                    .expect("Failed to register mDNS service");

                println!("✅ Registered device: {}", device_name);
            });
        });

        Ok(())
    }
}