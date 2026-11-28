#![windows_subsystem = "windows"]
use iced::Task;

use crate::{
    app::state::App,
    message::{Init, Message},
};

mod app;
mod data;
mod message;

fn main() -> Result<(), iced::Error> {
    iced::application(
        || (App::default(), Task::done(Message::Init(Init::App))),
        App::update,
        App::view,
    )
    .title(App::title)
    .theme(App::theme)
    .subscription(App::subscription)
    .transparent(true)
    .window(iced::window::Settings {
        transparent: true,
        blur: true,
        exit_on_close_request: false,
        ..Default::default()
    })
    .style(App::style)
    .run()
}
