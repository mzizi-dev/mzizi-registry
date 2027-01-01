//! The parts of the Actions, Forms and Feedback families, rendered from the states their contracts
//! declare (`contracts/ui`, and `contracts/app/notice`). `contracts.rs` holds that markup to the
//! contracts and `components.rs` to its goldens.

use mzizi_core::date::{Date, Month};
use mzizi_core::feedback::notification::Kind;
use mzizi_core::feedback::toasts;
use mzizi_core::forms::{calendar as dates, rating as stars};
use mzizi_roots::components::{
    alert_banner, app_notice, calendar, checkbox, create_listing, empty, empty_state, filter_bar,
    mzizi_calendar, notification_item, progress, radio_group, rating, select, sonner, spinner,
    switch, textarea, theme_toggle, toggle, toggle_group,
};
use mzizi_roots::node::Node;
use serde_json::Value;

/// The registry builds [`render`] draws, each with its contract.
pub const RENDERED: &[(&str, &str)] = &[
    ("app-notice", "app/notice"),
    ("calendar", "ui/calendar"),
    ("checkbox", "ui/checkbox"),
    ("empty", "ui/empty"),
    ("filter-bar", "ui/filter-bar"),
    ("mzizi-alert-banner", "ui/alert-banner"),
    ("mzizi-calendar", "ui/mzizi-calendar"),
    ("mzizi-create-listing", "ui/create-listing"),
    ("mzizi-empty-state", "ui/empty-state"),
    ("mzizi-notification-item", "ui/notification-item"),
    ("progress", "ui/progress"),
    ("radio-group", "ui/radio-group"),
    ("rating", "ui/rating"),
    ("select", "ui/select"),
    ("sonner", "ui/sonner"),
    ("spinner", "ui/spinner"),
    ("switch", "ui/switch"),
    ("textarea", "ui/textarea"),
    ("theme-toggle", "ui/theme-toggle"),
    ("toggle", "ui/toggle"),
    ("toggle-group", "ui/toggle-group"),
];

/// A state's props, read by name.
struct Given<'a>(&'a Value);

impl Given<'_> {
    fn text(&self, name: &str) -> Option<String> {
        self.0[name].as_str().map(str::to_owned)
    }
    fn or(&self, name: &str, own: impl Into<String>) -> String {
        self.text(name).unwrap_or_else(|| own.into())
    }
    fn must(&self, name: &str) -> String {
        self.text(name).unwrap_or_else(|| panic!("no `{name}`"))
    }
    fn is(&self, name: &str) -> bool {
        self.0[name] == true
    }
    fn says(&self, name: &str, word: &str) -> bool {
        self.0[name] == word
    }
    fn number(&self, name: &str) -> Option<u32> {
        self.0[name].as_u64().map(|n| u32::try_from(n).unwrap())
    }
    fn list<T>(&self, name: &str, one: impl Fn(Given) -> T) -> Vec<T> {
        let all = self.0[name].as_array();
        all.map_or_else(Vec::new, |all| all.iter().map(|v| one(Given(v))).collect())
    }
    /// One text or a list of them.
    fn texts(&self, name: &str) -> Vec<String> {
        match &self.0[name] {
            Value::String(one) => vec![one.clone()],
            _ => self.list(name, |v| v.0.as_str().unwrap().to_owned()),
        }
    }
    fn pairs(&self, name: &str) -> Vec<(String, String)> {
        let all = self.0[name].as_object().into_iter().flatten();
        all.map(|(k, v)| (k.clone(), v.as_str().unwrap().to_owned()))
            .collect()
    }
    fn level(&self) -> u8 {
        self.number("level").map_or(2, |n| n as u8)
    }
    fn of(&self, name: &str) -> Given<'_> {
        Given(&self.0[name])
    }
}

/// What a state puts in its default slot, as the element it stands for.
fn slot(state: &Value) -> Vec<Node> {
    let Some(html) = state["slots"]["default"].as_str() else {
        return vec![];
    };
    vec![match html {
        "<a href='/events'>Find an event</a>" => Node::element(
            "a",
            &[("href", "/events")],
            vec![Node::text("Find an event")],
        ),
        "<p>Two events on Saturday</p>" => {
            Node::element("p", &[], vec![Node::text("Two events on Saturday")])
        }
        _ => Node::element(
            "div",
            &[("data-slot", "form-section")],
            vec![
                Node::element("label", &[("data-slot", "label"), ("for", "name")], vec![Node::text("Name")]),
                Node::element("input", &[("data-slot", "input"), ("id", "name"), ("name", "name")], vec![]),
            ],
        ),
    }]
}

fn month_labels(p: &Given) -> calendar::Labels {
    let own = calendar::Labels::default();
    calendar::Labels {
        previous: p.of("labels").or("previous", own.previous),
        next: p.of("labels").or("next", own.next),
    }
}

/// Render one state (`{ "props": …, "slots": … }`) of a part, or `None` for any other.
#[allow(clippy::too_many_lines)] // one arm for each part
pub fn render(registry: &str, state: &Value) -> Option<String> {
    let none = Value::Object(serde_json::Map::new());
    let p = &Given(state.get("props").unwrap_or(&none));
    let core = || mzizi_core::json::parse(&p.0.to_string()).expect("JSON");
    let day = |name: &str| p.text(name).and_then(|d| Date::parse(&d));
    let month = p.text("month").and_then(|m| Month::parse(&m));
    Some(match registry {
        "app-notice" => app_notice::render(&app_notice::RenderProps {
            title: p.must("title"),
            summary: p.text("summary"),
            icon: p.or("icon", "user"),
            action: p.text("action"),
            action_label: p.text("actionLabel"),
            href: p.text("href"),
            hidden: p.is("hidden"),
            id: p.or("id", "notice"),
        }),
        "toggle" => toggle::render(&toggle::RenderProps {
            label: p.must("label"),
            name: p.must("name"),
            value: p.text("value"),
            on: p.is("on"),
            icon: p.text("icon"),
            hide_label: p.is("hideLabel"),
            variant: if p.says("variant", "outline") {
                toggle::ToggleVariant::Outline
            } else {
                toggle::ToggleVariant::Default
            },
            size: toggle_size(p),
            disabled: p.is("disabled"),
        }),
        "toggle-group" => toggle_group::render(&toggle_group::RenderProps {
            legend: p.must("legend"),
            name: p.must("name"),
            options: p.list("options", |o| toggle_group::ToggleOption {
                value: o.must("value"),
                label: o.must("label"),
                icon: o.text("icon"),
                disabled: o.is("disabled"),
            }),
            value: p.texts("value"),
            multiple: p.says("type", "multiple"),
            show_legend: p.is("showLegend"),
            vertical: p.says("orientation", "vertical"),
            size: toggle_size(p),
            disabled: p.is("disabled"),
        }),
        "theme-toggle" => {
            let own = theme_toggle::Labels::default();
            let labels = p.of("labels");
            theme_toggle::render(&theme_toggle::RenderProps {
                theme: theme_toggle::Theme::parse(&p.or("theme", "system")),
                action: p.must("action"),
                name: p.text("name"),
                back: p.text("back"),
                labels: theme_toggle::Labels {
                    system: labels.or("system", own.system),
                    light: labels.or("light", own.light),
                    dark: labels.or("dark", own.dark),
                },
            })
        }
        "checkbox" => checkbox::render(&checkbox::RenderProps {
            label: p.must("label"),
            name: p.must("name"),
            value: p.text("value"),
            checked: p.is("checked"),
            mixed: p.text("mixed"),
            hide_label: p.is("hideLabel"),
            hint: p.text("hint"),
            error: p.text("error"),
            required: p.is("required"),
            disabled: p.is("disabled"),
            id: p.text("id"),
        }),
        "switch" => switch::render(&switch::RenderProps {
            label: p.must("label"),
            name: p.must("name"),
            value: p.text("value"),
            on: p.is("on"),
            hide_label: p.is("hideLabel"),
            hint: p.text("hint"),
            error: p.text("error"),
            size: if p.says("size", "sm") {
                switch::SwitchSize::Sm
            } else {
                switch::SwitchSize::Default
            },
            disabled: p.is("disabled"),
            id: p.text("id"),
        }),
        "radio-group" => radio_group::render(&radio_group::RenderProps {
            legend: p.must("legend"),
            name: p.must("name"),
            options: p.list("options", |o| radio_group::RadioOption {
                value: o.must("value"),
                label: o.must("label"),
                note: o.text("note"),
                icon: o.text("icon"),
                disabled: o.is("disabled"),
            }),
            value: p.text("value"),
            empty: p.text("empty"),
            hint: p.text("hint"),
            error: p.text("error"),
            hide_legend: p.is("hideLegend"),
            horizontal: p.says("orientation", "horizontal"),
            required: p.is("required"),
            disabled: p.is("disabled"),
            id: p.text("id"),
        }),
        "select" => {
            let option = |o: Given| select::SelectOption {
                value: o.must("value"),
                label: o.must("label"),
                disabled: o.is("disabled"),
            };
            select::render(&select::RenderProps {
                id: p.must("id"),
                name: p.text("name"),
                options: p.list("options", |o| {
                    if o.0["options"].is_array() {
                        select::SelectEntry::Group {
                            label: o.must("label"),
                            options: o.list("options", option),
                        }
                    } else {
                        select::SelectEntry::One(option(o))
                    }
                }),
                value: p.text("value"),
                placeholder: p.text("placeholder"),
                label: p.text("label"),
                size: if p.says("size", "sm") {
                    select::SelectSize::Sm
                } else {
                    select::SelectSize::Default
                },
                required: p.is("required"),
                disabled: p.is("disabled"),
                invalid: p.is("invalid"),
                described_by: p.text("describedBy"),
            })
        }
        "textarea" => textarea::render(&textarea::RenderProps {
            id: p.must("id"),
            name: p.text("name"),
            value: p.or("value", ""),
            rows: p.number("rows").unwrap_or(3),
            placeholder: p.text("placeholder"),
            label: p.text("label"),
            maxlength: p.number("maxlength"),
            required: p.is("required"),
            disabled: p.is("disabled"),
            readonly: p.is("readonly"),
            invalid: p.is("invalid"),
            described_by: p.text("describedBy"),
        }),
        "rating" => rating::render(&rating::RenderProps {
            name: p.text("name"),
            legend: p.or("legend", "Rating"),
            show_value: p.is("showValue"),
            size: match p.0["size"].as_str() {
                Some("sm") => rating::RatingSize::Sm,
                Some("lg") => rating::RatingSize::Lg,
                _ => rating::RatingSize::Default,
            },
            required: p.is("required"),
            disabled: p.is("disabled"),
            ..rating::RenderProps::new(stars::props(&core()).expect("props"))
        }),
        "filter-bar" => {
            let own = filter_bar::Labels::default();
            let labels = p.of("labels");
            filter_bar::render(&filter_bar::RenderProps {
                legend: p.must("legend"),
                name: p.must("name"),
                options: p.list("options", |o| filter_bar::FilterOption {
                    value: o.must("value"),
                    label: o.must("label"),
                    count: o.number("count"),
                    icon: o.text("icon"),
                    disabled: o.is("disabled"),
                }),
                value: p.texts("value"),
                single: p.says("type", "single"),
                action: p.text("action"),
                keep: p.pairs("keep"),
                clear_href: p.text("clearHref"),
                found: p.text("found"),
                labels: filter_bar::Labels {
                    all: labels.or("all", own.all),
                    apply: labels.or("apply", own.apply),
                    clear: labels.or("clear", own.clear),
                },
            })
        }
        "calendar" => calendar::render(&calendar::RenderProps {
            month,
            chosen: day("chosen"),
            legend: p.or("legend", "Date"),
            name: p.or("name", "date"),
            hint: p.text("hint"),
            error: p.text("error"),
            required: p.is("required"),
            labels: month_labels(p),
            id: p.text("id"),
            ..calendar::RenderProps::new(dates::props(&core()).expect("props"))
        }),
        "mzizi-calendar" => mzizi_calendar::render(&mzizi_calendar::RenderProps {
            month,
            chosen: day("chosen"),
            title: p.or("title", "Calendar"),
            action: p.text("action"),
            keep: p.pairs("keep"),
            loading: p.is("loading"),
            error: p.text("error"),
            retry_href: p.text("retryHref"),
            retry_label: p.or("retryLabel", "Try again"),
            labels: month_labels(p),
            id: p.or("id", "calendar"),
            children: slot(state),
            ..mzizi_calendar::RenderProps::new(dates::props(&core()).expect("props"))
        }),
        "mzizi-create-listing" => {
            let own = create_listing::RenderProps::default();
            create_listing::render(&create_listing::RenderProps {
                title: p.must("title"),
                cancel_href: p.must("cancelHref"),
                cancel_label: p.or("cancelLabel", own.cancel_label),
                covers: p.list("covers", |c| create_listing::Cover {
                    value: c.must("value"),
                    label: c.must("label"),
                    tone: c.must("tone"),
                }),
                cover: p.text("cover"),
                cover_legend: p.or("coverLegend", own.cover_legend),
                photo: p.is("photo"),
                photo_label: p.or("photoLabel", own.photo_label),
                submit: p.or("submit", own.submit),
                sending: p.is("sending"),
                sending_label: p.or("sendingLabel", own.sending_label),
                disabled: p.is("disabled"),
                error: p.text("error"),
                action: p.text("action"),
                id: p.or("id", own.id),
                children: slot(state),
            })
        }
        "sonner" => {
            let own = sonner::RenderProps::default();
            sonner::render(&sonner::RenderProps {
                props: toasts::Props {
                    duration: p.number("duration").unwrap_or(own.props.duration),
                    limit: p.number("limit").unwrap_or(own.props.limit),
                },
                messages: p.list("messages", |m| sonner::Message {
                    kind: toasts::Kind::parse(&m.or("kind", "info")),
                    text: m.must("text"),
                    action: m.text("action"),
                }),
                label: p.or("label", own.label),
                close: p.or("close", own.close),
                core_src: p.text("coreSrc"),
            })
        }
        "spinner" => spinner::render(&spinner::RenderProps {
            label: p.or("label", "Loading"),
            show_label: p.is("showLabel"),
            size: match p.0["size"].as_str() {
                Some("sm") => spinner::SpinnerSize::Sm,
                Some("lg") => spinner::SpinnerSize::Lg,
                _ => spinner::SpinnerSize::Default,
            },
            decorative: p.is("decorative"),
        }),
        "progress" => progress::render(&progress::RenderProps {
            label: p.must("label"),
            value: p.0["value"].as_i64(),
            max: p.0["max"].as_i64().unwrap_or(100),
            text: p.text("text"),
            hide_label: p.is("hideLabel"),
            size: if p.says("size", "sm") {
                progress::ProgressSize::Sm
            } else {
                progress::ProgressSize::Default
            },
            id: p.or("id", "progress"),
        }),
        "empty" => empty::render(&empty::RenderProps {
            title: p.must("title"),
            message: p.text("message"),
            icon: p.text("icon"),
            level: p.level(),
            look: look(p),
            size: room(p),
            children: slot(state),
        }),
        "mzizi-empty-state" => {
            let action = |words: &str, to: &str| {
                p.text(words).map(|label| empty_state::EmptyAction {
                    label,
                    href: p.text(to),
                })
            };
            empty_state::render(&empty_state::RenderProps {
                title: p.must("title"),
                message: p.text("message"),
                icon: p.text("icon"),
                level: p.level(),
                look: look(p),
                size: room(p),
                action: action("action", "actionHref"),
                secondary: action("secondary", "secondaryHref"),
            })
        }
        "mzizi-alert-banner" => {
            let own = alert_banner::Labels::default();
            let labels = p.of("labels");
            alert_banner::render(&alert_banner::RenderProps {
                severity: *alert_banner::AlertSeverity::ALL
                    .iter()
                    .find(|s| p.says("severity", s.slug()))
                    .unwrap(),
                kind: p.must("type"),
                headline: p.must("headline"),
                description: p.text("description"),
                areas: p.texts("areas"),
                valid: p.text("valid"),
                instructions: p.text("instructions"),
                href: p.text("href"),
                details: p.or("details", "View details"),
                dismiss: p.text("dismiss"),
                dismiss_label: p.or("dismissLabel", "Dismiss"),
                labels: alert_banner::Labels {
                    watch: labels.or("watch", own.watch),
                    moderate: labels.or("moderate", own.moderate),
                    severe: labels.or("severe", own.severe),
                    areas: labels.or("areas", own.areas),
                },
            })
        }
        "mzizi-notification-item" => {
            use notification_item::ItemState;
            let own = notification_item::RenderProps::default();
            notification_item::render(&notification_item::RenderProps {
                kind: Kind::parse(&p.or("kind", "system")),
                title: p.or("title", ""),
                message: p.text("message"),
                time: p.text("time"),
                datetime: p.text("datetime"),
                read: p.is("read"),
                unread_label: p.or("unreadLabel", own.unread_label),
                actor: p.text("actor"),
                image: p.text("image"),
                href: p.text("href"),
                state: match p.0["state"].as_str() {
                    Some("failed") => ItemState::Failed,
                    Some("missing") => ItemState::Missing,
                    _ if p.is("loading") => ItemState::Loading,
                    _ => ItemState::Ready,
                },
                state_text: p.or("stateText", own.state_text),
            })
        }
        _ => return None,
    })
}

fn toggle_size(p: &Given) -> toggle::ToggleSize {
    if p.says("size", "sm") {
        toggle::ToggleSize::Sm
    } else {
        toggle::ToggleSize::Default
    }
}

fn look(p: &Given) -> empty::EmptyLook {
    if p.says("look", "card") {
        empty::EmptyLook::Card
    } else {
        empty::EmptyLook::Plain
    }
}

fn room(p: &Given) -> empty::EmptySize {
    if p.says("size", "compact") {
        empty::EmptySize::Compact
    } else {
        empty::EmptySize::Default
    }
}
