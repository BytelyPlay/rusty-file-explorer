use crate::ui::message::Message;
use iced::Element;

use crate::handlers::file_ops;

// TODO: Finish documenting this thing.
/// This is the root state for Iced.
/// It contains the state of the app, and its view and update function render and
#[derive(Default)]
pub struct State {

}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::FsEntryClicked => file_ops::fs_entry_clicked(self) 
        }
    }
    pub fn view(&self) -> Element<'_, Message> {
    }
}