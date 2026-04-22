use serde::{Deserialize, Serialize};

use crate::xray::{dns::Dns, fakedns::FakeDns, inbound::Inbound, log::Log, outbound::Outbound};

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    log: Option<Log>,
    dns: Option<Dns>,
    #[serde(alias = "FakeDNS")]
    fakedns: Option<FakeDns>,
    inbounds: Vec<Inbound>,
    outbounds: Vec<Outbound>,
}
