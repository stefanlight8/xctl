use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Fallback {
    name: Option<String>,
    alpn: String,
    path: String,
    dest: u64,
    xver: u8,
}
