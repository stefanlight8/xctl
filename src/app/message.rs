use std::path::PathBuf;

use crate::{app::menubar::action::MenuAction, xray::config::Config};

pub enum Message {
    MenuMessage(MenuAction),
    SelectedFile(PathBuf),
    LoadedConfig(Config),
    SavedConfig,
}
