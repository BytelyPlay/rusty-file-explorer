use crate::ui::widgets::fs_entry_box::fs_entry_box_message::FsEntryBoxMessage;

/// This is the root message for Iced.
/// This contains all the messages Iced can emit. 
/// A message can contain an enum that represents another message.
#[derive(Clone)]
pub enum Message {
    FsEntryBoxMessage(FsEntryBoxMessage)
}