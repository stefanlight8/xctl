mod menubar;
mod message;
mod state;

use crate::app::state::State;
use iced::window::Settings;

pub fn run() -> iced::Result {
    iced::application(State::new, State::update, State::view)
        .window(Settings::default())
        .title("xctl")
        .run()
}
