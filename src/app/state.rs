use crate::{app::message::Message, xray::config::Config};
use iced::{Element, widget::column};

pub struct State {
    config: Config,
}

impl State {
    pub fn new() -> Self {
        Self {
            config: Config::default(),
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            _ => todo!(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        column![].into()
    }
}
