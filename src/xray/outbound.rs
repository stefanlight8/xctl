use crate::xray::outbounds::{blackhole::BlackholeSettings, freedom::FreedomSettings};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "protocol", rename_all = "lowercase")]
pub enum Outbound {
    Blackhole {
        settings: BlackholeSettings,
        tag: String,
    },
    Freedom {
        settings: FreedomSettings,
        tag: String,
    },
}
