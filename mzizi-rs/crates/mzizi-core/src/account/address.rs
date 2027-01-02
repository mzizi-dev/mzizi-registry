//! The only part of a person's home or work address that leaves their profile: the area it is in.
//!
//! An app that opens near somebody's home or work asks a map for the area. It never asks with the
//! address, so the map is not told which house it is. `address-areas.ts` has the same rule, and both
//! are held to `address.cases.json`.

use alloc::string::String;
use alloc::vec::Vec;

/// The longest address the Servers API keeps, in UTF-16 units, as a browser counts them.
pub const MAX_ADDRESS: usize = 300;

/// A part of an address without any word that has a number in it.
fn without_numbers(part: &str) -> String {
    let words: Vec<&str> = part
        .split_whitespace()
        .filter(|word| !word.chars().any(char::is_numeric))
        .collect();
    words.join(" ")
}

/// What to ask a map for, best first: the street without its number, then the suburb and town alone.
///
/// Nothing for an address with no comma or line in it, because there is no telling its area from the
/// house.
#[must_use]
pub fn areas_of(address: &str) -> Vec<String> {
    let parts: Vec<&str> = address
        .split([',', '\n'])
        .filter(|part| !part.trim().is_empty())
        .collect();
    if parts.len() < 2 {
        return Vec::new();
    }
    let named: Vec<String> = parts
        .into_iter()
        .map(without_numbers)
        .filter(|part| !part.is_empty())
        .collect();
    let mut areas = Vec::new();
    for from in 0..named.len().min(2) {
        let area = named[from..].join(", ");
        if area.chars().count() > 2 && !areas.contains(&area) {
            areas.push(area);
        }
    }
    areas
}
