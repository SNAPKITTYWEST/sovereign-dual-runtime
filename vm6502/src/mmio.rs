// mmio.rs — MMIO doorbell interface (Unix socket IPC)
use tokio::net::UnixListener;

pub struct DoorbellMMIO {
    socket_path: String,
    pending: std::sync::Arc<std::sync::Mutex<Vec<u64>>>,
}

impl DoorbellMMIO {
    pub fn new(path: &str) -> Self {
        let pending = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let pending_clone = pending.clone();
        let path_str = path.to_string();

        // Spawn listener
        tokio::spawn(async move {
            let _ = std::fs::remove_file(&path_str);
            if let Ok(listener) = UnixListener::bind(&path_str) {
                loop {
                    if let Ok((mut stream, _)) = listener.accept().await {
                        let pending = pending_clone.clone();
                        tokio::spawn(async move {
                            use tokio::io::AsyncReadExt;
                            let mut buf = [0u8; 8];
                            if stream.read_exact(&mut buf).await.is_ok() {
                                let descriptor = u64::from_le_bytes(buf);
                                pending.lock().unwrap().push(descriptor);
                            }
                        });
                    }
                }
            }
        });

        Self { socket_path: path.to_string(), pending }
    }

    pub fn poll(&self) -> Option<u64> {
        self.pending.lock().unwrap().pop()
    }
}
