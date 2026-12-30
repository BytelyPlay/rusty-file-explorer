use crate::ui::widgets::fs_entry::fs_entry_message::FsEntryMessage;
use crate::utils::fs_entry_data::FsEntryData;
use iced::widget::button::Style;
use iced::widget::{button, column, space, text};
use iced::{Background, Color, Element, Theme};

/// This may represent a file, folder or whatever else is a sort of entry on a filesystem.
pub struct FsEntryWidget {
    // TODO: The images
    // image_handle: Handle,

    pub data: FsEntryData,
    pub selected: bool,
}

impl FsEntryWidget {
    pub fn view(&self) -> Element<'_, FsEntryMessage> {
        const BACKGROUND_WHEN_SELECTED: Color = Color::from_rgb(0.0f32, 0.0f32, 1.0f32);
        const BACKGROUND_WHEN_NOT_SELECTED: Color = Color::BLACK;

        column![
            button(space()).style(|_theme: &'_ Theme, _status| Style {
                background: Some(Background::Color(if self.selected {
                    BACKGROUND_WHEN_SELECTED
                } else {
                    BACKGROUND_WHEN_NOT_SELECTED
                })),
                text_color: Default::default(),
                border: Default::default(),
                shadow: Default::default(),
                snap: false
            }),
            text!(
                "{}{}",
                self.data.file_name.to_string_lossy(),

                if self.data.file_name.to_str().is_none() {
                    " (invalid UTF-8)"
                } else {
                    ""
                }
            )
        ]
        .into()
    }
}
