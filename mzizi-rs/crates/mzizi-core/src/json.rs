//! Just enough JSON to cross from one language to another.
//!
//! It is here so the crate depends on nothing and a page downloads little: the whole module is a
//! few kilobytes compiled. A number is whole, or an exact [`Decimal`]: money is in minor units and
//! most of the rest are counts, and a rating of 4.3 is 4.3 and not the nearest binary fraction.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::Error;
use crate::number::Decimal;

/// A JSON value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// A whole number.
    Int(i64),
    /// A number with something after its point.
    Decimal(Decimal),
    /// A string.
    Text(String),
    /// A list.
    List(Vec<Json>),
    /// An object, in the order it was written.
    Object(Vec<(String, Json)>),
}

/// A whole number, as it is written. `to_string` would bring the whole of `core::fmt` with it.
#[must_use]
pub fn digits(n: i64) -> String {
    let mut all = [0_u8; 20];
    let mut at = all.len();
    let mut rest = n.unsigned_abs();
    loop {
        at -= 1;
        all[at] = b'0' + (rest % 10) as u8;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    let mut out = String::with_capacity(20);
    if n < 0 {
        out.push('-');
    }
    for digit in &all[at..] {
        out.push(*digit as char);
    }
    out
}

/// A count, which is a whole number from 0. Nothing where it is not given.
///
/// # Errors
///
/// It is under 0, or not a number.
pub fn count(value: &Json, name: &str) -> Result<Option<u32>, Error> {
    match value {
        Json::Null => Ok(None),
        Json::Int(n) => u32::try_from(*n)
            .map(Some)
            .map_err(|_| Error::new([name, " is not a count: ", &digits(*n)].concat())),
        _ => Err(Error::new([name, " is not a count"].concat())),
    }
}

/// A text of `value`, or nothing where it is not given.
#[must_use]
pub fn said(value: &Json, name: &str) -> Option<String> {
    value.get(name).text().map(str::to_owned)
}

/// A text of `value` that it can't do without.
///
/// # Errors
///
/// It is not given, or is not text.
pub fn need(value: &Json, name: &str) -> Result<String, Error> {
    said(value, name).ok_or_else(|| Error::new([name, " is missing"].concat()))
}

/// What `of[name]` gives where there is no such thing, so a path reads through.
const NOTHING: &Json = &Json::Null;

impl Json {
    /// An object of these.
    #[must_use]
    pub fn object(pairs: Vec<(&str, Json)>) -> Self {
        // A loop over one type, so the parts share one copy of it.
        let mut out = Vec::with_capacity(pairs.len());
        for (name, value) in pairs {
            out.push((name.to_owned(), value));
        }
        Self::Object(out)
    }

    /// The value of a name, or [`Json::Null`] where there is none.
    #[must_use]
    pub fn get(&self, name: &str) -> &Json {
        match self {
            Self::Object(pairs) => pairs
                .iter()
                .find(|(k, _)| k == name)
                .map_or(NOTHING, |(_, v)| v),
            _ => NOTHING,
        }
    }

    /// The text, where it is one.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The number, where it is one.
    #[must_use]
    pub const fn int(&self) -> Option<i64> {
        match self {
            Self::Int(n) => Some(*n),
            _ => None,
        }
    }

    /// The number, whole or not, where it is one.
    #[must_use]
    pub const fn decimal(&self) -> Option<Decimal> {
        match self {
            Self::Int(n) => Some(Decimal::new(*n, 0)),
            Self::Decimal(d) => Some(*d),
            _ => None,
        }
    }

    /// Whether it is `true`.
    #[must_use]
    pub const fn is_true(&self) -> bool {
        matches!(self, Self::Bool(true))
    }

    /// What is in the list, or nothing where it is not one.
    #[must_use]
    pub fn list(&self) -> &[Json] {
        match self {
            Self::List(items) => items,
            _ => &[],
        }
    }
}

impl From<&str> for Json {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}
impl From<String> for Json {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}
impl From<bool> for Json {
    fn from(b: bool) -> Self {
        Self::Bool(b)
    }
}
impl From<i64> for Json {
    fn from(n: i64) -> Self {
        Self::Int(n)
    }
}
impl From<u32> for Json {
    fn from(n: u32) -> Self {
        Self::Int(n.into())
    }
}
impl<T: Into<Json>> From<Option<T>> for Json {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Null, Into::into)
    }
}

/// The digits of the `\\u` escape.
const HEX: &[u8; 16] = b"0123456789abcdef";

fn write_text(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            // `<` as well, so the answer can stand in a page's `<script>` without ending it.
            '\0'..='\x1f' | '<' | '\u{2028}' | '\u{2029}' => {
                out.push_str("\\u");
                for shift in [12, 8, 4, 0] {
                    out.push(HEX[(c as usize >> shift) & 15] as char);
                }
            }
            _ => out.push(c),
        }
    }
    out.push('"');
}

impl Json {
    /// Write it at the end of `out`.
    pub fn write(&self, out: &mut String) {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(true) => out.push_str("true"),
            Self::Bool(false) => out.push_str("false"),
            Self::Int(n) => out.push_str(&digits(*n)),
            Self::Decimal(d) => out.push_str(&d.value()),
            Self::Text(text) => write_text(out, text),
            Self::List(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Self::Object(pairs) => {
                out.push('{');
                for (i, (name, value)) in pairs.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_text(out, name);
                    out.push(':');
                    value.write(out);
                }
                out.push('}');
            }
        }
    }
}

impl fmt::Display for Json {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = String::new();
        self.write(&mut out);
        f.write_str(&out)
    }
}

/// How deep a value may nest. Nothing a part takes is near it; it keeps a hostile input off the end
/// of the stack.
const DEEPEST: usize = 32;

/// Read a value.
///
/// # Errors
///
/// What was wrong and at which byte.
pub fn parse(text: &str) -> Result<Json, String> {
    let mut reader = Reader {
        bytes: text.as_bytes(),
        at: 0,
    };
    let value = reader.value(0)?;
    reader.space();
    if reader.at == text.len() {
        Ok(value)
    } else {
        reader.wrong("something after the end")
    }
}

/// It reads bytes and not characters: every byte JSON gives a meaning is ASCII, and the rest are
/// copied as they came.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn wrong<T>(&self, what: &str) -> Result<T, String> {
        Err([what, " at byte ", &digits(self.at as i64)].concat())
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let byte = self.peek();
        self.at += usize::from(byte.is_some());
        byte
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn take(&mut self, byte: u8) -> bool {
        self.space();
        let here = self.peek() == Some(byte);
        self.at += usize::from(here);
        here
    }

    fn word(&mut self, word: &[u8], value: Json) -> Result<Json, String> {
        for byte in word {
            if self.peek() != Some(*byte) {
                return self.wrong("no value");
            }
            self.at += 1;
        }
        Ok(value)
    }

    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > DEEPEST {
            return self.wrong("it nests too deep");
        }
        self.space();
        match self.peek() {
            Some(b'n') => self.word(b"null", Json::Null),
            Some(b't') => self.word(b"true", Json::Bool(true)),
            Some(b'f') => self.word(b"false", Json::Bool(false)),
            Some(b'"') => self.string().map(Json::Text),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(b'[') => {
                self.at += 1;
                let mut items = Vec::new();
                if self.take(b']') {
                    return Ok(Json::List(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    if self.take(b']') {
                        return Ok(Json::List(items));
                    }
                    if !self.take(b',') {
                        return self.wrong("a list wants a comma or its end");
                    }
                }
            }
            Some(b'{') => {
                self.at += 1;
                let mut pairs = Vec::new();
                if self.take(b'}') {
                    return Ok(Json::Object(pairs));
                }
                loop {
                    self.space();
                    if self.peek() != Some(b'"') {
                        return self.wrong("an object wants a name");
                    }
                    let name = self.string()?;
                    if !self.take(b':') {
                        return self.wrong("a name wants a colon");
                    }
                    pairs.push((name, self.value(depth + 1)?));
                    if self.take(b'}') {
                        return Ok(Json::Object(pairs));
                    }
                    if !self.take(b',') {
                        return self.wrong("an object wants a comma or its end");
                    }
                }
            }
            _ => self.wrong("no value"),
        }
    }

    fn number(&mut self) -> Result<Json, String> {
        let from = self.at;
        let minus = self.take(b'-');
        let digits = self.at;
        // Counted below zero, where there is room for one more.
        let mut n = Some(0_i64);
        while let Some(digit @ b'0'..=b'9') = self.peek() {
            n = n
                .and_then(|n| n.checked_mul(10))
                .and_then(|n| n.checked_sub(i64::from(digit - b'0')));
            self.at += 1;
        }
        let whole = self.at > digits;
        // What comes after the point. Digits past what fits are past what anybody reads.
        let mut places = 0;
        if whole && self.take(b'.') {
            let point = self.at;
            while let Some(digit @ b'0'..=b'9') = self.peek() {
                let longer = n
                    .and_then(|n| n.checked_mul(10))
                    .and_then(|n| n.checked_sub(i64::from(digit - b'0')));
                if places < 18 && longer.is_some() && self.at - point == usize::from(places) {
                    n = longer;
                    places += 1;
                }
                self.at += 1;
            }
            if self.at == point {
                n = None;
            }
        }
        if !minus {
            n = n.and_then(i64::checked_neg);
        }
        match n.filter(|_| whole && !matches!(self.peek(), Some(b'e' | b'E'))) {
            Some(n) => Ok(match Decimal::new(n, places).trimmed() {
                Decimal {
                    units, places: 0, ..
                } => Json::Int(units),
                decimal => Json::Decimal(decimal),
            }),
            None => {
                self.at = from;
                self.wrong("not a number a part can take")
            }
        }
    }

    /// A string, from its opening quote.
    fn string(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut out = Vec::new();
        loop {
            match self.next() {
                None => return self.wrong("a string has no end"),
                Some(b'"') => break,
                Some(b'\\') => {
                    let c = match self.next() {
                        Some(c @ (b'"' | b'\\' | b'/')) => c as char,
                        Some(b'n') => '\n',
                        Some(b't') => '\t',
                        Some(b'r') => '\r',
                        Some(b'b') => '\x08',
                        Some(b'f') => '\x0c',
                        Some(b'u') => self.escaped()?,
                        _ => return self.wrong("no such escape"),
                    };
                    out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                }
                Some(byte) => out.push(byte),
            }
        }
        // It came from a `&str` and was cut only at ASCII, so it is always text.
        String::from_utf8(out).or_else(|_| self.wrong("not text"))
    }

    /// The character after `\u`, which takes two when it is outside the first plane.
    fn escaped(&mut self) -> Result<char, String> {
        let mut code = self.hex()?;
        if (0xd800..0xdc00).contains(&code)
            && self.next() == Some(b'\\')
            && self.next() == Some(b'u')
        {
            let low = self.hex()?;
            if (0xdc00..0xe000).contains(&low) {
                code = 0x10000 + ((code - 0xd800) << 10) + (low - 0xdc00);
            }
        }
        char::from_u32(code).map_or_else(|| self.wrong("half a character"), Ok)
    }

    fn hex(&mut self) -> Result<u32, String> {
        let mut code = 0;
        for _ in 0..4 {
            let digit = match self.next() {
                Some(c @ b'0'..=b'9') => c - b'0',
                Some(c @ b'a'..=b'f') => c - b'a' + 10,
                Some(c @ b'A'..=b'F') => c - b'A' + 10,
                _ => return self.wrong("four hexadecimal digits are missing"),
            };
            code = code * 16 + u32::from(digit);
        }
        Ok(code)
    }
}

/// `text` with each `{name}` filled. What is filled in is never read again, so a ticket called
/// `{total}` stays one.
#[must_use]
pub fn fill(text: &str, with: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = text;
    'text: while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        if let Some((name, after)) = after.split_once('}') {
            for (known, value) in with {
                if *known == name {
                    out.push_str(value);
                    rest = after;
                    continue 'text;
                }
            }
        }
        out.push('{');
        rest = after;
    }
    out.push_str(rest);
    out
}
