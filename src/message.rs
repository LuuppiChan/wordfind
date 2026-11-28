use std::path::PathBuf;

use compact_str::CompactString;
use iced::{widget::pane_grid, window::Id};
use strum::AsRefStr;

use crate::{
    app::config::PaneType,
    data::filter::{Filter, PureRange, SortBy},
};

#[derive(Debug, Clone, AsRefStr)]
pub enum Message {
    #[allow(dead_code)]
    NoOp,
    Init(Init),
    Set(Set),
    Update(Update),
    IcedUpadte(IcedUpadte),
    Destroy(Destroy),
    Prompt(Prompt),
}

/// Act of starting something.
#[derive(Debug, Clone, PartialOrd, PartialEq, AsRefStr)]
pub enum Init {
    // and this resizes lengths correctly.
    WordList { paths: Vec<PathBuf> },
    ExtendWords { words: Vec<CompactString> },
    LoadBuiltInWordList(usize),
    LoadSelectedBuiltInWordLists,
    App,
}

/// Act of setting some value.
#[derive(Debug, Clone, PartialOrd, PartialEq, AsRefStr)]
pub enum Set {
    CopyWord(usize),
    CopyFavorite(usize),
    CopyFeedback(String),
    FileLoadFeedback(String),
    EventDetails(String),
    PaneToggleVisible(PaneType),
    WordRanges,
    WordHidden(u32),
    WordVisible(u32),
    WordCheckToggle(u32),
    WordCheckAll,
    WordUncheckAll,
    BuiltInWordListSelectAll,
    BuiltInWordListUnselectAll,
}

/// Act of updating some value.
#[derive(Debug, Clone, AsRefStr)]
pub enum Update {
    FilterNumber(i64, Filter),
    FilterRange(PureRange, Filter),
    FilterString(Filter, String),
    FilterSortBy(Filter, SortBy),
    FilterEnabled(Filter, bool),
    FilterBuffer {
        filter: Filter,
        new_buffer1: Option<String>,
        new_buffer2: Option<String>,
        and_then: Option<Box<Message>>,
    },
    WordListAdd {
        word: String,
    },
    WordListRemoveWord {
        word: String,
    },
    WordListRemoveIndex {
        idx: usize,
    },
    WordListEditWord {
        idx: usize,
        edited: String,
    },
    FavoriteAddWord {
        word: String,
    },
    FavoriteAddIndex {
        idx: usize,
    },
    FavoriteRemoveWord {
        word: String,
    },
    /// Removes a favourite word based on the given index that points to a word at all_words.
    FavoriteRemoveIndex {
        idx: usize,
    },
    FavoriteEditWord {
        idx: usize,
        edited: String,
    },
    FavoriteSearch(String),
    FavoriteSearchAdd,
    FavoriteFilterUp(Filter),
    FavoriteFilterDown(Filter),
    MatchingSearch(String),
    MatchingSearchAdd,
    CacheAllWords,
    MatchingWords,
    SortVisible,
    PopulateVisible,
    ToggleFavoriteFilter(Filter),
    ToggleBuiltInWordListChecked(usize)
}

#[derive(Debug, Clone, AsRefStr)]
pub enum IcedUpadte {
    PaneDragged(pane_grid::DragEvent),
    PaneResized(pane_grid::ResizeEvent),
    FocusNext,
    FocusLast,
    WindowDragPressed,
}

/// Act of destroying something.
#[derive(Debug, Clone, PartialOrd, PartialEq, AsRefStr)]
pub enum Destroy {
    /// Destroy copy feedback if the hash of the string is same.
    CopyFeedback(u64),
    /// Destroys the feedback no matter the hash.
    CopyFeedbackForce,
    FileLoadFeedback(u64),
    FileLoadFeedbackForce,
    EventDetails(u64),
    EventDetailsForce,
    WordList,
}

/// Act of prompting something from the user.
#[derive(Debug, Clone, PartialOrd, PartialEq, AsRefStr)]
pub enum Prompt {
    WordFile,
    CloseEvent(Id),
    CloseEventLatest,
}
