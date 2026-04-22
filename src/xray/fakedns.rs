use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FakeDns {
    ip_pool: String,
    pool_size: u64,
}
