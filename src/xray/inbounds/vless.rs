use crate::xray::fallback::Fallback;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Flow {
    XtlsRprxVision,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Client {
    id: String,
    level: u8,
    email: String,
    flow: Flow,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Decryption {
    None,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VlessSettings {
    clients: Vec<Client>,
    decryption: Decryption,
    fallbacks: Vec<Fallback>,
}
