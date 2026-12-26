use iced::application;
use crate::ui::state::State;

pub mod ui;

#[tokio::main]
async fn main() -> iced::Result {
    iced::run(State::update, State::view)
}