use crate::{
    app::state::App,
    data::filter::{Filter, FilterData},
};
use fancy_regex::Regex;
use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};
use iced::Color;
use strum::{AsRefStr, EnumString};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StyleConfig {
    pub h1: u32,
    pub h2: u32,
    pub h3: u32,
    pub h4: u32,
    pub h5: u32,
    pub h6: u32,
    pub p: u32,
    pub small: u32,
    pub text_color: Color,
}

impl Default for StyleConfig {
    fn default() -> Self {
        Self {
            h1: 76,
            h2: 60,
            h3: 44,
            h4: 36,
            h5: 32,
            h6: 28,
            p: 24,
            small: 16,
            text_color: Color::default(),
        }
    }
}

#[derive(Debug, Clone, PartialOrd, PartialEq, Default)]
pub struct InfoStrings {
    pub copy_feedback: String,
    pub file_load_feedback: String,
    pub event_details: String,
}

#[derive(Debug, Copy, Clone, PartialOrd, PartialEq, Default)]
pub enum ViewState {
    #[default]
    Main,
}

#[derive(Debug, Copy, Clone, PartialOrd, PartialEq, AsRefStr, EnumString)]
pub enum PaneType {
    AllFilters,
    FavoriteFilters,
    MatchingWords,
    FavoriteWords,
    #[cfg(feature = "built_in_word_lists")]
    BuiltInWordLists,
}

type StatelessMatcher = Box<dyn Fn(&str) -> bool + Send + Sync>;
type StatefulMatcher = Box<dyn Fn(&App, &str) -> bool + Send + Sync>;

#[derive(AsRefStr)]
pub enum Matcher {
    Stateless(StatelessMatcher),
    Stateful(StatefulMatcher),
}

#[derive(Debug, Clone, PartialEq)]
pub struct FilterConfig {
    pub enabled: bool,
    pub favorite: bool,
    pub filter: Filter,
    pub data: FilterData,
    /// Random buffer for possibly some random stuff.
    pub buffer1: String,
    pub buffer2: String,
}

impl FilterConfig {
    pub fn get_func(&self) -> Option<Matcher> {
        let enabled = self.enabled;
        if !enabled {
            return None;
        }

        Some(Matcher::Stateless(match &self.data {
            FilterData::None => match self.filter {
                Filter::OnlyAlphabetic => Box::new(|word| word.chars().all(|c| c.is_alphabetic())),
                Filter::OnlyLowercase => Box::new(|word| word.chars().all(|c| c.is_lowercase())),
                Filter::FirstUppercase => Box::new(|word| {
                    word.chars()
                        .next()
                        .map(|c| c.is_uppercase())
                        .unwrap_or(false)
                }),
                Filter::OnlyVowels => Box::new(|word| {
                    word.chars().all(|c| {
                        matches!(
                            c.to_ascii_lowercase(),
                            'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'w'
                        )
                    })
                }),
                Filter::OnlyConsonants => Box::new(|word| {
                    word.chars().all(|c| {
                        c.is_alphabetic()
                            && !matches!(
                                c.to_ascii_lowercase(),
                                'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'w'
                            )
                    })
                }),
                Filter::IsChecked => {
                    return Some(Matcher::Stateful(Box::new(|app, word| {
                        app.words_checked
                            .contains(&(app.words_all.get_index_of(word).unwrap() as u32))
                    })));
                }
                Filter::IsUnchecked => {
                    return Some(Matcher::Stateful(Box::new(|app, word| {
                        !app.words_checked
                            .contains(&(app.words_all.get_index_of(word).unwrap() as u32))
                    })));
                }
                Filter::NoRepeatingCharacters => {
                    return Some(Matcher::Stateless(Box::new(|word| {
                        // this could be faster
                        // but O(n*n) is fine for a quick add
                        for char in word.chars() {
                            let mut matches = 0;
                            for char2 in word.chars() {
                                if char == char2 {
                                    matches += 1;
                                    if matches > 1 {
                                        return false;
                                    }
                                }
                            }
                        }
                        true
                    })))
                }
                _f => return None,
            },
            FilterData::String(string) => {
                let pats: Vec<String> = string
                    .split(',')
                    .filter_map(|pat| {
                        if pat.is_empty() {
                            None
                        } else {
                            Some(pat.to_string())
                        }
                    })
                    .collect();

                if pats.is_empty() {
                    return None;
                }

                match self.filter {
                    Filter::RegEx => {
                        if let Ok(re) = Regex::new(string) {
                            Box::new(move |pat| re.is_match(pat).unwrap_or(false))
                        } else {
                            return None;
                        }
                    }
                    Filter::FuzzyMatch => {
                        let matcher = SkimMatcherV2::default();
                        let pat = string.clone();
                        Box::new(move |choice| matcher.fuzzy_match(choice, &pat).is_some())
                    }
                    Filter::StartsWith => {
                        Box::new(move |choice| pats.iter().any(|pat| choice.starts_with(pat)))
                    }
                    Filter::EndsWith => {
                        Box::new(move |choice| pats.iter().any(|pat| choice.ends_with(pat)))
                    }
                    Filter::NotStartsWith => {
                        Box::new(move |choice| pats.iter().any(|pat| !choice.starts_with(pat)))
                    }
                    Filter::NotEndsWith => {
                        Box::new(move |choice| pats.iter().any(|pat| !choice.ends_with(pat)))
                    }
                    Filter::Contains => {
                        Box::new(move |choice| pats.iter().all(|pat| choice.contains(pat)))
                    }
                    Filter::NotContains => {
                        if pats.is_empty() {
                            return None;
                        }
                        Box::new(move |choice| pats.iter().all(|pat| !choice.contains(pat)))
                    }
                    f => unreachable!("{} is unreachable", f.as_ref()),
                }
            }
            FilterData::Number(_number) => match self.filter {
                Filter::Candidates => return None,
                f => unreachable!("{} is unreachable", f.as_ref()),
            },
            FilterData::Range(range) => {
                let range = *range;
                match self.filter {
                    Filter::Length => Box::new(move |word| {
                        range
                            .current
                            .get_range()
                            .contains(&(word.chars().count() as i64))
                    }),
                    f => unreachable!("{} is unreachable", f.as_ref()),
                }
            }
            FilterData::SortBy(_sort_by) => match self.filter {
                Filter::SortBy => return None,
                f => unreachable!("{} is unreachable", f.as_ref()),
            },
        }))
    }
}

pub struct BuiltInWordFile {
    pub name: &'static str,
    pub contents: &'static str,

    pub selected: bool,
}
