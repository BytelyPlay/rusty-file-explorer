use iced::{application, Program};
use crate::ui::state::State;

pub mod ui;
pub mod handlers;

#[tokio::main]
async fn main() -> iced::Result {
    const WINDOW_TITLE: &'static str = "Rusty File Explorer";
    
    application(State::default, State::update, State::view)
        .title(WINDOW_TITLE)
        .run()
}