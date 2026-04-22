use crate::xray::{inbounds::vless::VlessSettings, stream::settings::StreamSettings};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sniffing {
    enabled: bool,
    dest_override: Vec<String>,
    metadata_only: bool,
    domains_excluded: Vec<String>,
    ips_excluded: Vec<String>,
    route_only: bool,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(
    tag = "protocol",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum Inbound {
    Vless {
        listen: Option<String>,
        port: u64,
        settings: VlessSettings,
        stream_settings: StreamSettings,
        tag: String,
        sniffing: Sniffing,
    },
}
