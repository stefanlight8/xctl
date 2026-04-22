use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum QueryStrategy {
    UseIP,
    UseIPv4,
    UseIPv6,
    UseSystem,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsServer {
    address: String,
    port: u64,
    domains: Vec<String>,
    #[serde(alias = "expectedIPs")]
    expected_ips: Vec<String>,
    #[serde(alias = "unexpectedIPs")]
    unexpected_ips: Vec<String>,
    skip_fallback: bool,
    timeout_ms: u64,
    final_query: bool,
    query_strategy: Option<QueryStrategy>,
    tag: Option<String>,
    #[serde(alias = "clientIP")]
    client_ip: Option<String>,
    serve_stale: bool,
    #[serde(alias = "serveExpiredTTL")]
    serve_expired_ttl: bool,
    disable_cache: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dns {
    hosts: HashMap<String, Vec<String>>,
    servers: Vec<DnsServer>,
    client_ip: String,
    query_strategy: QueryStrategy,
    serve_stale: bool,
    #[serde(alias = "serveExpiredTTL")]
    serve_expired_ttl: bool,
    disable_cache: bool,
    disable_fallback: bool,
    disable_fallback_if_match: bool,
    enable_parallel_query: bool,
    tag: String,
}
