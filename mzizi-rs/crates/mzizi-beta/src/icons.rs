//! The site icon glyphs, read from `components/registry/n2-primitives/site-icons.ts`.
//!
//! The registry file is the one source of the set (the Astro and React `Icon` read it); the beta
//! site reads the same object so a branch that changes a glyph shows the change. It reads the
//! `ICON_PATHS = { ... }` object literal only: keys (bare or quoted) and one string literal each.

/// Every `(name, path data)` in `ICON_PATHS`, in source order. Empty when the object is missing.
#[must_use]
pub fn parse(source: &str) -> Vec<(String, String)> {
    let Some(start) = source.find("ICON_PATHS") else {
        return Vec::new();
    };
    let Some(open) = source[start..].find('{') else {
        return Vec::new();
    };
    let body = &source[start + open + 1..];
    let mut out = Vec::new();
    let mut key: Option<String> = None;
    let mut chars = body.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        match ch {
            '}' => break,
            '/' if body[i..].starts_with("//") => {
                // A line comment: skip to the end of the line.
                for (_, c) in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            '"' => {
                let mut text = String::new();
                for (_, c) in chars.by_ref() {
                    if c == '"' {
                        break;
                    }
                    text.push(c);
                }
                // A quoted string is a key when a `:` follows it, otherwise a value.
                let next = body[i + 1 + text.len() + 1..].trim_start();
                if next.starts_with(':') && key.is_none() {
                    key = Some(text);
                } else if let Some(name) = key.take() {
                    out.push((name, text));
                }
            }
            c if c.is_ascii_alphabetic() && key.is_none() => {
                let mut name = String::from(c);
                while let Some(&(_, c)) = chars.peek() {
                    if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                        name.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                key = Some(name);
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_bare_and_quoted_keys_and_wrapped_values() {
        let source = r#"export const ICON_PATHS = {
  "arrow-right": "M17 8l4 4",
  check: "M5 13l4 4L19 7",
  // A comment: with a colon
  external:
    "M10 6H6",
} as const
"#;
        assert_eq!(
            parse(source),
            vec![
                ("arrow-right".to_owned(), "M17 8l4 4".to_owned()),
                ("check".to_owned(), "M5 13l4 4L19 7".to_owned()),
                ("external".to_owned(), "M10 6H6".to_owned()),
            ]
        );
    }
}
