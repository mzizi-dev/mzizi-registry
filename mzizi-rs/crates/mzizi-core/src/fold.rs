//! Text as it is compared and not as it is shown: no accents, no capitals, and white space as a browser
//! counts it. The TypeScript builds ask the browser for this (`normalize("NFD")`, `\s`); here it is two
//! short tables, because Unicode's own are larger than every part together.
//!
//! The tables hold the Latin letters that are a plain letter with a mark, which covers Yoruba, Shona,
//! Swahili, Portuguese, French and Vietnamese. What is not in them (`ø`, `ŋ`, Greek) is only made small.

#[cfg(feature = "navigation")]
use alloc::string::String;

/// `À` to `ɏ`. A full stop marks a letter that is not a plain one with a mark.
#[cfg(feature = "navigation")]
const LATIN: &[u8; 400] = b"\
    aaaaaa.ceeeeiiii.nooooo..uuuuy..aaaaaa.ceeeeiiii.nooooo..uuuuy.y\
    aaaaaaccccccccdd..eeeeeeeeeegggggggghh..iiiiiiiii...jjkk.llllll.\
    ...nnnnnn...oooooo..rrrrrrsssssssstttt..uuuuuuuuuuuuwwyyyzzzzzz.\
    ................................oo.............uu...............\
    .............aaiioouuuuuuuuuu.aaaa....ggkkoooo..j...gg..nnaa....\
    aaaaeeeeiiiioooorrrruuuusstt..hh......aaeeooooooooyy............\
    ................";

/// `Ḁ` to `ỿ`.
#[cfg(feature = "navigation")]
const LATIN_MORE: &[u8; 256] = b"\
    aabbbbbbccddddddddddeeeeeeeeeeffgghhhhhhhhhhiiiikkkkkkllllllllmm\
    mmmmnnnnnnnnoooooooopppprrrrrrrrssssssssssttttttttuuuuuuuuuuvvvv\
    wwwwwwwwwwxxxxyyzzzzzzhtwy......aaaaaaaaaaaaaaaaaaaaaaaaeeeeeeee\
    eeeeeeeeiiiioooooooooooooooooooooooouuuuuuuuuuuuuuyyyyyyyy......";

/// Whether a browser's `\s` matches it. Rust's own list differs in two characters.
#[must_use]
pub(crate) fn is_space(c: char) -> bool {
    match c {
        '\u{feff}' => true,
        '\u{85}' => false,
        _ => c.is_whitespace(),
    }
}

/// The words of a text.
pub(crate) fn words(text: &str) -> impl DoubleEndedIterator<Item = &str> {
    text.split(is_space).filter(|word| !word.is_empty())
}

/// `text` with no accents and no capitals.
#[cfg(feature = "navigation")]
#[must_use]
pub(crate) fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let code = c as usize;
        let plain = match code {
            // A mark by itself, which goes with the letter before it.
            0x5e | 0x60 | 0xa8 | 0xaf | 0xb4 | 0xb7 | 0xb8 | 0x300..=0x36f => continue,
            0xc0..=0x24f => LATIN.get(code - 0xc0),
            0x1e00..=0x1eff => LATIN_MORE.get(code - 0x1e00),
            _ => None,
        };
        match plain {
            Some(plain) if *plain != b'.' => out.push(*plain as char),
            _ => out.extend(c.to_lowercase()),
        }
    }
    out
}
