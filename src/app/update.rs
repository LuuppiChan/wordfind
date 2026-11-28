use std::{
    collections::HashSet,
    env,
    fs::{self, File},
    hash::BuildHasher,
    io::{BufRead, BufReader, BufWriter, Write},
    mem,
    path::{Path, PathBuf},
    process,
    sync::{
        Arc,
        atomic::{AtomicI64, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

use compact_str::{CompactString, ToCompactString};
use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};
use iced::{
    Task,
    widget::{
        operation::{focus_next, focus_previous},
        pane_grid::{self, DragEvent, ResizeEvent},
    },
    window,
};
use indexmap::set::MutableValues;
use itertools::Itertools;
use rand::{rng, seq::SliceRandom};
use rayon::iter::{
    IndexedParallelIterator, IntoParallelIterator, IntoParallelRefIterator, ParallelIterator,
};
use rfd::AsyncFileDialog;
use rustc_hash::FxBuildHasher;
use tokio::{task::spawn_blocking, time::sleep};

use crate::{
    app::{config::Matcher, state::App},
    data::filter::{Filter, SortBy},
    message::{
        Destroy::{self, WordList},
        IcedUpadte, Init, Message, Prompt, Set, Update,
    },
};

impl App {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::NoOp => Task::none(),
            Message::Init(init) => match init {
                Init::WordList { paths } => {
                    if paths.is_empty() {
                        return Task::none();
                    }
                    let start = Instant::now();
                    self.info_strings.file_load_feedback =
                        format!("Loading {} file(s)...", paths.len());

                    Task::future(spawn_blocking(move || match load_files(paths.as_slice()) {
                        Ok(words) => Task::done(Message::Init(Init::ExtendWords { words })).chain(
                            Task::done(Message::Set(Set::FileLoadFeedback(format!(
                                "Loaded {} file(s) in {:.2?}",
                                paths.len(),
                                start.elapsed()
                            )))),
                        ),
                        Err(e) => Task::done(Message::Set(Set::FileLoadFeedback(format!(
                            "Failed loading files: {e}"
                        )))),
                    }))
                    .then(|res| res.unwrap())
                }
                Init::ExtendWords { words } => {
                    self.words_all.extend(words);

                    Task::done(Message::Update(Update::MatchingWords)).chain(Task::batch([
                        Task::done(Message::Set(Set::WordRanges)),
                        Task::done(Message::Update(Update::CacheAllWords)),
                    ]))
                }
                Init::App => {
                    let path = PathBuf::from(
                        std::env::var("HOME").unwrap_or_default()
                            + "/.config/wordfind/last_words.txt",
                    );
                    if path.exists() {
                        Task::done(Message::Init(Init::WordList { paths: vec![path] }))
                    } else {
                        Task::none()
                    }
                }
                Init::LoadBuiltInWordList(idx) => {
                    if let Some(file) = self.built_in_word_lists.get(idx) {
                        let start = Instant::now();
                        self.info_strings.file_load_feedback = format!("Loading {}...", file.name);
                        let words: Vec<_> = file
                            .contents
                            .lines()
                            .map(|word| word.to_compact_string())
                            .collect();
                        let len = words.len();

                        Task::batch([
                            Task::done(Message::Init(Init::ExtendWords { words })),
                            Task::done(Message::Set(Set::FileLoadFeedback(format!(
                                "Loaded {len} words in {:.2?}",
                                start.elapsed()
                            )))),
                        ])
                    } else {
                        Task::none()
                    }
                }
                Init::LoadSelectedBuiltInWordLists => {
                    let start = Instant::now();
                    self.info_strings.file_load_feedback =
                        "Loading selected built-in word lists...".to_string();
                    let words: Vec<_> = self
                        .built_in_word_lists
                        .iter()
                        .filter(|file| file.selected)
                        .flat_map(|file| file.contents.lines())
                        .map(|word| word.to_compact_string())
                        .collect();
                    let len = words.len();

                    Task::batch([
                        Task::done(Message::Init(Init::ExtendWords { words })),
                        Task::done(Message::Set(Set::FileLoadFeedback(format!(
                            "Loaded {len} words in {:.2?}",
                            start.elapsed()
                        )))),
                    ])
                }
            },
            Message::Set(set) => match set {
                Set::CopyWord(idx) => {
                    let word = self.words_all.get_index(idx).unwrap();
                    iced::clipboard::write(word.to_string()).chain(Task::done(Message::Set(
                        Set::CopyFeedback(format!("Copied '{word}'")),
                    )))
                }
                Set::CopyFavorite(idx) => {
                    let word = self.favorite_words.get_index(idx).unwrap();
                    iced::clipboard::write(word.to_string()).chain(Task::done(Message::Set(
                        Set::CopyFeedback(format!("Copied '{word}'")),
                    )))
                }
                Set::CopyFeedback(feedback) => {
                    let hash = hash_str(&feedback);
                    self.info_strings.copy_feedback = feedback;

                    wait_for(
                        Duration::from_secs(5),
                        Message::Destroy(Destroy::CopyFeedback(hash)),
                    )
                }
                Set::FileLoadFeedback(feedback) => {
                    let hash = hash_str(&feedback);
                    self.info_strings.file_load_feedback = feedback;
                    wait_for(
                        Duration::from_secs(10),
                        Message::Destroy(Destroy::FileLoadFeedback(hash)),
                    )
                }
                Set::PaneToggleVisible(target) => {
                    if self.pane_visible(target) {
                        if let Some((pane, _)) =
                            self.panes.panes.iter().find(|(_k, v)| **v == target)
                        {
                            self.panes.close(*pane);
                        }
                    } else {
                        if let Some(pane) = self.panes.panes.last_entry().map(|entry| *entry.key())
                        {
                            self.panes.split(pane_grid::Axis::Vertical, pane, target);
                        } else {
                            self.panes = pane_grid::State::new(target).0;
                            unreachable!()
                        }
                    }

                    Task::none()
                }
                Set::EventDetails(detail) => {
                    let hash = hash_str(&detail);
                    self.info_strings.event_details = detail;
                    wait_for(
                        Duration::from_secs(5),
                        Message::Destroy(Destroy::EventDetails(hash)),
                    )
                }
                Set::WordRanges => {
                    self.set_word_ranges();
                    Task::none()
                }
                Set::WordHidden(pos) => {
                    self.words_checked.insert(pos);
                    self.skip_shuffle.store(true, Relaxed);
                    Task::done(Message::Update(Update::MatchingWords))
                }
                Set::WordVisible(pos) => {
                    self.words_checked.remove(&pos);
                    self.skip_shuffle.store(true, Relaxed);
                    Task::done(Message::Update(Update::MatchingWords))
                }
                Set::WordCheckAll => {
                    let start = Instant::now();
                    self.words_checked.reserve(self.words_all.len());
                    self.words_checked
                        .extend(self.words_all.iter().enumerate().map(|(i, _)| i as u32));

                    let needs_update = self.filters.get(&Filter::IsChecked).unwrap().enabled
                        || self.filters.get(&Filter::IsUnchecked).unwrap().enabled;

                    let task = if needs_update {
                        self.skip_shuffle.store(true, Relaxed);
                        Task::done(Message::Update(Update::MatchingWords))
                    } else {
                        Task::none()
                    };

                    Task::batch([
                        task,
                        Task::done(Message::Set(Set::EventDetails(format!(
                            "Checked all words in {:.2?}",
                            start.elapsed()
                        )))),
                    ])
                }
                Set::WordUncheckAll => {
                    let start = Instant::now();
                    self.words_checked.clear();
                    self.words_checked.shrink_to_fit();

                    let needs_update = self.filters.get(&Filter::IsChecked).unwrap().enabled
                        || self.filters.get(&Filter::IsUnchecked).unwrap().enabled;

                    let task = if needs_update {
                        self.skip_shuffle.store(true, Relaxed);
                        Task::done(Message::Update(Update::MatchingWords))
                    } else {
                        Task::none()
                    };

                    Task::batch([
                        task,
                        Task::done(Message::Set(Set::EventDetails(format!(
                            "Unchecked all words in {:.2?}",
                            start.elapsed()
                        )))),
                    ])
                }
                Set::WordCheckToggle(pos) => {
                    if self.words_checked.contains(&pos) {
                        self.words_checked.remove(&pos);
                    } else {
                        self.words_checked.insert(pos);
                    }

                    let needs_update = self.filters.get(&Filter::IsChecked).unwrap().enabled
                        || self.filters.get(&Filter::IsUnchecked).unwrap().enabled;

                    if needs_update {
                        self.skip_shuffle.store(true, Relaxed);
                        Task::done(Message::Update(Update::MatchingWords))
                    } else {
                        Task::none()
                    }
                }
                Set::BuiltInWordListSelectAll => {
                    for file in self.built_in_word_lists.iter_mut() {
                        file.selected = true;
                    }
                    Task::none()
                }
                Set::BuiltInWordListUnselectAll => {
                    for file in self.built_in_word_lists.iter_mut() {
                        file.selected = false;
                    }
                    Task::none()
                }
            },
            Message::Update(update) => match update {
                Update::FilterNumber(new_num, filter) => {
                    let mut task = Task::none();
                    self.filters.entry(filter).and_modify(|cfg| {
                        if let Some(value) = cfg.data.try_as_number() {
                            if value.current != new_num {
                                cfg.buffer1 = new_num.to_string();
                            }

                            if filter == Filter::Candidates {
                                task = Task::done(Message::Update(Update::PopulateVisible));
                            } else if cfg.enabled && value.current != new_num {
                                task = Task::done(Message::Update(Update::MatchingWords));
                            }

                            value.current = new_num;
                        }
                    });

                    task
                }
                Update::FilterRange(new_range, filter) => {
                    let mut task = Task::none();
                    self.filters.entry(filter).and_modify(|cfg| {
                        if let Some(value) = cfg.data.try_as_range() {
                            if value.current.min != new_range.min {
                                cfg.buffer1 = new_range.min.to_string();
                            }

                            if value.current.max != new_range.max {
                                cfg.buffer2 = new_range.max.to_string();
                            }

                            if cfg.enabled && value.current != new_range {
                                task = Task::done(Message::Update(Update::MatchingWords))
                            }

                            value.current = new_range;
                        }
                    });

                    task
                }
                Update::FilterString(filter, new_string) => {
                    let mut task = Task::none();
                    self.filters.entry(filter).and_modify(|cfg| {
                        if let Some(value) = cfg.data.try_as_string() {
                            if cfg.enabled && *value != new_string {
                                task = Task::done(Message::Update(Update::MatchingWords))
                            }

                            *value = new_string;
                        }
                    });

                    task
                }
                Update::FilterSortBy(filter, sort_by) => {
                    let mut task = Task::none();
                    self.filters.entry(filter).and_modify(|cfg| {
                        if let Some(value) = cfg.data.try_as_sort_by() {
                            if cfg.enabled && *value != sort_by {
                                task = Task::done(Message::Update(Update::SortVisible))
                            }

                            *value = sort_by;
                        }
                    });

                    task
                }
                Update::FilterEnabled(filter, is_enabled) => {
                    self.filters.entry(filter).and_modify(|cfg| {
                        cfg.enabled = is_enabled;
                    });

                    Task::done(Message::Update(Update::MatchingWords))
                }
                Update::FilterBuffer {
                    filter,
                    new_buffer1,
                    new_buffer2,
                    and_then,
                } => {
                    self.filters.entry(filter).and_modify(|cfg| {
                        if let Some(b1) = new_buffer1 {
                            cfg.buffer1 = b1;
                        }
                        if let Some(b2) = new_buffer2 {
                            cfg.buffer2 = b2;
                        }
                    });
                    match and_then {
                        Some(then) => Task::done(*then),
                        None => Task::none(),
                    }
                }
                Update::WordListAdd { word } => {
                    let start = Instant::now();
                    self.words_all.insert(word.into());
                    self.update_word_all_cache();
                    Task::batch([
                        Task::done(Message::Update(Update::MatchingWords)),
                        Task::done(Message::Set(Set::WordRanges)),
                    ])
                    .then(move |msg| {
                        Task::batch([
                            Task::done(msg),
                            Task::done(Message::Set(Set::EventDetails(format!(
                                "Added a word in {:.2?}",
                                start.elapsed()
                            )))),
                        ])
                    })
                }
                Update::WordListRemoveWord { word } => {
                    let start = Instant::now();
                    self.words_all.shift_remove(word.as_str());
                    self.update_word_all_cache();
                    let feedback = self.update_matching_words();

                    Task::batch([
                        Task::done(Message::Set(Set::WordRanges)),
                        Task::done(Message::Set(Set::EventDetails(feedback))),
                    ])
                    .then(move |msg| {
                        Task::batch([
                            Task::done(msg),
                            Task::done(Message::Set(Set::EventDetails(format!(
                                "Removed '{word}' in {:.2?}",
                                start.elapsed()
                            )))),
                        ])
                    })
                }
                Update::WordListRemoveIndex { idx } => {
                    let start = Instant::now();
                    self.words_all.shift_remove_index(idx);
                    self.update_word_all_cache();
                    // this must be done here or it will update view before matching words task gets
                    // run and possibly crash.
                    let feedback = self.update_matching_words();

                    Task::batch([
                        Task::done(Message::Set(Set::WordRanges)),
                        Task::done(Message::Set(Set::EventDetails(feedback))),
                    ])
                    .then(move |msg| {
                        Task::batch([
                            Task::done(msg),
                            Task::done(Message::Set(Set::EventDetails(format!(
                                "Removed a word in {:.2?}",
                                start.elapsed()
                            )))),
                        ])
                    })
                }
                Update::WordListEditWord { idx, edited } => {
                    if let Some(word) = self.words_all.get_index_mut2(idx) {
                        *word = edited.into();
                    }
                    Task::none()
                }
                Update::FavoriteAddWord { word } => {
                    self.favorite_words.insert(word.into());
                    Task::none()
                }
                Update::FavoriteAddIndex { idx } => {
                    self.favorite_words
                        .insert(self.words_all.get_index(idx).unwrap().clone());
                    Task::none()
                }
                Update::FavoriteRemoveWord { word } => {
                    self.favorite_words.shift_remove(word.as_str());
                    Task::none()
                }
                Update::FavoriteRemoveIndex { idx } => {
                    self.favorite_words.shift_remove_index(idx);
                    Task::none()
                }
                Update::FavoriteEditWord { idx, edited } => {
                    if let Some(word) = self.favorite_words.get_index_mut2(idx) {
                        *word = edited.into();
                    }
                    Task::none()
                }
                Update::FavoriteSearch(query) => {
                    self.favorite_search = query;
                    Task::none()
                }
                Update::FavoriteSearchAdd => Task::done(Message::Update(Update::FavoriteAddWord {
                    word: mem::take(&mut self.favorite_search),
                })),
                Update::FavoriteFilterUp(filter) => {
                    if !self.filter_favorite_order.is_empty()
                        && let Some(pos) = self
                            .filter_favorite_order
                            .iter()
                            .position(|ff| *ff == filter)
                    {
                        let len = self.filter_favorite_order.len();

                        if pos == 0 {
                            // so if we're at the beginning we remove and add to the back.
                            let item = self.filter_favorite_order.remove(0);
                            self.filter_favorite_order.push(item);
                        } else {
                            // else we swap with upper
                            self.filter_favorite_order
                                .swap(pos, pos.wrapping_sub(1).min(len - 1));
                        }
                    }
                    Task::none()
                }
                Update::FavoriteFilterDown(filter) => {
                    if !self.filter_favorite_order.is_empty()
                        && let Some(pos) = self
                            .filter_favorite_order
                            .iter()
                            .position(|ff| *ff == filter)
                    {
                        let len = self.filter_favorite_order.len();
                        if pos == len - 1 {
                            // if we're at the end we pop and insert to the front while shifting all
                            let item = self.filter_favorite_order.remove(len - 1);
                            self.filter_favorite_order.insert(0, item);
                        } else {
                            // else just swap
                            // this target is redundant
                            let target = if pos + 1 >= len { 0 } else { pos + 1 };
                            self.filter_favorite_order.swap(pos, target);
                        }
                    }
                    Task::none()
                }
                Update::MatchingSearch(pat) => {
                    self.matching_search = pat;
                    Task::done(Message::Update(Update::PopulateVisible))
                }
                // this does some heavy work
                Update::MatchingWords => {
                    let feedback = self.update_matching_words();
                    Task::done(Message::Set(Set::EventDetails(feedback)))
                }
                Update::MatchingSearchAdd => Task::done(Message::Update(Update::WordListAdd {
                    word: mem::take(&mut self.matching_search),
                })),
                Update::SortVisible => {
                    let start = Instant::now();
                    self.sort_matching();
                    let len = self.words_matching.len();
                    let elapsed = start.elapsed();
                    Task::done(Message::Set(Set::EventDetails(format!(
                        "Sorted {len} matching words in {elapsed:.2?}"
                    ))))
                }
                Update::PopulateVisible => {
                    let start = Instant::now();
                    self.populate_visible();
                    let len = self.words_matching.len();
                    Task::done(Message::Set(Set::EventDetails(format!(
                        "Populated from {len} words in {:.2?}",
                        start.elapsed()
                    ))))
                }
                Update::ToggleFavoriteFilter(filter) => {
                    let cfg = self.filters.get_mut(&filter).unwrap();
                    cfg.favorite = !cfg.favorite;
                    if cfg.favorite {
                        self.filter_favorite_order.push(filter);
                    } else {
                        self.filter_favorite_order.retain(|f| *f != filter);
                    }
                    Task::none()
                }
                Update::CacheAllWords => {
                    self.update_word_all_cache();
                    Task::none()
                }
                Update::ToggleBuiltInWordListChecked(idx) => {
                    if let Some(file) = self.built_in_word_lists.get_mut(idx) {
                        file.selected = !file.selected;
                    } else {
                        eprintln!(
                            "Invalid built in word list index: '{idx}' word list len: {}",
                            self.built_in_word_lists.len()
                        );
                    }
                    Task::none()
                }
            },
            Message::Destroy(destroy) => match destroy {
                Destroy::CopyFeedback(hash) => {
                    if hash_str(&self.info_strings.copy_feedback) == hash {
                        self.info_strings.copy_feedback.clear();
                    }
                    Task::none()
                }
                Destroy::CopyFeedbackForce => {
                    self.info_strings.copy_feedback.clear();
                    Task::none()
                }
                Destroy::FileLoadFeedback(hash) => {
                    if hash_str(&self.info_strings.file_load_feedback) == hash {
                        self.info_strings.file_load_feedback.clear();
                    }
                    Task::none()
                }
                Destroy::FileLoadFeedbackForce => {
                    self.info_strings.file_load_feedback.clear();
                    Task::none()
                }
                Destroy::WordList => {
                    let len = self.words_all.len();
                    self.clear_words();
                    // I think this is not needed since clear_words clears cache.
                    // Task::done(Message::Update(Update::MatchingWords))
                    self.info_strings.file_load_feedback = format!("Unloaded all words ({len})");
                    let hash = hash_str(&self.info_strings.file_load_feedback);
                    wait_for(
                        Duration::from_secs(10),
                        Message::Destroy(Destroy::FileLoadFeedback(hash)),
                    )
                }
                Destroy::EventDetails(hash) => {
                    if hash_str(&self.info_strings.event_details) == hash {
                        self.info_strings.event_details.clear();
                    }
                    Task::none()
                }
                Destroy::EventDetailsForce => {
                    self.info_strings.event_details.clear();
                    Task::none()
                }
            },
            Message::Prompt(prompt) => match prompt {
                Prompt::WordFile => Task::perform(
                    {
                        let dir = match env::home_dir() {
                            Some(dir) => dir.join("Documents"),
                            None => PathBuf::from("/"),
                        };

                        AsyncFileDialog::new()
                            .add_filter("Text", &["txt", ""])
                            .add_filter("Any", &[""])
                            .set_directory(dir)
                            .pick_files()
                    },
                    |files| {
                        Message::Init(Init::WordList {
                            paths: files
                                .unwrap_or_default()
                                .into_iter()
                                .map(|file| file.path().to_path_buf())
                                .collect(),
                        })
                    },
                ),
                Prompt::CloseEvent(id) => {
                    let dir = env::var("HOME").unwrap_or_default() + "/.config/Luuppi/wordfind";
                    let res = fs::create_dir_all(&dir);
                    if let Err(e) = res {
                        eprintln!("{dir}");
                        eprintln!("{e}");
                    }

                    if !self.favorite_words.is_empty() {
                        let path = PathBuf::from(
                            env::var("HOME").unwrap_or_default()
                                + "/.config/Luuppi/wordfind/favorite_words.txt",
                        );
                        let res = fs::write(path, self.favorite_words.iter().join("\n"));
                        if let Err(e) = res {
                            eprintln!("Error writing favorite words: {e}")
                        }
                    }
                    let path = env::var("HOME").unwrap_or_default()
                        + "/.config/Luuppi/wordfind/last_words.txt";

                    if let Ok(f) = File::create(path) {
                        let mut writer = BufWriter::new(f);
                        let mut bytes = 0;
                        for word in self.words_all.iter() {
                            let b = writer.write(word.as_bytes()).unwrap_or_default();
                            bytes += b;
                            let b = writer.write(b"\n").unwrap_or_default();
                            bytes += b;
                        }
                        writer.flush().unwrap_or_default();
                    }

                    window::close(id)
                }
                Prompt::CloseEventLatest => iced::window::latest().map(|id| match id {
                    Some(id) => Message::Prompt(Prompt::CloseEvent(id)),
                    None => Message::NoOp,
                }),
            },
            Message::IcedUpadte(iced_upadte) => match iced_upadte {
                IcedUpadte::PaneDragged(drag_event) => {
                    match drag_event {
                        DragEvent::Dropped { pane, target } => self.panes.drop(pane, target),
                        DragEvent::Picked { pane: _ } => (),
                        DragEvent::Canceled { pane: _ } => (),
                    }
                    Task::none()
                }
                IcedUpadte::PaneResized(ResizeEvent { split, ratio }) => {
                    self.panes.resize(split, ratio);
                    Task::none()
                }
                IcedUpadte::FocusNext => focus_next(),
                IcedUpadte::FocusLast => focus_previous(),
                IcedUpadte::WindowDragPressed => window::latest().and_then(window::drag),
            },
        }
    }

    fn update_matching_words(&mut self) -> String {
        let start = Instant::now();
        // pre compute all the filters
        let filters: Vec<_> = self
            .filters
            .values()
            .sorted_by_key(|cfg| Filter::SORTED_CHEAP.iter().position(|f| *f == cfg.filter))
            .filter_map(|cfg| cfg.get_func())
            .collect();

        let (old_set, old_order) = if self.skip_shuffle.load(Relaxed) {
            let old_order = mem::take(&mut self.words_matching);
            (old_order.iter().copied().collect::<HashSet<_>>(), old_order)
        } else {
            (HashSet::new(), Vec::new())
        };

        self.words_matching.clear();
        self.words_matching.reserve(self.words_all.len());
        self.words_matching.shrink_to(self.words_all.len());

        // then try to apply them to the words
        let words_all = &self.words_all;
        let all_matching: HashSet<_> = (0..self.words_all.len())
            .into_par_iter()
            .filter_map(|i| {
                let word = words_all.get_index(i).unwrap();
                if filters.iter().all(|filter| match filter {
                    Matcher::Stateless(filter) => filter(word),
                    Matcher::Stateful(filter) => filter(self, word),
                }) {
                    Some(i as u32)
                } else {
                    None
                }
            })
            .collect();

        if self.skip_shuffle.load(Relaxed) {
            self.words_matching = old_order
                .into_iter()
                .filter(|i| all_matching.contains(i))
                .chain(
                    all_matching
                        .iter()
                        .copied()
                        .filter(|i| !old_set.contains(i)),
                )
                .collect();
        } else {
            self.words_matching.extend(all_matching);
        }
        self.words_matching.shrink_to_fit();

        self.sort_matching();

        let len = self.words_matching.len();
        let elapsed = start.elapsed();
        format!("Updated {len} matching words in {elapsed:.2?}")
    }

    fn sort_matching(&mut self) {
        let mut words = mem::take(&mut self.words_matching);

        let sort_by = self
            .filters
            .get(&Filter::SortBy)
            .unwrap()
            .data
            .as_sort_by()
            .unwrap();
        let reverse = self.filters.get(&Filter::SortReverse).unwrap().enabled;

        let idx_to_word = |idx: usize| self.words_all.get_index(idx).unwrap();

        match sort_by {
            SortBy::Alphabetic => {
                words.sort_by_cached_key(|&idx| self.words_all_alphabetic_ranks[idx as usize])
            }
            SortBy::Length => {
                let lengths: Vec<usize> = words
                    .iter()
                    .map(|idx| idx_to_word(*idx as usize).chars().count())
                    .collect();
                let mut indices: Vec<usize> = (0..words.len()).collect();
                indices.sort_unstable_by_key(|&i| lengths[i]);
                let sorted = indices.into_iter().map(|i| words[i]).collect();

                words = sorted;
            }
            SortBy::Random => {
                if !self.skip_shuffle.load(Relaxed) {
                    words.shuffle(&mut rng());
                }
            }
            SortBy::File => words.sort_unstable(),
            SortBy::Fuzzy => {
                let matcher = SkimMatcherV2::default();
                words = words
                    .par_iter()
                    .enumerate()
                    .map(|(i, &idx)| {
                        (
                            i,
                            matcher
                                .fuzzy_match(
                                    self.words_all.get_index(idx as usize).unwrap(),
                                    self.filters
                                        .get(&Filter::FuzzyMatch)
                                        .unwrap()
                                        .data
                                        .as_str()
                                        .unwrap(),
                                )
                                .unwrap_or(i64::MIN),
                        )
                    })
                    .collect::<Vec<_>>()
                    .into_iter()
                    .sorted_unstable_by_key(|(_i, score)| *score)
                    .map(|(i, _score)| i as u32)
                    .collect();

                words.reverse();
            }
            SortBy::None => (),
        }
        if reverse && sort_by != SortBy::Random {
            words.reverse();
        }
        self.skip_shuffle.store(false, Relaxed);
        mem::swap(&mut self.words_matching, &mut words);
        self.populate_visible();
    }

    fn populate_visible(&mut self) {
        let candidates = self
            .filters
            .get(&Filter::Candidates)
            .unwrap()
            .data
            .as_number()
            .unwrap()
            .current as usize;

        self.words_visible.clear();
        self.words_visible.extend(
            self.words_matching
                .par_iter()
                .filter(|&&idx| self.words_all[idx as usize].contains(&self.matching_search))
                .collect::<Vec<_>>()
                .into_iter()
                .take(candidates)
                .copied(),
        );
    }

    /// Clears [`words_all`] and cache.
    pub fn clear_words(&mut self) {
        self.words_all.clear();
        self.words_all.shrink_to_fit();
        self.words_all_alphabetic_ranks.clear();
        self.words_all_alphabetic_ranks.shrink_to_fit();
        self.words_matching.clear();
        self.words_matching.shrink_to_fit();
        self.words_visible.clear();
        self.words_visible.shrink_to_fit();
        self.words_checked.clear();
    }

    fn update_word_all_cache(&mut self) {
        let mut indices: Vec<_> = (0..self.words_all.len() as u32).collect();
        indices.sort_unstable_by_key(|idx| self.words_all.get_index(*idx as usize).unwrap());

        self.words_all_alphabetic_ranks = vec![0; self.words_all.len()];
        for (rank, &idx) in indices.iter().enumerate() {
            self.words_all_alphabetic_ranks[idx as usize] = rank as u32;
        }
        self.words_all_alphabetic_ranks.shrink_to_fit();
    }

    /// Updates max character ranges
    fn set_word_ranges(&mut self) {
        let mut set_new_range = |range| {
            let cfg = self.filters.get_mut(&Filter::Length).unwrap();
            let data = cfg.data.try_as_range().unwrap();
            data.full = range;
            data.current = range;
        };

        if self.words_all.is_empty() {
            set_new_range((0, 0).into());
            return;
        }

        let min = Arc::new(AtomicI64::new(i64::MAX));
        let max = Arc::new(AtomicI64::new(i64::MIN));
        let minc = min.clone();
        let maxc = max.clone();
        self.words_all.par_iter().for_each(move |word| {
            minc.fetch_min(word.len() as i64, Relaxed);
            maxc.fetch_max(word.len() as i64, Relaxed);
        });

        set_new_range((min.load(Relaxed), max.load(Relaxed)).into());
    }
}

/// Loads words from the specified files.
pub fn load_files<T>(paths: &[T]) -> anyhow::Result<Vec<CompactString>>
where
    T: AsRef<Path> + Sync,
{
    paths
        .par_iter()
        .map(words_from_file)
        .collect::<anyhow::Result<Vec<_>>>()
        .map(|chunks| chunks.into_iter().flatten().collect())
}

fn words_from_file<T>(path: T) -> anyhow::Result<Vec<CompactString>>
where
    T: AsRef<Path>,
{
    let file = File::open(path)?;
    let mut words = Vec::new();

    let reader = BufReader::new(file);
    for line in reader.lines() {
        let line = line?;
        words.push(line.into());
    }

    Ok(words)
}

/// Complete this message after given duration.
fn wait_for(dur: Duration, msg: Message) -> Task<Message> {
    Task::perform(sleep(dur), |_| msg)
}

/// Simple copy to clipboard.
#[deprecated = "Use iced clipboard"]
fn clipboard_copy(word: &str) -> anyhow::Result<()> {
    process::Command::new("wl-copy").arg(word).spawn()?.wait()?;
    Ok(())
}

/// Simple hash for strings to prevent most collisions.
fn hash_str(str: &str) -> u64 {
    FxBuildHasher.hash_one(str)
}
