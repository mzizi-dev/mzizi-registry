//! An address with some of its query changed and the rest kept: what is under each link of
//! `app-pagination`, `tabs` and `mzizi-search-view`, so page 3 of a search is still that search.
//!
//! The query is read and written as a form writes one (`application/x-www-form-urlencoded`), which
//! is what a browser's `URLSearchParams` does. What stands after `#` is a place on the old page, so
//! it is left off.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use crate::Error;
use crate::json::Json;

fn hex(digit: u8) -> Option<u8> {
    char::from(digit)
        .to_digit(16)
        .and_then(|n| u8::try_from(n).ok())
}

fn read(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let pair = (b[i] == b'%')
            .then(|| Some((hex(*b.get(i + 1)?)?, hex(*b.get(i + 2)?)?)))
            .flatten();
        if let Some((high, low)) = pair {
            out.push(high * 16 + low);
            i += 3;
        } else {
            out.push(if b[i] == b'+' { b' ' } else { b[i] });
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn write(text: &str, out: &mut String) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for byte in text.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                out.push(byte as char);
            }
            b' ' => out.push('+'),
            _ => {
                out.push('%');
                out.push(HEX[usize::from(byte >> 4)] as char);
                out.push(HEX[usize::from(byte & 15)] as char);
            }
        }
    }
}

/// What the query of `address` says `name` is. Nothing where it does not say.
#[must_use]
pub fn said(address: &str, name: &str) -> Option<String> {
    pairs(address)
        .into_iter()
        .find(|(known, _)| known == name)
        .map(|(_, value)| value)
}

/// Each name in the query of `address` and what it says, in order.
#[must_use]
pub fn pairs(address: &str) -> Vec<(String, String)> {
    let address = address.split('#').next().unwrap_or_default();
    address
        .split_once('?')
        .map_or("", |(_, query)| query)
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            (read(name), read(value))
        })
        .collect()
}

/// `address` as a path on its own site: no scheme and no host. `//elsewhere.example` would be a link
/// to another site, so a path starts with one slash only.
#[must_use]
pub fn here(address: &str) -> String {
    let (before, rest) = address.split_once("://").unwrap_or_default();
    let path = if before.is_empty() || before.contains(['/', '?', '#', '\\']) {
        address
    } else {
        rest.find(['/', '?', '#']).map_or("", |at| &rest[at..])
    };
    let inside = path.trim_start_matches(['/', '\\']);
    if inside.len() < path.len() || path.len() < address.len() {
        ["/", inside].concat()
    } else {
        path.to_owned()
    }
}

/// `address` with each of these in its query. One with no value is taken out.
#[must_use]
pub fn with(address: &str, changes: &[(&str, &str)]) -> String {
    let mut all = pairs(address);
    for (name, value) in changes {
        let at = all.iter().position(|(known, _)| known == name);
        let mut n = 0;
        // The first of a name keeps its place, and the others of that name go.
        all.retain(|(known, _)| {
            n += 1;
            known != name || (!value.is_empty() && at == Some(n - 1))
        });
        match at {
            _ if value.is_empty() => {}
            Some(at) => (*value).clone_into(&mut all[at].1),
            None => all.push(((*name).to_owned(), (*value).to_owned())),
        }
    }
    let mut out = address
        .split(['?', '#'])
        .next()
        .unwrap_or_default()
        .to_owned();
    for (n, (name, value)) in all.iter().enumerate() {
        out.push(if n == 0 { '?' } else { '&' });
        write(name, &mut out);
        out.push('=');
        write(value, &mut out);
    }
    out
}

/// The part behind [`crate::step`].
///
/// Props: the `address`, and `changes`, an object of what to put in its query.
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let props = input.get("props");
    let address = props
        .get("address")
        .text()
        .ok_or_else(|| Error::new("address is missing. Pass the one of the page shown."))?;
    let changes: Vec<(&str, &str)> = match props.get("changes") {
        Json::Object(all) => all
            .iter()
            .map(|(name, value)| (name.as_str(), value.text().unwrap_or_default()))
            .collect(),
        _ => Vec::new(),
    };
    Ok(Json::object(alloc::vec![(
        "view",
        Json::object(alloc::vec![(
            "address",
            with(address, &changes).as_str().into()
        )]),
    )]))
}

#[cfg(test)]
mod tests {
    use super::here;

    #[test]
    fn an_address_stays_on_its_own_site() {
        for (given, kept) in [
            ("https://app.example/list?q=a", "/list?q=a"),
            ("https://app.example?q=a", "/?q=a"),
            ("https://app.example", "/"),
            (
                "https://app.example//evil.example/x?q=a",
                "/evil.example/x?q=a",
            ),
            ("//evil.example/x", "/evil.example/x"),
            ("/\\evil.example", "/evil.example"),
            (
                "/list?next=https://x.test/y&q=a",
                "/list?next=https://x.test/y&q=a",
            ),
            ("list?q=a", "list?q=a"),
            ("?q=a", "?q=a"),
            ("", ""),
        ] {
            assert_eq!(here(given), kept, "{given}");
        }
    }
}
