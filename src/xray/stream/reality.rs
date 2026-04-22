use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fingerprint {
    Chrome,
    Firefox,
    Safari,
    Ios,
    Android,
    Edge,
    Random,
    Randomized,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RealitySettings {
    show: bool,
    target: String,
    xver: u8,
    server_names: Vec<String>,
    private_key: String,
    min_client_ver: Option<String>,
    max_client_ver: Option<String>,
    max_time_diff: u64,
    short_ids: Vec<String>,
    fingerprint: Fingerprint,
    spider_x: String,
}
