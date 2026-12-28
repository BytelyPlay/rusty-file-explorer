use iced::Element;
use iced::widget::{image, button};
use iced::widget::image::Handle;
use crate::ui::widgets::fs_entry::fs_entry_message::FsEntryMessage;

/// This may represent a file, folder or whatever else is a sort of entry on a filesystem.
pub struct FsEntry {
    image_handle: Handle,
    file_name: String,
    selected: bool
}

impl FsEntry {
    pub fn update(&mut self, msg: FsEntryMessage) {

    }
    pub fn view(&self) -> Element<'_, FsEntryMessage> {
        button(
            iced::widget::image(
                &self.image_handle
            )
        )
            .on_press(FsEntryMessage::FsEntryClicked)
            .into()
    }
}