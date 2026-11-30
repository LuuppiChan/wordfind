#![allow(dead_code)]

use std::{fmt::Display, ops::RangeInclusive};

use strum::{AsRefStr, EnumIter, EnumString, VariantArray, VariantNames};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Default, Copy)]
pub struct Range {
    pub full: PureRange,
    pub current: PureRange,
}

impl Range {
    pub fn new(full: PureRange, current: PureRange) -> Self {
        Self { full, current }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Default, Copy)]
pub struct PureRange {
    pub min: i64,
    pub max: i64,
}

impl PureRange {
    pub fn new(min: i64, max: i64) -> Self {
        Self { min, max }
    }

    pub fn get_range(&self) -> RangeInclusive<i64> {
        self.min..=self.max
    }
}

impl From<(i64, i64)> for PureRange {
    fn from(value: (i64, i64)) -> Self {
        Self {
            min: value.0,
            max: value.1,
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Default, Copy)]
pub struct Number {
    pub current: i64,
    pub range: PureRange,
}

impl Number {
    pub fn new(current: i64, range: PureRange) -> Self {
        Self { range, current }
    }
}

impl From<(i64, (i64, i64))> for Number {
    fn from(value: (i64, (i64, i64))) -> Self {
        Self {
            range: value.1.into(),
            current: value.0,
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, AsRefStr, EnumString, EnumIter, Default)]
pub enum FilterData {
    #[default]
    None,
    String(String),
    Number(Number),
    Range(Range),
    SortBy(SortBy),
}

impl FilterData {
    pub fn try_as_number(&mut self) -> Option<&mut Number> {
        if let Self::Number(number) = self {
            Some(number)
        } else {
            None
        }
    }

    pub fn try_as_string(&mut self) -> Option<&mut String> {
        if let Self::String(string) = self {
            Some(string)
        } else {
            None
        }
    }

    pub fn try_as_range(&mut self) -> Option<&mut Range> {
        if let Self::Range(range) = self {
            Some(range)
        } else {
            None
        }
    }

    pub fn try_as_sort_by(&mut self) -> Option<&mut SortBy> {
        if let Self::SortBy(sort_by) = self {
            Some(sort_by)
        } else {
            None
        }
    }

    pub fn as_number(&self) -> Option<Number> {
        if let Self::Number(number) = self {
            Some(*number)
        } else {
            None
        }
    }

    pub fn as_string(&self) -> Option<String> {
        if let Self::String(string) = self {
            Some(string.clone())
        } else {
            None
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        if let Self::String(string) = self {
            Some(string.as_str())
        } else {
            None
        }
    }

    pub fn as_range(&self) -> Option<Range> {
        if let Self::Range(range) = self {
            Some(*range)
        } else {
            None
        }
    }

    pub fn as_sort_by(&self) -> Option<SortBy> {
        if let Self::SortBy(sort_by) = self {
            Some(*sort_by)
        } else {
            None
        }
    }
}

#[derive(
    Debug, PartialEq, Eq, PartialOrd, Ord, Clone, AsRefStr, EnumString, EnumIter, Copy, Hash,
)]
pub enum Filter {
    #[strum(serialize = "RegEx")]
    RegEx,
    #[strum(serialize = "Fuzzy match")]
    FuzzyMatch,
    #[strum(serialize = "Starts with")]
    StartsWith,
    #[strum(serialize = "Ends with")]
    EndsWith,
    #[strum(serialize = "Doesn't start with")]
    NotStartsWith,
    #[strum(serialize = "Doesn't end with")]
    NotEndsWith,
    #[strum(serialize = "Contains")]
    Contains,
    #[strum(serialize = "Doesn't contain")]
    NotContains,
    #[strum(serialize = "Sort by")]
    SortBy,
    #[strum(serialize = "Sort reverse")]
    SortReverse,
    #[strum(serialize = "Length")]
    Length,
    #[strum(serialize = "Candidates")]
    Candidates,
    #[strum(serialize = "Is checked")]
    IsChecked,
    #[strum(serialize = "Is unchecked")]
    IsUnchecked,
    #[strum(serialize = "Only alphabetic")]
    OnlyAlphabetic,
    #[strum(serialize = "Only lowercase")]
    OnlyLowercase,
    #[strum(serialize = "No repeating characters")]
    NoRepeatingCharacters,
    #[strum(serialize = "First uppercase")]
    FirstUppercase,
    #[strum(serialize = "Only vowels")]
    OnlyVowels,
    #[strum(serialize = "Only consonants")]
    OnlyConsonants,
}

impl Filter {
    pub const SORTED_CHEAP: [Self; 20] = [
        Self::FirstUppercase,
        Self::Length,
        Self::IsChecked,
        Self::IsUnchecked,
        Self::StartsWith,
        Self::NotStartsWith,
        Self::EndsWith,
        Self::NotEndsWith,
        Self::OnlyVowels,
        Self::OnlyLowercase,
        Self::OnlyConsonants,
        Self::OnlyAlphabetic,
        Self::NoRepeatingCharacters,
        Self::Contains,
        Self::NotContains,
        Self::FuzzyMatch,
        Self::RegEx,
        Self::Candidates,
        Self::SortBy,
        Self::SortReverse,
    ];

    pub fn default_data(&self) -> FilterData {
        match self {
            Filter::RegEx
            | Filter::StartsWith
            | Filter::EndsWith
            | Filter::NotStartsWith
            | Filter::NotEndsWith
            | Filter::Contains
            | Filter::NotContains
            | Self::FuzzyMatch => FilterData::String(Default::default()),
            Filter::SortBy => FilterData::SortBy(Default::default()),
            Filter::Length => FilterData::Range(Range {
                full: (0, 100).into(),
                current: (0, 100).into(),
            }),
            Filter::Candidates => FilterData::Number(Number {
                range: (5, 1000).into(),
                current: 100,
            }),
            Filter::OnlyAlphabetic
            | Filter::OnlyLowercase
            | Filter::FirstUppercase
            | Filter::OnlyVowels
            | Filter::OnlyConsonants
            | Filter::IsChecked
            | Filter::IsUnchecked
            | Filter::SortReverse
            | Filter::NoRepeatingCharacters => Default::default(),
        }
    }
}

#[derive(
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Clone,
    AsRefStr,
    EnumString,
    EnumIter,
    Default,
    Copy,
    VariantArray,
    VariantNames,
)]
pub enum SortBy {
    Alphabetic,
    Length,
    #[default]
    Random,
    File,
    None,
    Fuzzy,
}

impl Display for SortBy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_ref())
    }
}
