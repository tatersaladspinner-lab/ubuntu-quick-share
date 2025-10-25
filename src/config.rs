// src/config.rs
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use anyhow::Result;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    pub signaling: SignalingConfig,
    pub stun_servers: Vec<String>,
    pub turn_servers: Vec<TurnServer>,
    pub ui: UiConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SignalingConfig {
    pub server_url: String,
    pub reconnect_attempts: u32,
    pub timeout_seconds: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TurnServer {
    pub url: String,
    pub username: Option<String>,
    pub credential: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UiConfig {
    pub theme: String,
    pub show_debug_info: bool,
    pub auto_accept_transfers: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            signaling: SignalingConfig {
                server_url: "ws://localhost:9001".to_string(),
                reconnect_attempts: 3,
                timeout_seconds: 30,
            },
            stun_servers: vec![
                "stun:stun.l.google.com:19302".to_string(),
                "stun:stun1.l.google.com:19302".to_string(),
            ],
            turn_servers: vec![],
            ui: UiConfig {
                theme: "default".to_string(),
                show_debug_info: false,
                auto_accept_transfers: false,
            },
        }
    }
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        match Self::config_path() {
            Ok(config_path) => {
                if config_path.exists() {
                    let content = std::fs::read_to_string(&config_path)?;
                    Ok(toml::from_str(&content)?)
                } else {
                    println!("Config file not found, creating default at {:?}", config_path);
                    let default = Self::default();

                    // Try to save, but don't fail if it doesn't work
                    if let Err(e) = default.save() {
                        eprintln!("Warning: Could not save config file: {}", e);
                        eprintln!("Using default configuration in memory");
                    }

                    Ok(default)
                }
            }
            Err(e) => {
                eprintln!("Warning: Could not determine config path: {}", e);
                eprintln!("Using default configuration in memory");
                Ok(Self::default())
            }
        }
    }

    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;

        // Ensure parent directory exists
        if let Some(parent) = config_path.parent() {
            if !parent.exists() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| anyhow::anyhow!("Failed to create config directory: {}", e))?;
            }
        }

        let content = toml::to_string_pretty(self)
            .map_err(|e| anyhow::anyhow!("Failed to serialize config: {}", e))?;

        std::fs::write(&config_path, content)
            .map_err(|e| anyhow::anyhow!("Failed to write config file: {}", e))?;

        println!("✅ Config saved to: {:?}", config_path);
        Ok(())
    }

    fn config_path() -> Result<PathBuf> {
        // Try XDG config dir first
        if let Some(config_dir) = dirs::config_dir() {
            let mut path = config_dir;
            path.push("quick-share");
            path.push("config.toml");
            return Ok(path);
        }

        // Fallback: try home directory
        if let Some(home) = dirs::home_dir() {
            let mut path = home;
            path.push(".quick-share");
            path.push("config.toml");
            return Ok(path);
        }

        // Last resort: current directory
        let mut path = std::env::current_dir()
            .map_err(|e| anyhow::anyhow!("Could not determine current directory: {}", e))?;
        path.push("quick-share-config.toml");

        Ok(path)
    }

    pub fn test_config() -> Self {
        Self {
            signaling: SignalingConfig {
                server_url: "ws://localhost:9001".to_string(),
                reconnect_attempts: 3,
                timeout_seconds: 30,
            },
            stun_servers: vec![
                "stun:stun.l.google.com:19302".to_string(),
                "stun:stun1.l.google.com:19302".to_string(),
            ],
            turn_servers: vec![],
            ui: UiConfig {
                theme: "default".to_string(),
                show_debug_info: true,
                auto_accept_transfers: false,
            },
        }
    }
}