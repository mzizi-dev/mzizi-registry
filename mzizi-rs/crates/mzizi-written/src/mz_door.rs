//! What a host that is not Rust calls: JSON goes in and comes out.
use crate::*;

#[path = "mz_door_checkbox.rs"]
pub mod checkbox;
#[path = "mz_door_input.rs"]
pub mod input;
#[path = "mz_door_label.rs"]
pub mod label;
#[path = "mz_door_mzizi_registration_card.rs"]
pub mod mzizi_registration_card;
#[path = "mz_door_progress.rs"]
pub mod progress;
#[path = "mz_door_separator.rs"]
pub mod separator;
#[path = "mz_door_site_icon.rs"]
pub mod site_icon;
#[path = "mz_door_skeleton.rs"]
pub mod skeleton;
#[path = "mz_door_spinner.rs"]
pub mod spinner;
#[path = "mz_door_switch.rs"]
pub mod switch;
#[path = "mz_door_textarea.rs"]
pub mod textarea;
#[path = "mz_door_toggle.rs"]
pub mod toggle;
#[path = "mz_door_toggle_group.rs"]
pub mod toggle_group;

/// A value as JSON gives it, with what it holds still in the input.
enum Json<'a> {
    Null,
    Bool(bool),
    Number(&'a str),
    Text(String),
    List(Vec<Json<'a>>),
    Object(Vec<(String, Json<'a>)>),
}

static NULL: Json<'static> = Json::Null;

impl<'a> Json<'a> {
    /// What is under this name, or null.
    fn get(&self, name: &str) -> &Json<'a> {
        match self {
            Json::Object(fields) => (fields.iter().rev())
                .find(|(n, _)| same_name(n, name))
                .map_or(&NULL, |(_, v)| v),
            _ => &NULL,
        }
    }

    fn is_null(&self) -> bool {
        matches!(self, Json::Null)
    }
}

/// Whether a name in JSON is this one of ours: `onChanged` is also `on_changed` and `on-changed`.
fn same_name(given: &str, own: &str) -> bool {
    let (mut given, mut own) = (given.bytes(), own.bytes());
    loop {
        match (given.next(), own.next()) {
            (None, None) => return true,
            (Some(a), Some(b)) if a == b => {}
            (Some(b'_' | b'-'), Some(b @ b'A'..=b'Z')) => {
                if given.next() != Some(b.to_ascii_lowercase()) {
                    return false;
                }
            }
            (Some(a @ b'A'..=b'Z'), Some(b'_')) => {
                if own.next() != Some(a.to_ascii_lowercase()) {
                    return false;
                }
            }
            (Some(b'_' | b'-'), Some(b'_' | b'-')) => {}
            _ => return false,
        }
    }
}

/// Where a value is, to say so in a complaint: `tiers.2.name`.
enum At<'a> {
    Name(&'a str),
    In(&'a At<'a>, &'a str),
    Item(&'a At<'a>, usize),
}

impl At<'_> {
    fn write(&self, out: &mut String) {
        match self {
            At::Name(name) => out.push_str(name),
            At::In(at, name) => {
                at.write(out);
                out.push('.');
                out.push_str(name);
            }
            At::Item(at, i) => {
                at.write(out);
                out.push('.');
                out.push_str(&mz_digits(mz_len(*i)));
            }
        }
    }

    /// What is wrong with the value here.
    #[cold]
    fn wrong(&self, what: &str) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out.push_str(what);
        out
    }
}

/// How many lists and objects can be inside one another: past it the input is refused.
const DEPTH: usize = 64;

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Reader<'a> {
    fn read(text: &'a str) -> Result<Json<'a>, String> {
        let mut r = Reader { text, at: 0 };
        let value = r.value(0)?;
        r.space();
        if r.at < text.len() {
            return Err(r.wrong("the end"));
        }
        Ok(value)
    }

    #[cold]
    fn wrong(&self, want: &str) -> String {
        let at = mz_digits(mz_len(self.at));
        ["this is not JSON: ", want, " was expected at byte ", &at].concat()
    }

    /// What is left to read.
    fn rest(&self) -> &'a [u8] {
        self.text.as_bytes().get(self.at..).unwrap_or_default()
    }

    /// What was read since `from`, which is where a character began.
    fn since(&self, from: usize) -> &'a str {
        self.text.get(from..self.at).unwrap_or_default()
    }

    fn next(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn space(&mut self) {
        while matches!(self.next(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn is(&mut self, byte: u8) -> bool {
        let is = self.next() == Some(byte);
        self.at += usize::from(is);
        is
    }

    fn word(&mut self, word: &str, value: Json<'a>) -> Result<Json<'a>, String> {
        if self.rest().starts_with(word.as_bytes()) {
            self.at += word.len();
            return Ok(value);
        }
        Err(self.wrong("a value"))
    }

    fn value(&mut self, depth: usize) -> Result<Json<'a>, String> {
        if depth > DEPTH {
            return Err(String::from(
                "this is not JSON that a component takes: it is too deep",
            ));
        }
        self.space();
        match self.next() {
            Some(b'n') => self.word("null", Json::Null),
            Some(b't') => self.word("true", Json::Bool(true)),
            Some(b'f') => self.word("false", Json::Bool(false)),
            Some(b'"') => Ok(Json::Text(self.string()?)),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(b'[') => {
                self.at += 1;
                let mut items = Vec::new();
                self.space();
                if self.is(b']') {
                    return Ok(Json::List(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    self.space();
                    if self.is(b']') {
                        return Ok(Json::List(items));
                    }
                    if !self.is(b',') {
                        return Err(self.wrong("`,` or `]`"));
                    }
                }
            }
            Some(b'{') => {
                self.at += 1;
                let mut fields = Vec::new();
                self.space();
                if self.is(b'}') {
                    return Ok(Json::Object(fields));
                }
                loop {
                    self.space();
                    if self.next() != Some(b'"') {
                        return Err(self.wrong("a name"));
                    }
                    let name = self.string()?;
                    self.space();
                    if !self.is(b':') {
                        return Err(self.wrong("`:`"));
                    }
                    fields.push((name, self.value(depth + 1)?));
                    self.space();
                    if self.is(b'}') {
                        return Ok(Json::Object(fields));
                    }
                    if !self.is(b',') {
                        return Err(self.wrong("`,` or `}`"));
                    }
                }
            }
            _ => Err(self.wrong("a value")),
        }
    }

    fn digits(&mut self) -> Result<(), String> {
        if !matches!(self.next(), Some(b'0'..=b'9')) {
            return Err(self.wrong("a digit"));
        }
        while matches!(self.next(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        Ok(())
    }

    fn number(&mut self) -> Result<Json<'a>, String> {
        let from = self.at;
        self.is(b'-');
        if !self.is(b'0') {
            self.digits()?;
        }
        if self.is(b'.') {
            self.digits()?;
        }
        if self.is(b'e') || self.is(b'E') {
            let _ = self.is(b'-') || self.is(b'+');
            self.digits()?;
        }
        Ok(Json::Number(self.since(from)))
    }

    fn string(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut out = String::new();
        loop {
            let from = self.at;
            while !matches!(self.next(), None | Some(b'"' | b'\\' | 0..=31)) {
                self.at += 1;
            }
            out.push_str(self.since(from));
            match self.next() {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.at += 1;
                    let c = self.next().ok_or_else(|| self.wrong("a character"))?;
                    self.at += 1;
                    out.push(match c {
                        b'"' | b'\\' | b'/' => char::from(c),
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => self.escaped()?,
                        _ => return Err(self.wrong("a character that can be escaped")),
                    });
                }
                _ => return Err(self.wrong("the end of the text")),
            }
        }
    }

    fn hex(&mut self) -> Result<u32, String> {
        let mut out = 0;
        for _ in 0..4 {
            let digit = (self.next().and_then(|d| char::from(d).to_digit(16)))
                .ok_or_else(|| self.wrong("four hexadecimal digits"))?;
            out = out * 16 + digit;
            self.at += 1;
        }
        Ok(out)
    }

    /// The character of a `\u` escape: two of them where it is past the first 65,536. Half of a
    /// pair is no character, and JavaScript can send one, so it reads as the mark for that.
    fn escaped(&mut self) -> Result<char, String> {
        let first = self.hex()?;
        if (0xD800..0xDC00).contains(&first) && self.rest().starts_with(b"\\u") {
            let back = self.at;
            self.at += 2;
            let second = self.hex()?;
            if (0xDC00..0xE000).contains(&second) {
                let both = 0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00);
                return Ok(char::from_u32(both).unwrap_or('\u{fffd}'));
            }
            self.at = back;
        }
        Ok(char::from_u32(first).unwrap_or('\u{fffd}'))
    }
}

/// A value of ours, from JSON. `at` is what to call it in a complaint.
trait Given: Sized {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String>;

    /// What stands for it where it is left out, when it can be.
    fn left_out() -> Option<Self> {
        None
    }

    /// The same from what a control holds, which is text whatever it means.
    fn held(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        Self::given(v, at)
    }
}

/// A value of ours, as JSON.
trait Told {
    fn told(&self, out: &mut String);
}

/// A field of an object: `null` is the same as leaving it out.
fn field<T: Given>(v: &Json<'_>, name: &str, at: &At<'_>) -> Result<T, String> {
    let v = v.get(name);
    let at = match at {
        At::Name("") => At::Name(name),
        at => At::In(at, name),
    };
    if v.is_null() {
        return T::left_out().ok_or_else(|| at.wrong(" is needed"));
    }
    T::given(v, &at)
}

fn object(v: &Json<'_>, at: &At<'_>) -> Result<(), String> {
    match v {
        Json::Object(_) => Ok(()),
        _ => Err(at.wrong(" is an object")),
    }
}

/// One of these words, as its place among them.
fn one_of(v: &Json<'_>, at: &At<'_>, words: &[&str]) -> Result<usize, String> {
    let Json::Text(given) = v else {
        return Err(at.wrong(" is a text"));
    };
    (words.iter().position(|w| same_name(given, w))).ok_or_else(|| {
        let mut out = at.wrong(" can't be ");
        quoted(given, &mut out);
        out.push_str(": it is one of ");
        out.push_str(&words.join(", "));
        out
    })
}

impl Given for i64 {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        match v {
            Json::Number(n) => n.parse().map_err(|_| at.wrong(" is a whole number")),
            _ => Err(at.wrong(" is a whole number")),
        }
    }

    fn held(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        match v {
            Json::Text(t) => (t.trim().parse()).map_err(|_| at.wrong(" is a whole number")),
            v => Self::given(v, at),
        }
    }
}

impl Told for i64 {
    fn told(&self, out: &mut String) {
        out.push_str(&mz_digits(*self));
    }
}

impl Given for bool {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        match v {
            Json::Bool(b) => Ok(*b),
            _ => Err(at.wrong(" is true or false")),
        }
    }

    fn left_out() -> Option<Self> {
        Some(false)
    }
}

impl Told for bool {
    fn told(&self, out: &mut String) {
        out.push_str(if *self { "true" } else { "false" });
    }
}

impl Given for String {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        match v {
            Json::Text(t) => Ok(t.clone()),
            _ => Err(at.wrong(" is a text")),
        }
    }

    fn held(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        match v {
            Json::Number(n) => Ok(String::from(*n)),
            v => Self::given(v, at),
        }
    }
}

impl Told for String {
    fn told(&self, out: &mut String) {
        quoted(self, out);
    }
}

impl<T: Given> Given for Option<T> {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        if v.is_null() {
            return Ok(None);
        }
        T::given(v, at).map(Some)
    }

    fn left_out() -> Option<Self> {
        Some(None)
    }
}

impl<T: Told> Told for Option<T> {
    fn told(&self, out: &mut String) {
        match self {
            Some(v) => v.told(out),
            None => out.push_str("null"),
        }
    }
}

/// An attribute's value, or nothing where it is not there.
fn attribute_value(name: &str, v: &Json<'_>) -> Option<String> {
    match v {
        // `aria-expanded="false"` says something; `hidden="false"` would hide it.
        Json::Bool(b) if name.starts_with("aria-") => Some(b.mz_text()),
        Json::Bool(true) => Some(String::new()),
        Json::Number(n) => Some(String::from(*n)),
        Json::Text(t) => Some(t.clone()),
        _ => None,
    }
}

/// The attributes an app adds: an object, each of its values a text, a number, or whether it is
/// there. One that is `null` or `false` is not.
impl Given for std::collections::BTreeMap<String, String> {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        let Json::Object(fields) = v else {
            return Err(at.wrong(" is an object"));
        };
        let mut out = Self::new();
        for (name, v) in fields {
            match attribute_value(name, v) {
                Some(value) => out.insert(name.clone(), value),
                None if matches!(v, Json::List(_) | Json::Object(_)) => {
                    return Err(At::In(at, name).wrong(" is a text"));
                }
                None => continue,
            };
        }
        Ok(out)
    }

    fn left_out() -> Option<Self> {
        Some(Self::new())
    }
}

impl Told for std::collections::BTreeMap<String, String> {
    fn told(&self, out: &mut String) {
        out.push('{');
        for (name, value) in self {
            tell(out, name, value);
        }
        out.push('}');
    }
}

impl<T: Given> Given for Vec<T> {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        let Json::List(items) = v else {
            return Err(at.wrong(" is a list"));
        };
        let mut out = Vec::with_capacity(items.len());
        for (i, v) in items.iter().enumerate() {
            out.push(T::given(v, &At::Item(at, i))?);
        }
        Ok(out)
    }

    fn left_out() -> Option<Self> {
        Some(Vec::new())
    }
}

impl<T: Told> Told for Vec<T> {
    fn told(&self, out: &mut String) {
        out.push('[');
        for (i, v) in self.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            v.told(out);
        }
        out.push(']');
    }
}

/// A text as JSON.
fn quoted(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{2028}' | '\u{2029}' | '\0'..='\u{1f}' => {
                out.push_str("\\u");
                for place in [12, 8, 4, 0] {
                    out.extend(char::from_digit((c as u32 >> place) & 15, 16));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// A name and its value, after what an object already has.
fn tell(out: &mut String, name: &str, value: &impl Told) {
    if !out.ends_with('{') {
        out.push(',');
    }
    quoted(name, out);
    out.push(':');
    value.told(out);
}

fn refused(say: &str) -> String {
    let mut out = String::from("{\"error\":");
    quoted(say, &mut out);
    out.push('}');
    out
}

/// A text inside the quotes of an attribute.
fn attribute(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&#38;"),
            '<' => out.push_str("&#60;"),
            '>' => out.push_str("&#62;"),
            '"' => out.push_str("&#34;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// A value the page shows: a text, whether something is so, or nothing at all.
fn show(value: &str, out: &mut String) {
    match value.split_at_checked(1) {
        Some(("t", text)) => quoted(text, out),
        Some(("1", _)) => out.push_str("true"),
        Some(("0", _)) => out.push_str("false"),
        _ => out.push_str("null"),
    }
}

/// What goes in a slot: its place, for the host to fill, or the HTML the host gives as
/// `{"html": "…"}`, which stands as it is.
fn content(v: &Json<'_>, slots: &Json<'_>, name: &str) -> Result<Option<String>, String> {
    if let Json::List(slots) = slots {
        for slot in slots {
            match slot {
                Json::Text(slot) if same_name(slot, name) => {
                    return Ok(Some(["<!--mzizi-slot:", slot, "-->"].concat()));
                }
                _ => {}
            }
        }
    }
    match v.get(name) {
        Json::Null => Ok(None),
        v => field(v, "html", &At::Name(name)).map(Some),
    }
}

impl Given for crate::registration::Choice {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        object(v, at)?;
        Ok(Self {
            tier: field(v, "tier", at)?,
            quantity: field(v, "quantity", at)?,
        })
    }
}

impl Told for crate::registration::Choice {
    fn told(&self, out: &mut String) {
        out.push('{');
        tell(out, "tier", &self.tier);
        tell(out, "quantity", &self.quantity);
        out.push('}');
    }
}

impl Given for crate::mzizi_registration_card::State {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        object(v, at)?;
        Ok(Self {
            kept: field(v, "kept", at)?,
            said: field(v, "said", at)?,
        })
    }
}

impl Told for crate::mzizi_registration_card::State {
    fn told(&self, out: &mut String) {
        out.push('{');
        tell(out, "kept", &self.kept);
        tell(out, "said", &self.said);
        out.push('}');
    }
}

impl Given for crate::mzizi_registration_card::SendBy {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        let n = one_of(v, at, &["post", "get"])?;
        Ok([
            crate::mzizi_registration_card::SendBy::Post,
            crate::mzizi_registration_card::SendBy::Get,
        ][n])
    }
}

impl Told for crate::mzizi_registration_card::SendBy {
    fn told(&self, out: &mut String) {
        quoted(&self.mz_text(), out);
    }
}

impl Given for crate::registration::Props {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        object(v, at)?;
        Ok(Self {
            tiers: field(v, "tiers", at)?,
            locale: field(v, "locale", at)?,
            min: field(v, "min", at)?,
            max: field(v, "max", at)?,
            disabled: field(v, "disabled", at)?,
            sending: field(v, "sending", at)?,
            words: field(v, "words", at)?,
        })
    }
}

impl Told for crate::registration::Props {
    fn told(&self, out: &mut String) {
        out.push('{');
        tell(out, "tiers", &self.tiers);
        tell(out, "locale", &self.locale);
        tell(out, "min", &self.min);
        tell(out, "max", &self.max);
        tell(out, "disabled", &self.disabled);
        tell(out, "sending", &self.sending);
        tell(out, "words", &self.words);
        out.push('}');
    }
}

impl Given for crate::registration::Wording {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        object(v, at)?;
        Ok(Self {
            free: field(v, "free", at)?,
            sold_out: field(v, "soldOut", at)?,
            left: field(v, "left", at)?,
            empty: field(v, "empty", at)?,
            send: field(v, "send", at)?,
            sending: field(v, "sending", at)?,
            chosen: field(v, "chosen", at)?,
            number: field(v, "number", at)?,
            number_and_total: field(v, "numberAndTotal", at)?,
        })
    }
}

impl Told for crate::registration::Wording {
    fn told(&self, out: &mut String) {
        out.push('{');
        tell(out, "free", &self.free);
        tell(out, "soldOut", &self.sold_out);
        tell(out, "left", &self.left);
        tell(out, "empty", &self.empty);
        tell(out, "send", &self.send);
        tell(out, "sending", &self.sending);
        tell(out, "chosen", &self.chosen);
        tell(out, "number", &self.number);
        tell(out, "numberAndTotal", &self.number_and_total);
        out.push('}');
    }
}

impl Given for crate::registration::Tier {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        object(v, at)?;
        Ok(Self {
            id: field(v, "id", at)?,
            name: field(v, "name", at)?,
            amount: field(v, "amount", at)?,
            words: field(v, "words", at)?,
            note: field(v, "note", at)?,
            remaining: field(v, "remaining", at)?,
            sold_out: field(v, "soldOut", at)?,
        })
    }
}

impl Told for crate::registration::Tier {
    fn told(&self, out: &mut String) {
        out.push('{');
        tell(out, "id", &self.id);
        tell(out, "name", &self.name);
        tell(out, "amount", &self.amount);
        tell(out, "words", &self.words);
        tell(out, "note", &self.note);
        tell(out, "remaining", &self.remaining);
        tell(out, "soldOut", &self.sold_out);
        out.push('}');
    }
}

impl Given for crate::money::Money {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        object(v, at)?;
        Ok(Self {
            minor: field(v, "minor", at)?,
            currency: field(v, "currency", at)?,
        })
    }
}

impl Told for crate::money::Money {
    fn told(&self, out: &mut String) {
        out.push('{');
        tell(out, "minor", &self.minor);
        tell(out, "currency", &self.currency);
        out.push('}');
    }
}

impl Given for crate::progress::ProgressSize {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        let n = one_of(v, at, &["default", "sm"])?;
        Ok([
            crate::progress::ProgressSize::Default,
            crate::progress::ProgressSize::Sm,
        ][n])
    }
}

impl Told for crate::progress::ProgressSize {
    fn told(&self, out: &mut String) {
        quoted(&self.mz_text(), out);
    }
}

impl Given for crate::separator::SeparatorOrientation {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        let n = one_of(v, at, &["horizontal", "vertical"])?;
        Ok([
            crate::separator::SeparatorOrientation::Horizontal,
            crate::separator::SeparatorOrientation::Vertical,
        ][n])
    }
}

impl Told for crate::separator::SeparatorOrientation {
    fn told(&self, out: &mut String) {
        quoted(&self.mz_text(), out);
    }
}

impl Given for crate::spinner::SpinnerSize {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        let n = one_of(v, at, &["sm", "default", "lg"])?;
        Ok([
            crate::spinner::SpinnerSize::Sm,
            crate::spinner::SpinnerSize::Default,
            crate::spinner::SpinnerSize::Lg,
        ][n])
    }
}

impl Told for crate::spinner::SpinnerSize {
    fn told(&self, out: &mut String) {
        quoted(&self.mz_text(), out);
    }
}

impl Given for crate::switch::SwitchSize {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        let n = one_of(v, at, &["default", "sm"])?;
        Ok([
            crate::switch::SwitchSize::Default,
            crate::switch::SwitchSize::Sm,
        ][n])
    }
}

impl Told for crate::switch::SwitchSize {
    fn told(&self, out: &mut String) {
        quoted(&self.mz_text(), out);
    }
}

impl Given for crate::toggle::ToggleKind {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        let n = one_of(v, at, &["checkbox", "radio"])?;
        Ok([
            crate::toggle::ToggleKind::Checkbox,
            crate::toggle::ToggleKind::Radio,
        ][n])
    }
}

impl Told for crate::toggle::ToggleKind {
    fn told(&self, out: &mut String) {
        quoted(&self.mz_text(), out);
    }
}

impl Given for crate::toggle::ToggleSize {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        let n = one_of(v, at, &["default", "sm"])?;
        Ok([
            crate::toggle::ToggleSize::Default,
            crate::toggle::ToggleSize::Sm,
        ][n])
    }
}

impl Told for crate::toggle::ToggleSize {
    fn told(&self, out: &mut String) {
        quoted(&self.mz_text(), out);
    }
}

impl Given for crate::toggle::ToggleVariant {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        let n = one_of(v, at, &["default", "outline"])?;
        Ok([
            crate::toggle::ToggleVariant::Default,
            crate::toggle::ToggleVariant::Outline,
        ][n])
    }
}

impl Told for crate::toggle::ToggleVariant {
    fn told(&self, out: &mut String) {
        quoted(&self.mz_text(), out);
    }
}

impl Given for crate::toggle_group::ToggleOrientation {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        let n = one_of(v, at, &["horizontal", "vertical"])?;
        Ok([
            crate::toggle_group::ToggleOrientation::Horizontal,
            crate::toggle_group::ToggleOrientation::Vertical,
        ][n])
    }
}

impl Told for crate::toggle_group::ToggleOrientation {
    fn told(&self, out: &mut String) {
        quoted(&self.mz_text(), out);
    }
}

impl Given for crate::toggle_group::HowMany {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        let n = one_of(v, at, &["single", "multiple"])?;
        Ok([
            crate::toggle_group::HowMany::Single,
            crate::toggle_group::HowMany::Multiple,
        ][n])
    }
}

impl Told for crate::toggle_group::HowMany {
    fn told(&self, out: &mut String) {
        quoted(&self.mz_text(), out);
    }
}

impl Given for crate::toggle_group::ToggleOption {
    fn given(v: &Json<'_>, at: &At<'_>) -> Result<Self, String> {
        object(v, at)?;
        Ok(Self {
            value: field(v, "value", at)?,
            label: field(v, "label", at)?,
            icon: field(v, "icon", at)?,
            disabled: field(v, "disabled", at)?,
        })
    }
}

impl Told for crate::toggle_group::ToggleOption {
    fn told(&self, out: &mut String) {
        out.push('{');
        tell(out, "value", &self.value);
        tell(out, "label", &self.label);
        tell(out, "icon", &self.icon);
        tell(out, "disabled", &self.disabled);
        out.push('}');
    }
}

/// Every component here, by the name `draw` and `step` take.
pub const PARTS: &[&str] = &[
    "checkbox",
    "input",
    "label",
    "mzizi-registration-card",
    "progress",
    "separator",
    "site-icon",
    "skeleton",
    "spinner",
    "switch",
    "textarea",
    "toggle",
    "toggle-group",
];

/// The component called `part` as HTML: `draw` in its own module.
pub fn draw(part: &str, input: &str) -> String {
    match part {
        "checkbox" => checkbox::draw(input),
        "input" => input::draw(input),
        "label" => label::draw(input),
        "mzizi-registration-card" => mzizi_registration_card::draw(input),
        "progress" => progress::draw(input),
        "separator" => separator::draw(input),
        "site-icon" => site_icon::draw(input),
        "skeleton" => skeleton::draw(input),
        "spinner" => spinner::draw(input),
        "switch" => switch::draw(input),
        "textarea" => textarea::draw(input),
        "toggle" => toggle::draw(input),
        "toggle-group" => toggle_group::draw(input),
        _ => no_part(part),
    }
}

/// One step of the component called `part`: `step` in its own module.
pub fn step(part: &str, input: &str) -> String {
    match part {
        "mzizi-registration-card" => mzizi_registration_card::step(input),
        _ => no_part(part),
    }
}

#[cold]
fn no_part(part: &str) -> String {
    refused(&["there is no `", part, "` here"].concat())
}
/// What a page's script calls: this library as a WebAssembly module.
///
/// The page asks for room with `alloc`, writes the name of the part and its input there, one
/// after the other, and calls `step`. The answer starts with its length, in four bytes. `done`
/// says that it was read.
#[cfg(all(target_arch = "wasm32", feature = "page"))]
mod mz_page {
    use core::cell::Cell;
    use std::vec::Vec;

    /// Bytes that this module and its page both read.
    struct Held(Cell<Vec<u8>>);

    // SAFETY: a WebAssembly module has one thread.
    unsafe impl Sync for Held {}

    /// The room the page writes in, until `step` takes it.
    static GIVEN: Held = Held(Cell::new(Vec::new()));
    /// The answer the page is reading, until `done`.
    static ANSWER: Held = Held(Cell::new(Vec::new()));

    impl Held {
        /// Holds these bytes, and says where they are.
        fn hold(&self, mut bytes: Vec<u8>) -> *mut u8 {
            let at = bytes.as_mut_ptr();
            self.0.set(bytes);
            at
        }
    }

    /// Room for `len` bytes. Room that was given before and not used is gone.
    #[unsafe(no_mangle)]
    pub extern "C" fn alloc(len: usize) -> *mut u8 {
        GIVEN.hold(std::vec![0; len])
    }

    /// One step. The name of the part is the first `part` bytes at `at`, and its input the rest.
    /// `at` and `len` are what `alloc` gave and was asked for, and nothing else is read.
    #[unsafe(no_mangle)]
    pub extern "C" fn step(at: *const u8, len: usize, part: usize) -> *const u8 {
        let given = GIVEN.0.take();
        let (name, input) = given.split_at_checked(part).unwrap_or_default();
        let text = |bytes| core::str::from_utf8(bytes).unwrap_or_default();
        let answer = if given.as_ptr() != at || given.len() != len {
            super::refused("this is not the room that was given")
        } else {
            super::step(text(name), text(input))
        };
        let mut out = Vec::with_capacity(answer.len() + 4);
        out.extend_from_slice(&(answer.len() as u32).to_le_bytes());
        out.extend_from_slice(answer.as_bytes());
        ANSWER.hold(out)
    }

    /// The answer was read.
    #[unsafe(no_mangle)]
    pub extern "C" fn done() {
        ANSWER.0.take();
    }
}

/// The memory of a module with no standard library: a pointer that moves forward, and back to the
/// start once every piece was given back, which is after each step.
#[cfg(all(target_arch = "wasm32", feature = "page"))]
mod mz_memory {
    use core::alloc::{GlobalAlloc, Layout};
    use core::arch::wasm32::{memory_grow, memory_size};
    use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    const PAGE: usize = 65_536;

    /// Where the next memory comes from, zero before the first, and how many pieces are in use.
    struct Forward {
        next: AtomicUsize,
        used: AtomicUsize,
    }

    #[global_allocator]
    static MEMORY: Forward = Forward {
        next: AtomicUsize::new(0),
        used: AtomicUsize::new(0),
    };

    unsafe extern "C" {
        /// The end of the module's own data, from the linker.
        static __heap_base: u8;
    }

    // SAFETY: each answer is past the one before it and inside memory the module has, and the
    // start is used again only once every piece was given back. A WebAssembly module has one
    // thread.
    unsafe impl GlobalAlloc for Forward {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let from = match self.next.load(Relaxed) {
                0 => &raw const __heap_base as usize,
                at => at,
            };
            let at = from.next_multiple_of(layout.align());
            let Some(end) = at.checked_add(layout.size()) else {
                return core::ptr::null_mut();
            };
            let short = end.saturating_sub(memory_size(0) * PAGE);
            if short > 0 && memory_grow(0, short.div_ceil(PAGE)) == usize::MAX {
                return core::ptr::null_mut();
            }
            self.next.store(end, Relaxed);
            self.used.fetch_add(1, Relaxed);
            at as *mut u8
        }

        unsafe fn dealloc(&self, _: *mut u8, _: Layout) {
            if self.used.fetch_sub(1, Relaxed) == 1 {
                self.next.store(0, Relaxed);
            }
        }
    }

    /// A trap stops the module, and the page carries on with the markup it already has.
    #[panic_handler]
    fn stop(_: &core::panic::PanicInfo<'_>) -> ! {
        core::arch::wasm32::unreachable()
    }
}
