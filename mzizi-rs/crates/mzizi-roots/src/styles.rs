//! The styles of the components in this crate, from the same files that React and Astro apps get:
//! `styles/pattern/` in the registry, built with Lightning CSS.
//!
//! A component renders `data-slot` and `data-state`, and needs the sheet that draws those. Some also
//! write utility classes (the `tailwind` feature), and for those the sheet has a plain rule for each
//! class, so they have their look in an app with no Tailwind. Serve the one for what you use:
//!
//! ```
//! use mzizi_roots::styles;
//!
//! // A whole set, the one `mz add payments` names.
//! let css = styles::for_set("payments").unwrap();
//! assert!(css.contains("--background"));
//!
//! // Or only some parts.
//! let less = styles::for_parts(&["payment-status"]).unwrap();
//! assert!(less.len() <= css.len());
//! ```
//!
//! Some parts have no sheet yet: [`BARE`] names them. Asking for one gives the values and the floor, and
//! the part shows with the browser's own look.
//!
//! To use your own look, leave this module out, or serve only the `tokens` and `floor` sheets: `floor`
//! holds the sizes and spaces that keep a part usable, and `tokens` the values.

#[rustfmt::skip]
mod generated;

pub use generated::{BARE, PARTS, SETS, SHEETS};

/// What every part needs, whichever it is.
const BASE: [&str; 3] = ["tokens", "floor", "mzizi-theme"];

fn find<T: Copy>(table: &[(&str, T)], name: &str) -> Option<T> {
    table.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

/// One stylesheet by name, such as `tokens` or `mzizi-payment`.
pub fn sheet(name: &str) -> Option<&'static str> {
    find(SHEETS, name)
}

/// The stylesheet for these parts: the values, the floor, the look, and each part's own sheet once.
///
/// # Errors
///
/// The name of the first part that this crate does not have.
pub fn for_parts<'a>(parts: &[&'a str]) -> Result<String, &'a str> {
    let mut wanted: Vec<&str> = BASE.to_vec();
    for part in parts {
        wanted.extend(find(PARTS, part).ok_or(*part)?);
    }
    Ok(SHEETS
        .iter()
        .filter(|(name, _)| wanted.contains(name))
        .map(|(_, css)| *css)
        .collect())
}

/// The stylesheet for a set (`payments`), or `None` when this crate has no part of it.
pub fn for_set(name: &str) -> Option<String> {
    for_parts(find(SETS, name)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_and_set_has_its_styles_and_each_sheet_comes_once() {
        for (part, sheets) in PARTS {
            let css = for_parts(&[part]).unwrap();
            let each = BASE.iter().chain(*sheets).map(|name| sheet(name).unwrap());
            assert_eq!(css, each.collect::<String>(), "{part}");
        }
        for (set, parts) in SETS {
            assert_eq!(for_set(set).unwrap(), for_parts(parts).unwrap(), "{set}");
        }
        for part in BARE {
            assert!(find(PARTS, part).unwrap().is_empty(), "{part}");
        }
        assert!(SETS.iter().any(|(n, p)| *n == "payments" && p.len() == 5));
    }

    #[cfg(feature = "tailwind")]
    #[test]
    fn every_class_a_part_writes_has_a_rule() {
        use crate::components::input;
        let html = input::render(&input::RenderProps::default());
        let classes = html.split_once("class=\"").unwrap().1;
        let css = for_parts(&["input"]).unwrap();
        for class in classes.split_once('"').unwrap().0.split(' ') {
            let rule: String = class
                .chars()
                .flat_map(|c| {
                    let plain = c.is_ascii_alphanumeric() || c == '-' || c == '_';
                    (!plain).then_some('\\').into_iter().chain([c])
                })
                .collect();
            assert!(css.contains(&format!(".{rule}")), "{class}");
        }
    }

    #[test]
    fn a_part_that_is_not_here_is_named() {
        assert_eq!(for_parts(&["card", "nope"]), Err("nope"));
        assert_eq!(for_set("nope"), None);
        assert!(sheet("tokens").unwrap().starts_with(":root"));
    }
}
