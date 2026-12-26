use iced::Element;
use iced::widget::{button, text};
use crate::ui::message::Message;

#[derive(Default)]
pub struct State {

}

impl State {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::ButtonPressed => {
                println!("adsd");
            }
        }
    }
    pub fn view(&self) -> Element<'_, Message> {
        button(
            text!("Button")
        )
            .on_press(Message::ButtonPressed)
            .into()
    }
}