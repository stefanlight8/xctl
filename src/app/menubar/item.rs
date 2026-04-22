use crate::app::menubar::action::MenuAction;

pub enum MenuItem {
    MenuAction { label: String, action: MenuAction },
}

impl MenuItem {}
