// worm.rs — WORM chain for the 6502 VM
use sha2::{Sha256, Digest};
use std::path::PathBuf;
use tokio::fs::OpenOptions;
use tokio::io::AsyncWriteExt;

pub struct WormChain {
    path: PathBuf,
    prev_hash: String,
}

impl WormChain {
    pub fn new(path: &str) -> Self {
        Self {
            path: PathBuf::from(path),
            prev_hash: "genesis".to_string(),
        }
    }

    pub async fn seal(&mut self, agent: &str, event: &str, payload: &str) -> String {
        let data = format!("{}:{}:{}:{}:{}", self.prev_hash, agent, event, payload,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis());

        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        let hash = format!("{:x}", hasher.finalize());
        let hash_short = &hash[..16];

        let entry = serde_json::json!({
            "hash": hash_short,
            "prev": &self.prev_hash[..self.prev_hash.len().min(16)],
            "agent": agent,
            "event": event,
            "payload": payload,
        });

        self.prev_hash = hash_short.to_string();

        // Append to WORM file
        if let Ok(mut f) = OpenOptions::new().create(true).append(true)
            .open(&self.path).await {
            let _ = f.write_all(format!("{}\n", entry).as_bytes()).await;
        }

        hash_short.to_string()
    }
}
