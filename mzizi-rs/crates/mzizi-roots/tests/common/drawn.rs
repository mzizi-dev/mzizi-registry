//! Holds a component's markup to `tests/drawn/<component>/<state>.html` in the crate under test.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// The classes the cases pass in, as they are written.
const PASSED: &[&str] = &[
    "mt-2",
    "w-full",
    "h-10 w-full",
    "x",
    "y",
    "text-gold-text",
    "a&#38;b&#60;c&#62;d&#34;e&#39;f ünï",
];

/// The states a test has drawn, and the ones that came out different.
pub struct Drawn {
    root: PathBuf,
    seen: BTreeSet<String>,
    wrong: Vec<String>,
}

impl Drawn {
    pub fn new() -> Self {
        Self {
            root: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/drawn"),
            seen: BTreeSet::new(),
            wrong: Vec::new(),
        }
    }

    /// `html` is what `tests/drawn/<state>.html` holds, apart from the actions it names.
    pub fn is(&mut self, state: &str, html: &str) {
        assert!(self.seen.insert(state.to_owned()), "{state} is drawn twice");
        let path = self.root.join(format!("{state}.html"));
        let html = without_actions(html);
        if cfg!(not(feature = "tailwind")) {
            let drawn = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
            let (html, classes) = without_classes(&html);
            assert_eq!(html, without_classes(&drawn).0, "{state}");
            for class in classes {
                assert!(
                    PASSED.contains(&class.as_str()),
                    "{state} writes a class of its own: {class}"
                );
            }
            return;
        }
        if std::env::var_os("UPDATE_GOLDENS").is_some() {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, html).unwrap();
            return;
        }
        let drawn = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
        if html != drawn {
            let at = html
                .bytes()
                .zip(drawn.bytes())
                .take_while(|(a, b)| a == b)
                .count();
            let near = |s: &str| {
                let from = (0..=at.saturating_sub(60))
                    .rev()
                    .find(|&i| s.is_char_boundary(i))
                    .unwrap_or(0);
                s[from..].chars().take(160).collect::<String>()
            };
            self.wrong.push(format!(
                "{state}\n  was {}\n  now {}",
                near(&drawn),
                near(&html)
            ));
        }
    }

    /// Every state of these components was right, and every file under them was drawn.
    pub fn finish(self, components: &[&str]) {
        assert!(self.wrong.is_empty(), "\n{}", self.wrong.join("\n"));
        for component in components {
            for file in fs::read_dir(self.root.join(component)).unwrap() {
                let state = file.unwrap().path().file_stem().unwrap().to_owned();
                let name = format!("{component}/{}", state.to_string_lossy());
                assert!(self.seen.contains(&name), "nothing draws {name}");
            }
        }
    }
}

/// The markup without `data-on-<event>` and `data-arg`.
fn without_actions(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = [" data-on-", " data-arg=\""]
        .iter()
        .filter_map(|name| rest.find(name))
        .min()
    {
        out.push_str(&rest[..at]);
        let value = at + rest[at..].find("=\"").unwrap() + 2;
        rest = &rest[value + rest[value..].find('"').unwrap() + 1..];
    }
    out + rest
}

/// The markup without its `class` attributes, and what they held.
fn without_classes(html: &str) -> (String, Vec<String>) {
    let (mut out, mut classes, mut rest) = (String::with_capacity(html.len()), Vec::new(), html);
    while let Some((before, after)) = rest.split_once(" class=\"") {
        let (class, after) = after.split_once('"').unwrap();
        out.push_str(before);
        classes.push(class.to_owned());
        rest = after;
    }
    (out + rest, classes)
}
