use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default)]
pub enum DomainStrategy {
    #[default]
    AsIs,
    UseIP,
    UseIPv4,
    UseIPv4v6,
    UseIPv6,
    UseIPv6v4,
    ForceIP,
    ForceIPv6,
    ForceIPv6v4,
    ForceIPv4,
    ForceIPv4v6,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreedomSettings {
    domain_strategy: Option<DomainStrategy>,
}
