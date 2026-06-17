//! I/O Relay — I/O Protocol on every messaging surface.
//!
//! Runs Telegram, WhatsApp, Signal, and Discord bots.
//! Each handler wraps the I/O Protocol with session management,
//! self-destruct timers, receipt verification, and warrant canary.
//!
//! ```bash
//! cargo run -- --config relay.toml
//! ```

mod handlers;

use handlers::{telegram::TelegramHandler, Handler};
use std::sync::Arc;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let config = Config::load()?;
    let io_client = Arc::new(IoRelayClient::new(&config.io_api_url));

    let mut handles = vec![];

    if let Some(ref tg) = config.telegram {
        info!("starting Telegram relay: @{}", tg.bot_username);
        let handler = TelegramHandler::new(tg.token.clone(), io_client.clone());
        handles.push(tokio::spawn(async move { handler.run().await }));
    }

    if let Some(ref wa) = config.whatsapp {
        info!("starting WhatsApp relay");
        let handler = handlers::whatsapp::WhatsAppHandler::new(
            wa.phone_number_id.clone(),
            wa.access_token.clone(),
            io_client.clone(),
        );
        handles.push(tokio::spawn(async move { handler.run().await }));
    }

    if let Some(ref sig) = config.signal {
        info!("starting Signal relay");
        let handler = handlers::signal::SignalHandler::new(
            sig.phone_number.clone(),
            io_client.clone(),
        );
        handles.push(tokio::spawn(async move { handler.run().await }));
    }

    if let Some(ref dc) = config.discord {
        info!("starting Discord relay");
        let handler = handlers::discord::DiscordHandler::new(
            dc.token.clone(),
            io_client.clone(),
        );
        handles.push(tokio::spawn(async move { handler.run().await }));
    }

    for h in handles {
        let _ = h.await;
    }

    Ok(())
}

// ── Config ──

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Config {
    io_api_url: String,
    telegram: Option<TelegramConfig>,
    whatsapp: Option<WhatsAppConfig>,
    signal: Option<SignalConfig>,
    discord: Option<DiscordConfig>,
}

#[derive(Debug, Deserialize)]
struct TelegramConfig {
    token: String,
    bot_username: String,
}

#[derive(Debug, Deserialize)]
struct WhatsAppConfig {
    phone_number_id: String,
    access_token: String,
}

#[derive(Debug, Deserialize)]
struct SignalConfig {
    phone_number: String,
}

#[derive(Debug, Deserialize)]
struct DiscordConfig {
    token: String,
}

impl Config {
    fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let args: Vec<String> = std::env::args().collect();
        let path = args.get(1).map(|s| s.as_str()).unwrap_or("relay.toml");
        let contents = std::fs::read_to_string(path)?;
        Ok(toml::from_str(&contents)?)
    }
}

// ── I/O Client wrapper ──

use reqwest::Client as HttpClient;
use serde_json::Value;

pub struct IoRelayClient {
    base_url: String,
    http: HttpClient,
}

impl IoRelayClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.to_string(),
            http: HttpClient::new(),
        }
    }

    pub async fn completion(&self, prompt: &str, ttl: u64) -> Result<String, String> {
        let resp: Value = self.http
            .post(format!("{}/v1/completions", self.base_url))
            .json(&serde_json::json!({
                "prompt": prompt,
                "model": "auto",
                "ttl": ttl,
                "redact": true,
                "receipt": true,
            }))
            .send().await.map_err(|e| e.to_string())?
            .json().await.map_err(|e| e.to_string())?;

        let text = resp["text"].as_str().unwrap_or("").to_string();
        let receipt_id = resp["receipt"]["receipt_id"].as_str().unwrap_or("?");
        Ok(format!("{}\n\n— 📜 receipt: {:.8}", text, receipt_id))
    }

    pub async fn canary(&self) -> Result<String, String> {
        let resp: Value = self.http
            .get(format!("{}/v1/canary", self.base_url))
            .send().await.map_err(|e| e.to_string())?
            .json().await.map_err(|e| e.to_string())?;

        Ok(format!(
            "🕊️ I/O WARRANT CANARY — {}\nNSLs: {} | Gag orders: {} | Secret orders: {}\nStatus: {}",
            resp["date"].as_str().unwrap_or("?"),
            resp["national_security_letters"].as_i64().unwrap_or(0),
            resp["gag_orders"].as_i64().unwrap_or(0),
            resp["secret_court_orders"].as_i64().unwrap_or(0),
            if resp["alive"].as_bool().unwrap_or(false) { "🟢 Alive" } else { "🔴 DEAD" },
        ))
    }

    pub async fn health(&self) -> Result<String, String> {
        let resp: Value = self.http
            .get(format!("{}/v1/health", self.base_url))
            .send().await.map_err(|e| e.to_string())?
            .json().await.map_err(|e| e.to_string())?;

        Ok(format!(
            "I/O Status: {} | Models: {} | Queue: {} | Canary: {}",
            resp["status"].as_str().unwrap_or("?"),
            resp["active_models"].as_array().map(|a| a.len()).unwrap_or(0),
            resp["queue_depth"].as_i64().unwrap_or(0),
            if resp["canary_alive"].as_bool().unwrap_or(false) { "🟢" } else { "🔴" },
        ))
    }
}
