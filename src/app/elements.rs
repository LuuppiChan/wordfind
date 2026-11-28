/*!
Custom element functions for convenience.
*/

#![allow(unused_imports)]

use crate::{
    app::{config::FilterConfig, state::App},
    data::filter::{Filter, FilterData, SortBy},
    message::{IcedUpadte, Message, Set, Update},
};
use iced::{
    Alignment::{Center, Start},
    Background, Element,
    Length::{self, Fill, FillPortion},
    Padding, Theme, color,
    widget::{
        button, checkbox, column, container, pane_grid, pick_list, row, scrollable, slider, space,
        text, text_editor, text_input,
    },
};
use strum::VariantArray;

/// Generates a filter enement
pub fn show_filter<'a>(
    (filter, cfg): (&'a Filter, &'a FilterConfig),
    paragraph: u32,
) -> Element<'a, Message> {
    let name = cfg.filter.as_ref();
    let filler = space::horizontal().width(Fill);
    let ele: Element<'_, Message> = match &cfg.data {
        FilterData::None => row![filler].align_y(Center).into(),
        FilterData::String(string) => text_input(name, string)
            .size(paragraph)
            .on_input(|input| Message::Update(Update::FilterString(*filter, input)))
            .into(),
        FilterData::Number(number) => column![
            row![
                text_input("Value", &cfg.buffer1)
                    .size(paragraph)
                    .on_input(|text| Message::Update(Update::FilterBuffer {
                        filter: *filter,
                        and_then: match text.parse::<i64>() {
                            Ok(num) => Some(Box::new(Message::Update(Update::FilterNumber(
                                num, *filter
                            )))),
                            Err(_) => None,
                        },
                        new_buffer1: Some(text),
                        new_buffer2: None,
                    }))
                    .width(Length::Fixed(150.0)),
                space::horizontal().width(Fill),
            ],
            row![
                slider(
                    number.range.min as f64..=number.range.max as f64,
                    number.current as f64,
                    |new| { Message::Update(Update::FilterNumber(new as i64, *filter,)) }
                )
                .step(1)
            ]
            .spacing(4)
            .align_y(Center)
        ]
        .spacing(4)
        .align_x(Center)
        .into(),
        FilterData::Range(range) => {
            column![
                row![
                    text!("Min: ").size(paragraph),
                    // write!() to buffer for speed
                    text_input("Min...", &cfg.buffer1)
                        .size(paragraph)
                        .on_input(|text| Message::Update(Update::FilterBuffer {
                            filter: *filter,
                            and_then: match text.parse::<i64>() {
                                Ok(min) => Some(Box::new(Message::Update(Update::FilterRange(
                                    (min, range.current.max,).into(),
                                    *filter
                                )))),
                                Err(_) => None,
                            },
                            new_buffer1: Some(text),
                            new_buffer2: None,
                        }))
                        .width(Length::Fixed(150.0)),
                    space::horizontal().width(Fill),
                    text!("Max: ").size(paragraph),
                    text_input("Max...", &cfg.buffer2)
                        .size(paragraph)
                        .on_input(|text| Message::Update(Update::FilterBuffer {
                            filter: *filter,
                            and_then: match text.parse::<i64>() {
                                Ok(max) => Some(Box::new(Message::Update(Update::FilterRange(
                                    (range.current.min, max,).into(),
                                    *filter
                                )))),
                                Err(_) => None,
                            },
                            new_buffer1: None,
                            new_buffer2: Some(text),
                        }))
                        .width(Length::Fixed(150.0)),
                ]
                .align_y(Center),
                row![
                    text!("Min").size(paragraph).width(50.0),
                    slider(
                        range.full.min as f64..=range.full.max as f64,
                        range.current.min as f64,
                        |new| {
                            Message::Update(Update::FilterRange(
                                (new as i64, range.current.max.max(new as i64)).into(),
                                *filter,
                            ))
                        }
                    )
                    .step(1)
                ]
                .spacing(4)
                .align_y(Center),
                row![
                    text!("Max").size(paragraph).width(50.0),
                    slider(
                        range.full.min as f64..=range.full.max as f64,
                        range.current.max as f64,
                        |new| {
                            Message::Update(Update::FilterRange(
                                (range.current.min.min(new as i64), new as i64).into(),
                                *filter,
                            ))
                        }
                    )
                    .step(1)
                ]
                .spacing(4)
                .align_y(Center),
            ]
            .align_x(Center)
            .into()
        }
        FilterData::SortBy(sort_by) => row![
            pick_list(SortBy::VARIANTS, Some(sort_by), |new| {
                Message::Update(Update::FilterSortBy(*filter, new))
            })
            .text_size(paragraph),
            filler
        ]
        .align_y(Center)
        .into(),
    };

    row![
        // has label. Idk why I didn't use it.
        checkbox(cfg.enabled)
            .on_toggle(|enabled| Message::Update(Update::FilterEnabled(*filter, enabled)))
            .size(paragraph),
        text!("{}", filter.as_ref()).size(paragraph),
        ele,
        if cfg.favorite {
            button(text("★").size(paragraph))
        } else {
            button(text("☆").size(paragraph))
        }
        .padding(Padding::new(-2.0))
        .on_press(Message::Update(Update::ToggleFavoriteFilter(*filter)))
        .style(button::text),
        // TODO: subject to change. For scroll bar to not hide anything.
        // space::horizontal().width(8.0),
    ]
    .spacing(4)
    .align_y(Center)
    .into()
}

pub fn show_word<'a>(
    word: &'a str,
    idx: usize,
    favorite_idx: usize,
    is_saved: bool,
    paragraph: u32,
    is_checked: bool,
) -> Element<'a, Message> {
    let word_edit = text_input("Edit word", word)
        .on_input(move |edited| Message::Update(Update::WordListEditWord { idx, edited }))
        .style(text_input_text_style)
        .size(paragraph);

    let save_toggle = if is_saved {
        button(text("★").size(paragraph)).on_press(Message::Update(Update::FavoriteRemoveIndex {
            idx: favorite_idx,
        }))
    } else {
        button(text("☆").size(paragraph))
            .on_press(Message::Update(Update::FavoriteAddIndex { idx }))
    }
    .padding(Padding::new(-2.0))
    .style(button::text);

    let copy_button = button(text("⧉").size(paragraph))
        .padding(Padding::new(-2.0))
        .style(button::text)
        .on_press(Message::Set(Set::CopyWord(idx)));

    // ○ ◉
    let check_box = checkbox(is_checked)
        .size(paragraph)
        .on_toggle(move |_state| Message::Set(Set::WordCheckToggle(idx as u32)));

    let remove_button = button(text("⌫").size(paragraph / 3 * 2))
        .padding(-2.0)
        .style(button::text)
        .on_press(Message::Update(Update::WordListRemoveIndex { idx }));

    row![
        check_box,
        space::horizontal().width(16),
        save_toggle,
        space::horizontal().width(16),
        copy_button,
        space::horizontal().width(12),
        word_edit,
        remove_button,
        space::horizontal().width(16),
    ]
    .align_y(Center)
    .into()
}

pub fn show_favorite_word<'a>(
    word: &'a str,
    favorite_idx: usize,
    paragraph: u32,
) -> Element<'a, Message> {
    let word_edit = text_input("Edit word", word)
        .on_input(move |edited| {
            Message::Update(Update::FavoriteEditWord {
                idx: favorite_idx,
                edited,
            })
        })
        .style(text_input_text_style)
        .size(paragraph);

    let save_toggle = button(text("★").size(paragraph))
        .padding(Padding::new(-2.0))
        .style(button::text)
        .on_press(Message::Update(Update::FavoriteRemoveIndex {
            idx: favorite_idx,
        }));

    let copy_button = button(text("⧉").size(paragraph))
        .padding(Padding::new(-2.0))
        .style(button::text)
        .on_press(Message::Set(Set::CopyFavorite(favorite_idx)));

    let remove_button = button(text("⌫").size(paragraph / 3 * 2))
        .padding(-2.0)
        .style(button::text)
        .on_press(Message::Update(Update::FavoriteRemoveIndex {
            idx: favorite_idx,
        }));

    row![
        save_toggle,
        space::horizontal().width(16),
        copy_button,
        space::horizontal().width(12),
        word_edit,
        remove_button,
        space::horizontal().width(16),
    ]
    .align_y(Center)
    .into()
}

pub fn text_input_text_style(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let transparent = color!(0, 0, 0, 0.0);
    let mut style = text_input::default(theme, status);
    style.background = Background::Color(transparent);
    style.border = iced::Border {
        color: transparent,
        width: 0.0,
        radius: 0.into(),
    };
    style
}
