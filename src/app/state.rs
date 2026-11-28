use std::{
    fs::read_to_string,
    path::PathBuf,
    sync::{Arc, atomic::AtomicBool},
};

use crate::{
    app::config::{BuiltInWordFile, FilterConfig, InfoStrings, PaneType, StyleConfig, ViewState},
    data::filter::Filter,
    message::{IcedUpadte, Init, Message, Prompt, Update},
};
use compact_str::{CompactString, ToCompactString};
use iced::{
    Event, Subscription, Theme,
    advanced::graphics::text::cosmic_text::fallback::MonospaceFallbackInfo,
    color, event,
    keyboard::{self, key::Named},
    theme::Style,
    widget::pane_grid::{self},
    window,
};
use indexmap::{IndexMap, IndexSet};
use rustc_hash::FxBuildHasher;
use strum::IntoEnumIterator;

pub struct App {
    pub style: StyleConfig,
    pub view_state: ViewState,
    pub panes: pane_grid::State<PaneType>,

    pub filters: IndexMap<Filter, FilterConfig, FxBuildHasher>,
    pub filter_all_order: Vec<Filter>,
    pub filter_favorite_order: Vec<Filter>,
    pub words_all: IndexSet<CompactString, ahash::RandomState>,
    /// Sorting by these as a key will yield an alphabetically sorted array.
    pub words_all_alphabetic_ranks: Vec<u32>,
    pub favorite_words: IndexSet<CompactString, FxBuildHasher>,
    pub words_checked: ahash::HashSet<u32>,
    pub words_matching: Vec<u32>,
    /// Indexes from words_all.
    /// Every element here is guaranteed to be a valid word in words_all.
    pub words_visible: Vec<u32>,
    pub info_strings: InfoStrings,
    pub favorite_search: String,
    pub matching_search: String,
    pub skip_shuffle: Arc<AtomicBool>,
    pub built_in_word_lists: Vec<BuiltInWordFile>,
}

impl App {
    pub fn title(&self) -> String {
        "Wordfind".to_string()
    }

    pub fn theme(&self) -> Theme {
        Theme::Dracula
    }

    #[allow(clippy::collapsible_match)]
    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            event::listen_with(|event, _status, _window_id| match event {
                Event::Window(event) => match event {
                    // this doesn't work on Wayland so it's kinda pointless lol.
                    window::Event::FileDropped(path_buf) => Some(Message::Init(Init::WordList {
                        paths: vec![path_buf],
                    })),
                    _ => None,
                },
                Event::Keyboard(event) => match event {
                    keyboard::Event::KeyPressed {
                        key,
                        modified_key: _,
                        physical_key: _,
                        location: _,
                        modifiers,
                        text: _,
                        repeat: _,
                    } => match key {
                        keyboard::Key::Named(named) => match named {
                            Named::Tab if modifiers.shift() => {
                                Some(Message::IcedUpadte(IcedUpadte::FocusLast))
                            }
                            Named::Tab => Some(Message::IcedUpadte(IcedUpadte::FocusNext)),
                            _ => None,
                        },
                        keyboard::Key::Character(c) => match c.as_str() {
                            "r" if modifiers.control() => {
                                Some(Message::Update(Update::SortVisible))
                            }
                            "q" if modifiers.control() => {
                                Some(Message::Prompt(Prompt::CloseEventLatest))
                            }
                            _ => None,
                        },
                        keyboard::Key::Unidentified => None,
                    },
                    keyboard::Event::KeyReleased {
                        key: _,
                        modified_key: _,
                        physical_key: _,
                        location: _,
                        modifiers: _,
                    } => None,
                    keyboard::Event::ModifiersChanged(_modifiers) => None,
                },
                _ => None,
            }),
            window::close_requests().map(|id| Message::Prompt(Prompt::CloseEvent(id))),
        ])
    }

    pub fn style(&self, theme: &Theme) -> Style {
        Style {
            #[cfg(windows)]
            background_color: color!(0x202020, 1.0),
            #[cfg(not(windows))]
            background_color: color!(0, 0, 0, 0.83),
            text_color: theme.palette().text,
        }
    }

    /// Whether this pane is visible.
    pub fn pane_visible(&self, pane: PaneType) -> bool {
        self.panes.panes.values().any(|p| *p == pane)
    }
}

impl Default for App {
    fn default() -> Self {
        let mut filters = IndexMap::with_hasher(FxBuildHasher);
        filters.extend(Filter::iter().map(|filter| {
            (
                filter,
                FilterConfig {
                    enabled: matches!(
                        filter,
                        Filter::SortBy
                            | Filter::Candidates
                            | Filter::StartsWith
                            | Filter::EndsWith
                            | Filter::RegEx
                    ),
                    favorite: matches!(
                        filter,
                        Filter::StartsWith | Filter::EndsWith | Filter::RegEx
                    ),
                    filter,
                    data: filter.default_data(),
                    buffer1: String::default(),
                    buffer2: String::default(),
                },
            )
        }));
        let filter_favorite_order = filters
            .iter()
            .filter_map(|(f, cfg)| if cfg.favorite { Some(f) } else { None })
            .copied()
            .collect();

        let filter_all_order = filters.keys().copied().collect();

        let (mut state, pane1) = pane_grid::State::new(PaneType::FavoriteFilters);
        let (pane2, _) = state
            .split(pane_grid::Axis::Horizontal, pane1, PaneType::MatchingWords)
            .unwrap();
        let (_pane3, _) = state
            .split(pane_grid::Axis::Vertical, pane1, PaneType::AllFilters)
            .unwrap();
        let (_pane4, _) = state
            .split(pane_grid::Axis::Vertical, pane2, PaneType::FavoriteWords)
            .unwrap();

        #[cfg(feature = "built_in_word_lists")]
        let mut built_in_word_lists = vec![
            (
                "google-10000-english",
                include_str!("../../assets/google-10000-english.txt"),
            ),
            (
                "google-10000-english-usa",
                include_str!("../../assets/google-10000-english-usa.txt"),
            ),
            (
                "google-10000-english-no-swears",
                include_str!("../../assets/google-10000-english-no-swears.txt"),
            ),
            (
                "google-10000-english-usa-no-swears",
                include_str!("../../assets/google-10000-english-usa-no-swears.txt"),
            ),
            (
                "google-10000-english-usa-no-swears-long",
                include_str!("../../assets/google-10000-english-usa-no-swears-long.txt"),
            ),
            (
                "google-10000-english-usa-no-swears-short",
                include_str!("../../assets/google-10000-english-usa-no-swears-short.txt"),
            ),
            (
                "google-10000-english-usa-no-swears-medium",
                include_str!("../../assets/google-10000-english-usa-no-swears-medium.txt"),
            ),
            ("usa", include_str!("../../assets/all/usa.txt")),
            ("words", include_str!("../../assets/all/words.txt")),
            ("engmix", include_str!("../../assets/all/engmix.txt")),
            ("english2", include_str!("../../assets/all/english2.txt")),
            ("english3", include_str!("../../assets/all/english3.txt")),
            ("ukenglish", include_str!("../../assets/all/ukenglish.txt")),
            (
                "all_wiktionary",
                include_str!("../../assets/all/all_wiktionary.txt"),
            ),
        ];
        #[cfg(not(feature = "built_in_word_lists"))]
        let mut built_in_word_lists = Vec::new();
        // Might want to change this to compile time, but idk
        built_in_word_lists.sort_unstable_by_key(|(name, _)| *name);
        let built_in_word_lists = built_in_word_lists
            .into_iter()
            .map(|(name, contents)| BuiltInWordFile {
                name,
                contents,
                selected: false,
            })
            .collect();

        Self {
            style: StyleConfig::default(),
            view_state: ViewState::default(),
            panes: state,
            filters,
            words_all: IndexSet::default(),
            favorite_words: IndexSet::from_iter(
                read_to_string(
                    std::env::var("HOME").unwrap_or_default()
                        + "/.config/wordfind/favorite_words.txt",
                )
                .unwrap_or_default()
                .lines()
                .map(|s| s.to_compact_string()),
            ),
            words_visible: Vec::new(),
            words_matching: Vec::new(),
            words_all_alphabetic_ranks: Vec::new(),
            info_strings: InfoStrings::default(),
            filter_all_order,
            filter_favorite_order,
            favorite_search: String::new(),
            matching_search: String::new(),
            words_checked: ahash::HashSet::default(),
            skip_shuffle: Arc::new(false.into()),
            built_in_word_lists,
        }

        // if let Err(e) = s.load_files(&[
        //     "/home/luuppi/Documents/coding/projects/autocomplete/word_files/all/words.txt",
        // ]) {
        //     println!("Error loading initial words: {e}");
        // }
    }
}
