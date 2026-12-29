use crate::ui::widgets::fs_entry::fs_entry_message::FsEntryMessage;

#[derive(Clone)]
pub enum FsEntryBoxMessage {
    FsEntryMessage(FsEntryMessage)
}