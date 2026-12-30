use std::path::PathBuf;
use crate::ui::widgets::fs_entry::fs_entry_widget::FsEntryWidget;
use crate::ui::widgets::fs_entry_box::fs_entry_box_message::FsEntryBoxMessage;
use iced::Element;
use iced::widget::{Row, scrollable};
use crate::handlers::file_ops;
use crate::ui::widgets::fs_entry::fs_entry_message::FsEntryMessage;

/// This contains all of the filesystem entries in a specific directory.
#[derive(Default)]
pub struct DirectoryWidget {
    pub path: PathBuf,
    pub fs_entries: Vec<FsEntryWidget>
}

impl DirectoryWidget {
    pub fn update(&mut self, message: FsEntryBoxMessage) {
        match message {
            FsEntryBoxMessage::FsEntryMessage(fs_entry_message) => {
                match fs_entry_message {
                    FsEntryMessage::FsEntryClicked(file_name) =>
                        file_ops::fs_entry_clicked(file_name, self)
                }
            }
            FsEntryBoxMessage::FsEntriesInPathRetrieved(
                files,
                _directory
            ) => {
                self.fs_entries = files.into_iter().map(|data| FsEntryWidget {
                    data,
                    selected: false
                }).collect();
            }
        }
    }
    pub fn view(&self) -> Element<'_, FsEntryBoxMessage> {
        scrollable(
            Row::with_children(
                self.fs_entries
                    .iter()
                    .map(|fs_entry| {
                        fs_entry.view()
                    })
                    .map(
                        |element|
                            element.map(FsEntryBoxMessage::FsEntryMessage)
                    )
            )
        ).into()
    }
}
