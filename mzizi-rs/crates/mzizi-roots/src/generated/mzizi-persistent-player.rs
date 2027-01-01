// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/mzizi-persistent-player.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! NYUCHI PERSISTENT PLAYER — N7 shell, Mzizi Roots.
//!
//! The Rust sibling of `mzizi-persistent-player.tsx`: a mini-player pinned above the bottom
//! nav, sharing its contract — same `data-slot`, same play/pause/close controls.
//!
//! # Progress is clamped, unlike the `.tsx`
//!
//! The `.tsx` interpolates `${progress}%` into the bar's CSS width with no bound check, so an
//! out-of-range value (e.g. a stale duration calculation putting `progress` above 100 or below
//! 0) renders verbatim and overflows or underflows the track. Clamped here to `[0, 100]`.
//!
//! **The `.tsx` sibling still has this.**

use crate::event::Event;
use crate::node::{Node, el, render_to_string};

/// The kind of media a track represents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    /// Audio-only playback.
    Audio,
    /// Audio + video playback.
    Video,
    /// A live stream.
    Live,
}

/// The track currently loaded in the player.
#[derive(Clone, Debug, PartialEq)]
pub struct MediaTrack {
    /// Unique identifier.
    pub id: String,
    /// Track title.
    pub title: String,
    /// Optional artist/creator name.
    pub artist: Option<String>,
    /// Optional thumbnail image URL.
    pub thumbnail: Option<String>,
    /// The kind of media this track is.
    pub kind: MediaKind,
}

/// Clamps a progress percentage to `[0, 100]` — see the module docs for why.
pub fn clamp_progress(progress: f64) -> f64 {
    progress.clamp(0.0, 100.0)
}

const CONTROL: &str = "flex size-10 min-h-[48px] min-w-[48px] items-center justify-center rounded-full transition-colors hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary";
const CLOSE: &str = "flex size-10 min-h-[48px] min-w-[48px] items-center justify-center rounded-full transition-colors hover:bg-foreground/6";

/// What a person can do on the player. The markup names each one: see [`crate::event`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// The track's title was pressed: open the full player.
    Expand,
    /// Play was pressed.
    Play,
    /// Pause was pressed.
    Pause,
    /// The close button was pressed.
    Close,
}

impl Action {
    /// The action an event names, or `None` when it is not one of these.
    #[must_use]
    pub fn read(event: &Event<'_>) -> Option<Self> {
        Some(match event.action {
            "expand" => Self::Expand,
            "play" => Self::Play,
            "pause" => Self::Pause,
            "close" => Self::Close,
            _ => return None,
        })
    }
}

/// Props of this component.
#[derive(Debug, Clone, PartialEq)]
pub struct MziziPersistentPlayerProps {
    /// The currently loaded track, or `None` to render nothing.
    pub track: Option<MediaTrack>,
    /// Whether playback is active.
    pub is_playing: bool,
    /// Playback progress as a percentage.
    pub progress: f64,
}

impl Default for MziziPersistentPlayerProps {
    fn default() -> Self {
        Self {
            track: None,
            is_playing: false,
            progress: 0.0,
        }
    }
}

/// Mini-player pinned above the bottom nav, with play/pause and progress.
#[must_use]
pub fn node(props: &MziziPersistentPlayerProps) -> Node {
    let Some(track) = &props.track else {
        return Node::empty();
    };
    let progress = clamp_progress(props.progress);

    Node::from(
        el("div")
            .attr("data-slot", "mzizi-persistent-player")
            .attr(
                "data-portal",
                "https://mzizi.dev/components/mzizi-persistent-player",
            )
            .attr("role", "region")
            .attr("aria-label", format_args!("Now playing: {}", track.title))
            .class(
                "safe-area-bottom fixed right-0 bottom-16 left-0 z-30 \
                border-t border-border bg-card/95 backdrop-blur-sm",
            )
            .child(
                el("div").class("h-0.5 bg-muted").child(
                    el("div")
                        .class("h-full bg-primary transition-all")
                        .attr("style", format_args!("width: {progress}%")),
                ),
            )
            .child(
                el("div")
                    .class("flex items-center gap-3 px-4 py-2")
                    .child(
                        el("button")
                            .class("min-w-0 flex-1 text-left")
                            .on("click", "expand")
                            .child(
                                el("p")
                                    .class("truncate text-sm font-medium")
                                    .text(&track.title),
                            )
                            .child(track.artist.as_ref().map(|artist| {
                                el("p")
                                    .class("truncate text-xs text-muted-foreground")
                                    .text(artist)
                            })),
                    )
                    .child(
                        el("div")
                            .class("flex shrink-0 items-center gap-2")
                            .child(
                                el("button")
                                    .attr(
                                        "aria-label",
                                        if props.is_playing { "Pause" } else { "Play" },
                                    )
                                    .class(CONTROL)
                                    .on("click", if props.is_playing { "pause" } else { "play" })
                                    .child(if props.is_playing {
                                        Node::text("\u{23F8}")
                                    } else {
                                        Node::text("\u{25B6}")
                                    }),
                            )
                            .child(
                                el("button")
                                    .attr("aria-label", "Close player")
                                    .class(CLOSE)
                                    .on("click", "close")
                                    .text("\u{2715}"),
                            ),
                    ),
            ),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziPersistentPlayerProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_within_range_is_unchanged() {
        assert_eq!(clamp_progress(42.0), 42.0);
    }

    #[test]
    fn progress_above_100_is_clamped() {
        // The .tsx has no such guard: `style={{ width: `${progress}%` }}`
        // would render `width: 137%` verbatim, overflowing the track.
        assert_eq!(clamp_progress(137.0), 100.0);
    }

    #[test]
    fn negative_progress_is_clamped_to_zero() {
        assert_eq!(clamp_progress(-5.0), 0.0);
    }
}
