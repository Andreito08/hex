//! Italian (it) interface strings; not yet reviewed line by line. Kept in
//! parts so each file stays under the source cap.

use std::collections::HashMap;
use std::sync::OnceLock;

mod languages;
mod part1;
mod part2;
mod part3;
mod part4;

const PARTS: &[&[(&str, &str)]] = &[
    part1::TRANSLATIONS,
    part2::TRANSLATIONS,
    part3::TRANSLATIONS,
    part4::TRANSLATIONS,
];

/// The Italian strings by their English source.
pub(super) fn table() -> &'static HashMap<&'static str, &'static str> {
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| PARTS.concat().into_iter().collect())
}

#[cfg(test)]
pub(super) fn entries() -> impl Iterator<Item = (&'static str, &'static str)> {
    PARTS.concat().into_iter()
}

/// The Italian name of a dictation language.
pub(super) fn language_name(english: &str) -> Option<&'static str> {
    languages::NAMES
        .iter()
        .find_map(|(name, italian)| (*name == english).then_some(*italian))
}
