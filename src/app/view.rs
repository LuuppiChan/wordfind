#![allow(unused_imports)]

use crate::{
    app::{
        config::FilterConfig,
        elements::{show_favorite_word, show_filter, show_word},
        state::App,
    },
    data::filter::{Filter, FilterData, SortBy},
    message::{Destroy, IcedUpadte, Init, Message, Prompt, Set, Update},
};
use iced::{
    Alignment::{Center, Start},
    Background, Element,
    Length::{self, Fill, FillPortion, Shrink},
    advanced::{Widget, mouse},
    color,
    widget::{
        button, checkbox, column, container, mouse_area, pane_grid, pick_list, row, scrollable,
        slider, space, text, text_input, tooltip,
    },
};

use super::config::{PaneType, ViewState};

impl App {
    pub fn view(&self) -> Element<'_, Message> {
        let content: Element<'_, Message> = match self.view_state {
            ViewState::Main => {
                let status_bar = row![
                    text(&self.info_strings.file_load_feedback).size(self.style.small),
                    space::horizontal().width(8),
                    text(&self.info_strings.copy_feedback).size(self.style.small),
                    space::horizontal().width(8),
                    text(&self.info_strings.event_details).size(self.style.small),
                    space::horizontal().width(Fill)
                ]
                .height(Shrink)
                .align_y(Center)
                .width(Fill);

                #[cfg(feature = "built_in_word_lists")]
                let built_in_word_lists = checkbox(self.pane_visible(PaneType::BuiltInWordLists))
                    .label("BuiltInWordLists")
                    .size(self.style.small)
                    .on_toggle(|_state| {
                        Message::Set(Set::PaneToggleVisible(PaneType::BuiltInWordLists))
                    });
                #[cfg(not(feature = "built_in_word_lists"))]
                let built_in_word_lists: Option<&str> = None;

                let quick_actions = row![
                    tooltip(
                        button(text("Shuffle").size(self.style.p))
                            .on_press(Message::Update(Update::SortVisible)),
                        tooltip_text("Shuffle visible matching words (Ctrl+r)"),
                        tooltip::Position::Bottom
                    ),
                    space::horizontal().width(Fill),
                    row![
                        checkbox(self.pane_visible(PaneType::FavoriteFilters))
                            .label("FavoriteFilters")
                            .size(self.style.small)
                            .on_toggle(|_state| Message::Set(Set::PaneToggleVisible(
                                PaneType::FavoriteFilters
                            ))),
                        checkbox(self.pane_visible(PaneType::AllFilters))
                            .label("AllFilters")
                            .size(self.style.small)
                            .on_toggle(|_state| Message::Set(Set::PaneToggleVisible(
                                PaneType::AllFilters
                            ))),
                        checkbox(self.pane_visible(PaneType::MatchingWords))
                            .label("MatchingWords")
                            .size(self.style.small)
                            .on_toggle(|_state| Message::Set(Set::PaneToggleVisible(
                                PaneType::MatchingWords
                            ))),
                        checkbox(self.pane_visible(PaneType::FavoriteWords))
                            .label("FavoriteWords")
                            .size(self.style.small)
                            .on_toggle(|_state| Message::Set(Set::PaneToggleVisible(
                                PaneType::FavoriteWords
                            ))),
                        built_in_word_lists,
                        tooltip(
                            button(text("All Checked").size(self.style.small))
                                .on_press(Message::Set(Set::WordCheckAll)),
                            tooltip_text("Check all the words"),
                            tooltip::Position::Bottom,
                        ),
                        tooltip(
                            button(text("All Unchecked").size(self.style.small))
                                .on_press(Message::Set(Set::WordUncheckAll)),
                            tooltip_text("Check all the words"),
                            tooltip::Position::Bottom
                        ),
                        tooltip(
                            button(text("Load").size(self.style.small))
                                .on_press(Message::Prompt(Prompt::WordFile)),
                            tooltip_text(
                                "Load a word file (appends to the currently loaded words)"
                            ),
                            tooltip::Position::Bottom
                        ),
                        tooltip(
                            button(text("Unload").size(self.style.small))
                                .on_press(Message::Destroy(Destroy::WordList)),
                            tooltip_text("Unload all words (favorites aren't touched)"),
                            tooltip::Position::Bottom
                        ),
                    ]
                    .align_y(Center)
                    .spacing(4)
                    .height(Shrink)
                    .wrap()
                ]
                .width(Fill)
                .spacing(4)
                .align_y(Center)
                .height(Shrink);

                let pane = pane_grid(&self.panes, |_pane, state, _is_maximized| {
                    let bar = pane_grid::TitleBar::new(state.as_ref()).padding(8);

                    let content: Element<'_, Message> = match state {
                        PaneType::AllFilters => {
                            let filters = self.filter_all_order.iter().map(|f| {
                                row![
                                    show_filter((f, self.filters.get(f).unwrap()), self.style.p),
                                    space::horizontal().width(8.0),
                                ]
                                .align_y(Center)
                                .into()
                            });

                            scrollable(column(filters).spacing(4).padding(8).align_x(Start)).into()
                        }
                        PaneType::MatchingWords => column![
                            tooltip(
                                text_input("Search/add word", &self.matching_search)
                                    .size(self.style.small)
                                    .on_input(|query| Message::Update(Update::MatchingSearch(
                                        query
                                    )))
                                    .on_submit_maybe(if self.matching_search.is_empty() {
                                        None
                                    } else {
                                        Some(Message::Update(Update::MatchingSearchAdd))
                                    }),
                                tooltip_text(concat!(
                                    "Filter matching words with this pattern ",
                                    "or write a new word and press enter to add it."
                                )),
                                tooltip::Position::Top
                            ),
                            scrollable(
                                column(self.words_visible.iter().map(|idx| {
                                    let word = self.words_all.get_index(*idx as usize).unwrap();
                                    let favorite_idx = self
                                        .favorite_words
                                        .get_index_of(
                                            self.words_all.get_index(*idx as usize).unwrap(),
                                        )
                                        .unwrap_or(0);
                                    let is_favorite = self.favorite_words.contains(word);
                                    show_word(
                                        word,
                                        *idx as usize,
                                        favorite_idx,
                                        is_favorite,
                                        self.style.p,
                                        self.words_checked.contains(idx),
                                    )
                                }))
                                .spacing(4)
                                .padding(4)
                            ),
                        ]
                        .padding(8)
                        .spacing(4)
                        .into(),
                        PaneType::FavoriteFilters => {
                            let filters = self.filter_favorite_order.iter().filter_map(|f| {
                                let cfg = self.filters.get(f).unwrap();
                                if cfg.favorite {
                                    Some(
                                        row![
                                            show_filter((f, cfg), self.style.p),
                                            space::horizontal().width(4.0),
                                            column![
                                                button(text("↑").size(self.style.p / 4 * 3))
                                                    .style(button::text)
                                                    .padding(-2.0)
                                                    .on_press(Message::Update(
                                                        Update::FavoriteFilterUp(*f)
                                                    )),
                                                button(text("↓").size(self.style.p / 4 * 3))
                                                    .style(button::text)
                                                    .padding(-2.0)
                                                    .on_press(Message::Update(
                                                        Update::FavoriteFilterDown(*f)
                                                    )),
                                            ]
                                            .align_x(Center),
                                            space::horizontal().width(8.0),
                                        ]
                                        .align_y(Center)
                                        .into(),
                                    )
                                } else {
                                    None
                                }
                            });
                            scrollable(column(filters).spacing(4).padding(8).align_x(Start)).into()
                        }
                        PaneType::FavoriteWords => column![
                            tooltip(
                                text_input("Search/add favorite", &self.favorite_search)
                                    .size(self.style.small)
                                    .on_input(|query| Message::Update(Update::FavoriteSearch(
                                        query
                                    )))
                                    .on_submit_maybe(if self.favorite_search.is_empty() {
                                        None
                                    } else {
                                        Some(Message::Update(Update::FavoriteSearchAdd))
                                    }),
                                tooltip_text(concat!(
                                    "Filter favorite words with this pattern ",
                                    "or write a new word and press enter to add it."
                                )),
                                tooltip::Position::Top
                            ),
                            scrollable(
                                column(self.favorite_words.iter().enumerate().filter_map(
                                    |(idx, word)| {
                                        if !self.favorite_search.is_empty()
                                            && !word.contains(&self.favorite_search)
                                        {
                                            None
                                        } else {
                                            Some(show_favorite_word(word, idx, self.style.p))
                                        }
                                    }
                                ))
                                .spacing(4)
                                .padding(4)
                            )
                        ]
                        .padding(8)
                        .spacing(4)
                        .into(),
                        #[cfg(feature = "built_in_word_lists")]
                        PaneType::BuiltInWordLists => {
                            let lists =
                                self.built_in_word_lists
                                    .iter()
                                    .enumerate()
                                    .map(|(i, file)| {
                                        row![
                                            checkbox(file.selected)
                                                .on_toggle(move |_| {
                                                    Message::Update(
                                                        Update::ToggleBuiltInWordListChecked(i),
                                                    )
                                                })
                                                .size(self.style.p),
                                            button(text("Load").size(self.style.small)).on_press(
                                                Message::Init(Init::LoadBuiltInWordList(i))
                                            ),
                                            text(file.name).size(self.style.p),
                                            space::horizontal(),
                                        ]
                                        .align_y(Center)
                                        .spacing(8)
                                        .into()
                                    });
                            column![
                                row![
                                    button(text("Load Selected").size(self.style.small)).on_press(
                                        Message::Init(Init::LoadSelectedBuiltInWordLists)
                                    ),
                                    button(text("Select All").size(self.style.small))
                                        .on_press(Message::Set(Set::BuiltInWordListSelectAll)),
                                    button(text("Unselect All").size(self.style.small))
                                        .on_press(Message::Set(Set::BuiltInWordListUnselectAll)),
                                ]
                                .padding(8)
                                .spacing(4),
                                scrollable(column(lists).padding(8).spacing(4)),
                            ]
                            .spacing(4)
                            .into()
                        }
                    };
                    pane_grid::Content::new(content)
                        .title_bar(bar)
                        .style(|theme| container::Style {
                            border: iced::Border {
                                color: theme.palette().background,
                                width: 2.0,
                                radius: 12.into(),
                            },
                            ..Default::default()
                        })
                })
                .on_drag(|drag| Message::IcedUpadte(IcedUpadte::PaneDragged(drag)))
                .on_resize(8, |resize| {
                    Message::IcedUpadte(IcedUpadte::PaneResized(resize))
                })
                .spacing(8);

                column![quick_actions, pane, status_bar]
                    .spacing(8)
                    .width(FillPortion(8))
                    .into()
            }
        };

        row![
            // space().width(FillPortion(2)),
            mouse_area(content)
                // custom cursor doesn't feel right
                // .interaction(mouse::Interaction::Grab)
                .on_press(Message::IcedUpadte(IcedUpadte::WindowDragPressed)),
            // space().width(FillPortion(2))
        ]
        .align_y(Center)
        .padding(8)
        .into()
    }
}

fn tooltip_text<'a>(
    content: impl Into<Element<'a, Message>>,
) -> iced::widget::Container<'a, Message> {
    container(content).style(container::rounded_box).padding(8)
}
