use crate::ui::widgets::fs_entry::fs_entry_message::FsEntryMessage;
use crate::utils::fs_entry_data::FsEntryData;
use std::path::PathBuf;

#[derive(Clone)]
pub enum FsEntryBoxMessage {
    FsEntryMessage(FsEntryMessage),
    FsEntriesInPathRetrieved(Vec<FsEntryData>, PathBuf)
}