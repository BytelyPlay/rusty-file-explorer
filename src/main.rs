use iced::application;
use crate::ui::state::State;

/// This is the UI module.
/// It contains everything to do with Iced and the UI.
pub mod ui;

/// This contains all the handlers for all the messages that Iced may emit.
pub mod handlers;
/// This contains helpers.
pub mod utils;

/// This is the main function.
/// It is the entrypoint of the app.
fn main() -> iced::Result {
    /// This const string contains the title of the window.
    const WINDOW_TITLE: &str = "Rusty File Explorer";
    
    application(State::default, State::update, State::view)
        .title(WINDOW_TITLE)
        .run()
}