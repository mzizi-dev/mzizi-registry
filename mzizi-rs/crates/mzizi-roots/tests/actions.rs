//! Every action a component names in its markup is one its `Action` reads, with what it is about.

#![cfg(all(feature = "ui", feature = "brand", feature = "shell"))]

use mzizi_roots::brand::*;
use mzizi_roots::components::device_code;
use mzizi_roots::shell::*;
use mzizi_roots::{Event, Node};

/// What a field holds in these tests.
const TYPED: &str = "typed";

/// Every action named in `nodes`, in order, as the event a browser would make of it.
fn actions<A>(nodes: &[Node], read: impl Fn(&Event<'_>) -> Option<A> + Copy) -> Vec<A> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            Node::Fragment(nodes) => out.extend(actions(nodes, read)),
            Node::Element {
                attrs, children, ..
            } => {
                let attr = |wanted: &str| attrs.iter().find(|(name, _)| name == wanted);
                for (_, action) in attrs
                    .iter()
                    .filter(|(name, _)| name.starts_with("data-on-"))
                {
                    let event = Event {
                        action,
                        arg: attr("data-arg").map_or("", |(_, arg)| arg),
                        value: TYPED,
                    };
                    out.push(read(&event).unwrap_or_else(|| panic!("nothing reads `{action}`")));
                }
                out.extend(actions(children, read));
            }
            Node::Text(_) | Node::Style(_) | Node::Slot(_) => {}
        }
    }
    out
}

macro_rules! acts {
    ($module:path, $props:expr, [$($action:ident $(($about:expr))?),* $(,)?]) => {{
        use $module as component;
        assert_eq!(
            actions(&[component::node(&$props)], component::Action::read),
            [$(component::Action::$action $(($about.to_owned()))?),*],
        );
        assert_eq!(component::Action::read(&Event::new("something-else")), None);
    }};
}

#[test]
fn brand_components() {
    acts!(
        mzizi_alert_banner,
        MziziAlertBannerProps {
            dismissible: true,
            details: true,
            ..MziziAlertBannerProps::new("Wind", AlertSeverity::Watch, "Wind")
        },
        [Dismiss, Details]
    );
    let label = |label: &str| EmptyStateAction {
        label: label.to_owned(),
    };
    acts!(
        mzizi_empty_state,
        MziziEmptyStateProps {
            action: Some(label("Create")),
            secondary: Some(label("Learn more")),
            ..MziziEmptyStateProps::new("Nothing here")
        },
        [Primary, Secondary]
    );
    let option = |id: &str| EscalationOption {
        id: id.to_owned(),
        label: id.to_owned(),
        description: None,
    };
    acts!(
        mzizi_escalation_card,
        MziziEscalationCardProps::new("Pay?", vec![option("yes"), option("no")]),
        [Choose("yes"), Choose("no")]
    );
    acts!(
        mzizi_hero_stat,
        MziziHeroStatProps {
            shareable: true,
            ..MziziHeroStatProps::new("Harare now", "24")
        },
        [Share]
    );
    let label = |label: &str| SuccessAction {
        label: label.to_owned(),
    };
    acts!(
        mzizi_success_screen,
        MziziSuccessScreenProps {
            primary_action: Some(label("Done")),
            secondary_action: Some(label("Receipt")),
            ..MziziSuccessScreenProps::default()
        },
        [Primary, Secondary]
    );
}

#[test]
fn shell_components() {
    use mzizi_bottom_nav::{BottomNavItem, BottomNavVariant, MziziBottomNavProps};
    for variant in [BottomNavVariant::Floating, BottomNavVariant::Docked] {
        acts!(
            mzizi_bottom_nav,
            MziziBottomNavProps {
                variant,
                ..MziziBottomNavProps::new(
                    ["home", "add", "me"]
                        .map(|id| BottomNavItem {
                            id: id.to_owned(),
                            is_fab: id == "add",
                            ..BottomNavItem::default()
                        })
                        .to_vec(),
                    "/",
                )
            },
            [Fab("add")]
        );
    }
    let item = |id: &str| mzizi_command_palette::CommandItem {
        id: id.to_owned(),
        label: id.to_owned(),
        description: None,
        category: None,
        shortcut: None,
        node: None,
    };
    acts!(
        mzizi_command_palette,
        mzizi_command_palette::MziziCommandPaletteProps {
            open: true,
            items: vec![item("home")],
            recent_items: vec![item("last")],
            ..Default::default()
        },
        [Close, Search(TYPED), Select("last"), Select("home")]
    );
    acts!(
        mzizi_connectivity_bar,
        mzizi_connectivity_bar::ConnectivityBarProps {
            state: mzizi_connectivity_bar::ConnectionState::Offline,
            retryable: true,
            ..Default::default()
        },
        [Retry]
    );
    let note = |id: &str| mzizi_notification_center::Notification {
        id: id.to_owned(),
        kind: mzizi_notification_center::NotificationKind::Alert,
        title: id.to_owned(),
        message: None,
        avatar: None,
        timestamp: String::new(),
        read: false,
        action: None,
    };
    acts!(
        mzizi_notification_center,
        mzizi_notification_center::MziziNotificationCenterProps {
            open: true,
            notifications: vec![note("a"), note("b")],
            ..Default::default()
        },
        [Close, MarkAllRead, Close, Dismiss("a"), Dismiss("b")]
    );
    let player = |is_playing| mzizi_persistent_player::MziziPersistentPlayerProps {
        track: Some(mzizi_persistent_player::MediaTrack {
            id: "1".to_owned(),
            title: "Nhemamusasa".to_owned(),
            artist: None,
            thumbnail: None,
            kind: mzizi_persistent_player::MediaKind::Audio,
        }),
        is_playing,
        ..Default::default()
    };
    acts!(
        mzizi_persistent_player,
        player(true),
        [Expand, Pause, Close]
    );
    acts!(
        mzizi_persistent_player,
        player(false),
        [Expand, Play, Close]
    );
    let toast = |id: &str| mzizi_toast_provider::ToastItem {
        id: id.to_owned(),
        kind: mzizi_toast_provider::ToastKind::Info,
        title: id.to_owned(),
        message: None,
        dismissible: true,
    };
    acts!(
        mzizi_toast_provider,
        mzizi_toast_provider::MziziToastProviderProps::new(vec![toast("a"), toast("b")]),
        [Dismiss("a"), Dismiss("b")]
    );
    acts!(
        mzizi_update_prompt,
        mzizi_update_prompt::UpdatePromptProps {
            visible: true,
            dismissible: true,
            ..Default::default()
        },
        [Update, Dismiss]
    );
}

#[test]
fn device_code_asks_for_a_new_code() {
    acts!(
        device_code,
        device_code::RenderProps {
            now: Some(2),
            ..device_code::RenderProps::new("a", "b", "c", 1)
        },
        [Refresh]
    );
}
