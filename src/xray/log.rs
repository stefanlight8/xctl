use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
    None,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MaskAddress {
    Quarter,
    Half,
    Full,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Log {
    #[serde(alias = "access")]
    access_path: PathBuf,
    #[serde(alias = "error")]
    error_path: PathBuf,
    loglevel: LogLevel,
    dns_log: bool,
    mask_address: MaskAddress,
}
