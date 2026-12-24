//! The checks the beta site runs against Mzizi itself and against the pages it writes.
//!
//! Three kinds, each a list of [`Check`]:
//!
//! - **Tokens**: the Bundu floor and the contrast floor read from `tokens.css` (light, dark, and
//!   the desktop tier), and the pill shape of `[data-slot="button"]` in `mzizi-theme.css`.
//! - **Pages**: every page the build writes, held to the identity and the shell (one mineral
//!   strip with the seven minerals in order, the skip link, one `h1`, a language, the wordmark
//!   spelled `Mzizi`, every button a Mzizi button).
//! - **Suites**: results the CI run passes in (`--results`), such as the Roots contract tests and
//!   `mz floor`, one `name<TAB>pass|fail|skip<TAB>detail[<TAB>log path]` line each.

use crate::css::{Vars, block_vars, contrast, hex, px, resolve};

/// How a check came out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// It held.
    Pass,
    /// It did not hold.
    Fail,
    /// It could not be computed, or was not run.
    Skip,
    /// Known work not done yet, such as a Roots component with no Mzizi look in Rust.
    Gap,
}

impl Outcome {
    /// The word the checks page shows.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Fail => "Fail",
            Self::Skip => "Not run",
            Self::Gap => "Gap",
        }
    }

    /// The badge variant that shows it.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::Skip => "skip",
            Self::Gap => "gap",
        }
    }
}

/// One check and its result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    /// The group it belongs to, such as "Contrast, light".
    pub group: String,
    /// What was checked.
    pub name: String,
    /// How it came out.
    pub outcome: Outcome,
    /// The measured value and the floor, in words.
    pub detail: String,
    /// A path under the site, relative to its base, to the full output (a suite's log).
    pub log: Option<String>,
}

fn check(group: &str, name: &str, outcome: Outcome, detail: impl Into<String>) -> Check {
    Check {
        group: group.to_owned(),
        name: name.to_owned(),
        outcome,
        detail: detail.into(),
        log: None,
    }
}

/// The seven minerals, in strip order.
pub const MINERALS: [&str; 7] = [
    "cobalt",
    "tanzanite",
    "malachite",
    "gold",
    "terracotta",
    "sodalite",
    "copper",
];

/// The theme blocks of `tokens.css`: light is `:root`; dark is `:root` with the dark block over it.
#[must_use]
pub fn themes(tokens: &str) -> Vec<(&'static str, Vars)> {
    let light = block_vars(tokens, ":root");
    let mut dark = light.clone();
    dark.extend(block_vars(tokens, "[data-theme=\"dark\"]"));
    vec![("light", light), ("dark", dark)]
}

/// The desktop tier: `:root` with the fine-pointer block over it.
#[must_use]
pub fn desktop(tokens: &str) -> Vars {
    let mut vars = block_vars(tokens, ":root");
    let header = "@media (min-width: 64rem) and (pointer: fine) and (hover: hover) and (not (any-pointer: coarse)) > :root";
    vars.extend(block_vars(tokens, header));
    vars
}

fn color(vars: &Vars, name: &str) -> Option<[u8; 3]> {
    hex(&resolve(&format!("var({name})"), vars)?)
}

fn ratio_check(group: &str, vars: &Vars, fg: &str, bg: &str, floor: f64, what: &str) -> Check {
    let name = format!("{what}: {fg} on {bg}");
    match (color(vars, fg), color(vars, bg)) {
        (Some(a), Some(b)) => {
            let ratio = contrast(a, b);
            let outcome = if ratio + 1e-9 >= floor {
                Outcome::Pass
            } else {
                Outcome::Fail
            };
            check(
                group,
                &name,
                outcome,
                format!("{ratio:.2} : 1, floor {floor} : 1"),
            )
        }
        _ => check(
            group,
            &name,
            Outcome::Skip,
            "Not a plain hex colour after var() (for example color-mix), so not computed here",
        ),
    }
}

/// The contrast floor (7 body, 4.5 other text, 3 UI parts) in both themes.
#[must_use]
pub fn contrast_checks(tokens: &str) -> Vec<Check> {
    let mut out = Vec::new();
    for (theme, vars) in themes(tokens) {
        let group = format!("Contrast, {theme} theme");
        out.push(ratio_check(
            &group,
            &vars,
            "--text-primary",
            "--background",
            7.0,
            "Body text",
        ));
        out.push(ratio_check(
            &group,
            &vars,
            "--text-primary",
            "--card",
            7.0,
            "Body text on a card",
        ));
        out.push(ratio_check(
            &group,
            &vars,
            "--text-secondary",
            "--background",
            4.5,
            "Secondary text",
        ));
        out.push(ratio_check(
            &group,
            &vars,
            "--primary-foreground",
            "--primary",
            4.5,
            "Button label",
        ));
        for mineral in MINERALS {
            out.push(ratio_check(
                &group,
                &vars,
                &format!("--mineral-{mineral}"),
                "--background",
                3.0,
                "Mineral strip (UI part)",
            ));
        }
    }
    out
}

fn at_least(group: &str, name: &str, vars: &Vars, token: &str, floor: f64, unit: &str) -> Check {
    match resolve(&format!("var({token})"), vars)
        .as_deref()
        .and_then(px)
    {
        Some(value) => {
            let outcome = if value + 1e-9 >= floor {
                Outcome::Pass
            } else {
                Outcome::Fail
            };
            check(
                group,
                name,
                outcome,
                format!("{token} is {value}{unit}, floor {floor}{unit}"),
            )
        }
        None => check(
            group,
            name,
            Outcome::Skip,
            format!("{token} could not be read"),
        ),
    }
}

/// The Bundu floor as `tokens.css` states it, on touch and on a desktop.
#[must_use]
pub fn floor_checks(tokens: &str) -> Vec<Check> {
    let touch = block_vars(tokens, ":root");
    let desk = desktop(tokens);
    let mut out = Vec::new();
    for (tier, vars, hit, body) in [
        ("touch", &touch, 45.0, 17.0),
        ("desktop", &desk, 24.0, 15.0),
    ] {
        let group = format!("Bundu floor, {tier}");
        out.push(at_least(
            &group,
            "Hit region",
            vars,
            "--target-floor",
            hit,
            "px",
        ));
        out.push(at_least(&group, "Body text", vars, "--fs-body", body, "px"));
        out.push(at_least(
            &group,
            "Captions",
            vars,
            "--fs-caption",
            14.0,
            "px",
        ));
        out.push(at_least(
            &group,
            "Secondary text",
            vars,
            "--fs-small",
            14.0,
            "px",
        ));
        out.push(at_least(&group, "Body leading", vars, "--lh-body", 1.5, ""));
        out.push(at_least(&group, "Inset", vars, "--inset-floor", 14.0, "px"));
        out.push(at_least(
            &group,
            "Gap between controls",
            vars,
            "--space-control-between",
            9.0,
            "px",
        ));
        out.push(at_least(
            &group,
            "Gap floor",
            vars,
            "--gap-floor",
            7.0,
            "px",
        ));
    }
    out
}

/// The inside of a rule whose opening `{` has just been read, up to the `}` that closes it, nested
/// rules included. `None` when it never closes.
fn rule_body(rest: &str) -> Option<&str> {
    let mut depth = 1_usize;
    for (at, c) in rest.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&rest[..at]);
                }
            }
            _ => {}
        }
    }
    None
}

/// Buttons are always pills: `[data-slot="button"]` in `mzizi-theme.css` takes `--r-full`, and
/// the radius tokens a control reads resolve to a full radius.
#[must_use]
pub fn pill_checks(tokens: &str, theme_css: &str) -> Vec<Check> {
    let group = "Identity";
    let vars = block_vars(tokens, ":root");
    let mut out = Vec::new();
    let declared = theme_css
        .split("[data-slot=\"button\"] {")
        .nth(1)
        .and_then(rule_body)
        .and_then(|rule| rule.split("border-radius:").nth(1))
        .and_then(|rest| rest.split(';').next())
        .map(str::trim)
        .map(str::to_owned);
    match declared {
        Some(value) => {
            let resolved = resolve(&value, &vars).unwrap_or_default();
            let full = px(&resolved).is_some_and(|r| r >= 9999.0);
            out.push(check(
                group,
                "Buttons are pills",
                if full { Outcome::Pass } else { Outcome::Fail },
                format!("[data-slot=\"button\"] border-radius is {value} ({resolved})"),
            ));
        }
        None => out.push(check(
            group,
            "Buttons are pills",
            Outcome::Fail,
            "mzizi-theme.css sets no border-radius on [data-slot=\"button\"]",
        )),
    }
    for token in ["--r-button", "--r-control", "--r-badge", "--r-field"] {
        let resolved = resolve(&format!("var({token})"), &vars).unwrap_or_default();
        let full = px(&resolved).is_some_and(|r| r >= 9999.0);
        out.push(check(
            group,
            &format!("{token} is a pill"),
            if full { Outcome::Pass } else { Outcome::Fail },
            format!("{token} resolves to {resolved}"),
        ));
    }
    out
}

/// One page the build wrote, held to the identity and the shell.
#[must_use]
pub fn page_checks(path: &str, html: &str) -> Vec<Check> {
    let group = format!("Page {path}");
    let mut out = Vec::new();
    let mut push = |name: &str, ok: bool, detail: String| {
        out.push(check(
            &group,
            name,
            if ok { Outcome::Pass } else { Outcome::Fail },
            detail,
        ));
    };

    let strips = html.matches("data-slot=\"mineral-strip\"").count();
    push("One mineral strip", strips == 1, format!("{strips} found"));
    let order: Vec<usize> = MINERALS
        .iter()
        .filter_map(|m| html.find(&format!("data-mineral=\"{m}\"")))
        .collect();
    let in_order = order.len() == MINERALS.len() && order.windows(2).all(|w| w[0] < w[1]);
    push(
        "Seven minerals in strip order",
        in_order,
        format!(
            "{} of 7 found{}",
            order.len(),
            if in_order { ", in order" } else { "" }
        ),
    );
    push(
        "Skip link to the page",
        html.contains("data-slot=\"skip-link\" href=\"#main\""),
        "data-slot=\"skip-link\" targets #main".to_owned(),
    );
    let h1 = html.matches("<h1").count();
    push("One h1", h1 == 1, format!("{h1} found"));
    push(
        "Language set",
        html.contains("<html lang=\""),
        "<html lang>".to_owned(),
    );
    push(
        "Wordmark spelled Mzizi",
        html.contains("<span data-slot=\"brand-name\">Mzizi Beta</span>"),
        "brand-name reads \"Mzizi Beta\"".to_owned(),
    );
    let buttons = html.matches("<button").count();
    let shaped = html
        .matches("<button type=\"button\" data-slot=\"button\"")
        .count()
        + html.matches("data-slot=\"menu-trigger\"").count();
    push(
        "Every button is a Mzizi button",
        buttons == shaped,
        format!("{shaped} of {buttons} carry data-slot button or menu-trigger"),
    );
    out
}

/// Results a CI run passes in: `name<TAB>pass|fail|skip<TAB>detail[<TAB>log path]`, one per line.
/// A log path is kept only when it is a plain relative path (letters, digits, `-`, `_`, `.`, `/`,
/// no `..`).
#[must_use]
pub fn suite_results(text: &str) -> Vec<Check> {
    text.lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| {
            let mut parts = line.splitn(4, '\t');
            let name = parts.next().unwrap_or_default().trim();
            let outcome = match parts.next().unwrap_or_default().trim() {
                "pass" => Outcome::Pass,
                "fail" => Outcome::Fail,
                "gap" => Outcome::Gap,
                _ => Outcome::Skip,
            };
            let detail = parts.next().unwrap_or_default().trim();
            let log = parts.next().map(str::trim).filter(|p| {
                !p.is_empty()
                    && !p.contains("..")
                    && !p.starts_with('/')
                    && p.chars()
                        .all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c))
            });
            Check {
                log: log.map(str::to_owned),
                ..check("Test suites", name, outcome, detail)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suite_lines_parse() {
        let checks = suite_results(
            "# comment\nroots contracts\tpass\t42 passed\nmz floor\tfail\t2 findings\n",
        );
        assert_eq!(checks.len(), 2);
        assert_eq!(checks[0].outcome, Outcome::Pass);
        assert_eq!(checks[1].outcome, Outcome::Fail);
        assert_eq!(checks[1].detail, "2 findings");
    }

    #[test]
    fn a_page_without_a_strip_fails() {
        let checks = page_checks("/", "<html lang=\"en\"><h1>x</h1></html>");
        let strip = checks
            .iter()
            .find(|c| c.name == "One mineral strip")
            .unwrap();
        assert_eq!(strip.outcome, Outcome::Fail);
    }

    #[test]
    fn a_button_rule_with_no_radius_does_not_borrow_the_next_rules() {
        let tokens = ":root { --r-full: 9999px; }";
        let sheet = |button: &str| {
            format!(
                "[data-slot=\"button\"] {{ &:hover {{ opacity: 1; }} {button} }}\n\
                 [data-slot=\"badge\"] {{ border-radius: var(--r-full); }}"
            )
        };
        assert_eq!(pill_checks(tokens, &sheet(""))[0].outcome, Outcome::Fail);
        let with = sheet("border-radius: var(--r-full);");
        assert_eq!(pill_checks(tokens, &with)[0].outcome, Outcome::Pass);
    }
}
