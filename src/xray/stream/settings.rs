use crate::xray::stream::{
    grpc::GrpcSettings, httpupgrade::HttpUpgradeSettings, hysteria::HysteriaSettings,
    kcp::KcpSettings, raw::RawSettings, reality::RealitySettings, tls::TlsSettings, ws::WsSettings,
    xhttp::XhttpSettings,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Network {
    Raw,
    Xhttp,
    Kcp,
    Grpc,
    Ws,
    HttpUpgrade,
    Hysteria,
    Tcp,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Security {
    None,
    Tls,
    Reality,
}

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
pub struct Sockopt {
    mark: u64,
    tcp_fast_open: bool,
    domain_strategy: DomainStrategy,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamSettings {
    network: Network,
    security: Security,
    tls_settings: Option<TlsSettings>,
    reality_settings: Option<RealitySettings>,
    raw_settings: Option<RawSettings>,
    xhttp_settings: Option<XhttpSettings>,
    kcp_settings: Option<KcpSettings>,
    grpc_settings: Option<GrpcSettings>,
    ws_settings: Option<WsSettings>,
    httpupgrade: Option<HttpUpgradeSettings>,
    hysteria_settings: Option<HysteriaSettings>,
    sockopt: Sockopt,
}
