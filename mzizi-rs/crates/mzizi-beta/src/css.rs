//! Reading `tokens.css` the way a browser would for the few things the checks need: the custom
//! properties of a block, `var()` resolved through them, a length in pixels and a colour's
//! contrast ratio.
//!
//! This is not a CSS parser. It reads the shape `tokens.css` is generated in (one declaration per
//! `--name: value;`, blocks opened by a selector or an at-rule) and says "not computed" for
//! anything else, such as `color-mix()`, rather than guess.

use std::collections::BTreeMap;

/// The custom properties declared directly in one block, in file order of first declaration.
pub type Vars = BTreeMap<String, String>;

/// The custom properties of every block whose header equals `header`, merged in file order. A
/// block's header is its selector or at-rule, whitespace squashed; a nested block's header is its
/// parents' and its own joined with ` > `, so `@media (min-width: 48rem) > :root` is not `:root`.
#[must_use]
pub fn block_vars(css: &str, header: &str) -> Vars {
    let mut out = Vars::new();
    for (head, body) in blocks(css) {
        if head == header {
            for (name, value) in declarations(&body) {
                out.insert(name, value);
            }
        }
    }
    out
}

/// Every block as `(header, direct body)`. A nested block's text is left out of its parent's body.
fn blocks(css: &str) -> Vec<(String, String)> {
    let css = strip_comments(css);
    let mut out = Vec::new();
    // A stack of (header, body so far).
    let mut stack: Vec<(String, String)> = Vec::new();
    let mut pending = String::new();
    for ch in css.chars() {
        match ch {
            '{' => {
                let own = squash(&pending);
                pending.clear();
                let head = match stack.last() {
                    Some((parent, _)) => format!("{parent} > {own}"),
                    None => own,
                };
                stack.push((head, String::new()));
            }
            '}' => {
                if let Some((head, mut body)) = stack.pop() {
                    body.push_str(&pending);
                    pending.clear();
                    out.push((head, body));
                }
            }
            _ => {
                pending.push(ch);
                // A finished declaration belongs to the block it was written in.
                if ch == ';' {
                    if let Some((_, body)) = stack.last_mut() {
                        body.push_str(&pending);
                    }
                    pending.clear();
                }
            }
        }
    }
    out
}

fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        match rest[start + 2..].find("*/") {
            Some(end) => rest = &rest[start + 2 + end + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `--name: value;` declarations of a body, whitespace squashed.
fn declarations(body: &str) -> Vec<(String, String)> {
    body.split(';')
        .filter_map(|decl| {
            let decl = decl.trim();
            let name = decl.strip_prefix("--")?;
            let (name, value) = name.split_once(':')?;
            Some((format!("--{}", name.trim()), squash(value)))
        })
        .collect()
}

/// `value` with every `var(--x)` and `var(--x, fallback)` replaced through `vars`, at most eight
/// levels deep. `None` when a name is missing and has no fallback.
#[must_use]
pub fn resolve(value: &str, vars: &Vars) -> Option<String> {
    let mut current = value.trim().to_owned();
    for _ in 0..8 {
        let Some(start) = current.find("var(") else {
            return Some(current);
        };
        let inner_start = start + 4;
        let end = matching_paren(&current, inner_start)?;
        let inner = current[inner_start..end].trim();
        let (name, fallback) = match inner.split_once(',') {
            Some((name, fallback)) => (name.trim(), Some(fallback.trim())),
            None => (inner, None),
        };
        let replacement = vars.get(name).map(String::as_str).or(fallback)?.to_owned();
        current = format!(
            "{}{}{}",
            &current[..start],
            replacement,
            &current[end + 1..]
        );
    }
    None
}

fn matching_paren(text: &str, from: usize) -> Option<usize> {
    let mut depth = 1usize;
    for (i, ch) in text[from..].char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(from + i);
                }
            }
            _ => {}
        }
    }
    None
}

/// A length in CSS pixels: `px`, `rem` and `em` (16px), or a bare number (a ratio). `None` for
/// anything else.
#[must_use]
pub fn px(value: &str) -> Option<f64> {
    let value = value.trim();
    if let Some(n) = value.strip_suffix("rem") {
        return n.trim().parse::<f64>().ok().map(|n| n * 16.0);
    }
    if let Some(n) = value.strip_suffix("em") {
        return n.trim().parse::<f64>().ok().map(|n| n * 16.0);
    }
    if let Some(n) = value.strip_suffix("px") {
        return n.trim().parse::<f64>().ok();
    }
    value.parse::<f64>().ok()
}

/// A `#rgb` or `#rrggbb` colour as 0–255 channels. `None` for any other notation.
#[must_use]
pub fn hex(value: &str) -> Option<[u8; 3]> {
    let digits = value.trim().strip_prefix('#')?;
    let expanded: String = match digits.len() {
        3 => digits.chars().flat_map(|c| [c, c]).collect(),
        6 => digits.to_owned(),
        _ => return None,
    };
    let channel = |i: usize| u8::from_str_radix(&expanded[i..i + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

/// WCAG 2 relative luminance.
fn luminance(rgb: [u8; 3]) -> f64 {
    let lin = |c: u8| {
        let c = f64::from(c) / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(rgb[0]) + 0.7152 * lin(rgb[1]) + 0.0722 * lin(rgb[2])
}

/// The WCAG 2 contrast ratio of two colours, 1 to 21.
#[must_use]
pub fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CSS: &str = "/* x { --no: 1; } */
:root {
  --a: #000;
  --b: var(
    --a
  );
  --c: var(--missing, #fff);
  --gap: 0.5625rem;
}
@media (min-width: 64rem) {
  :root { --gap: 1rem; }
}";

    #[test]
    fn reads_a_block_and_resolves_var_chains() {
        let vars = block_vars(CSS, ":root");
        assert_eq!(vars.get("--no"), None);
        assert_eq!(resolve("var(--b)", &vars).as_deref(), Some("#000"));
        assert_eq!(resolve("var(--c)", &vars).as_deref(), Some("#fff"));
        assert_eq!(px(&vars["--gap"]), Some(9.0));
        assert_eq!(resolve("var(--nothing)", &vars), None);
    }

    #[test]
    fn nested_blocks_keep_their_own_header() {
        let vars = block_vars(CSS, ":root");
        assert_eq!(vars.get("--gap").map(String::as_str), Some("0.5625rem"));
        let wide = block_vars(CSS, "@media (min-width: 64rem) > :root");
        assert_eq!(wide.get("--gap").map(String::as_str), Some("1rem"));
    }

    #[test]
    fn contrast_matches_wcag() {
        let ratio = contrast([0, 0, 0], [255, 255, 255]);
        assert!((ratio - 21.0).abs() < 1e-9);
        assert_eq!(hex("#fff"), Some([255, 255, 255]));
        assert_eq!(hex("rgb(0 0 0)"), None);
    }
}
