use crate::ui::message::Message;
use iced::Element;
use crate::ui::widgets::fs_entry_box::directory_widget::DirectoryWidget;

/// This is the root state for Iced.
/// It contains the state of the app.
/// Its view method renders the app and its update method handles any emitted messages.
#[derive(Default)]
pub struct State {
    fs_entry_box: DirectoryWidget
}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::FsEntryBoxMessage(fs_entry_box_message) => {
                self.fs_entry_box.update(
                    fs_entry_box_message
                )
            }
        }
    }
    pub fn view(&self) -> Element<'_, Message> {
        self.fs_entry_box.view()
            .map(Message::FsEntryBoxMessage)
    }
}