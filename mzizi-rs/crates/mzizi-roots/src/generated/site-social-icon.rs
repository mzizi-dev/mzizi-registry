// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/site-social-icon.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SOCIAL ICON — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/site/social-icon.contract.json`, beside the Astro and React ones: a link
//! to somebody's profile elsewhere, with the mark of the place it is at. The place is read from the
//! address, so nobody has to choose it from a list, and a place that is not known is a globe.
//!
//! It carries no class: `styles/pattern/mzizi-site.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::kit::address;
use crate::node::{Node, el, render_to_string};

/// A place people have a profile at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    /// linkedin.com
    LinkedIn,
    /// x.com
    X,
    /// instagram.com
    Instagram,
    /// github.com
    GitHub,
    /// youtube.com
    YouTube,
    /// threads.net
    Threads,
    /// bsky.app
    Bluesky,
    /// facebook.com
    Facebook,
    /// tiktok.com
    TikTok,
    /// orcid.org
    Orcid,
    /// Any Mastodon server.
    Mastodon,
}

impl Platform {
    /// The place with this host, where it is one of them.
    #[must_use]
    pub fn of(host: &str) -> Option<Self> {
        Some(match host {
            "linkedin.com" | "lnkd.in" => Self::LinkedIn,
            "x.com" | "twitter.com" | "t.co" => Self::X,
            "instagram.com" => Self::Instagram,
            "github.com" => Self::GitHub,
            "youtube.com" | "youtu.be" => Self::YouTube,
            "threads.net" => Self::Threads,
            "bsky.app" => Self::Bluesky,
            "facebook.com" | "fb.me" => Self::Facebook,
            "tiktok.com" => Self::TikTok,
            "orcid.org" => Self::Orcid,
            // Every Mastodon server has a host of its own.
            _ if host.starts_with("mastodon.")
                || host.contains(".mastodon.")
                || host.ends_with(".social") =>
            {
                Self::Mastodon
            }
            _ => return None,
        })
    }

    /// The `data-social-platform` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::LinkedIn => "linkedin",
            Self::X => "x",
            Self::Instagram => "instagram",
            Self::GitHub => "github",
            Self::YouTube => "youtube",
            Self::Threads => "threads",
            Self::Bluesky => "bluesky",
            Self::Facebook => "facebook",
            Self::TikTok => "tiktok",
            Self::Orcid => "orcid",
            Self::Mastodon => "mastodon",
        }
    }

    /// Its name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::LinkedIn => "LinkedIn",
            Self::X => "X",
            Self::Instagram => "Instagram",
            Self::GitHub => "GitHub",
            Self::YouTube => "YouTube",
            Self::Threads => "Threads",
            Self::Bluesky => "Bluesky",
            Self::Facebook => "Facebook",
            Self::TikTok => "TikTok",
            Self::Orcid => "ORCID",
            Self::Mastodon => "Mastodon",
        }
    }

    /// Its mark, on a grid of 24. Instagram's is drawn with lines instead.
    const fn mark(self) -> &'static str {
        match self {
            Self::Instagram => "",
            Self::LinkedIn => {
                "M20.447 20.452h-3.554v-5.569c0-1.328-.027-3.037-1.852-3.037-1.853 0-2.136 1.445-2.136 2.939v5.667H9.351V9h3.414v1.561h.046c.477-.9 1.637-1.85 3.37-1.85 3.601 0 4.267 2.37 4.267 5.455v6.286zM5.337 7.433a2.062 2.062 0 01-2.063-2.065 2.062 2.062 0 112.063 2.065zm1.782 13.019H3.555V9h3.564v11.452zM22.225 0H1.771C.792 0 0 .774 0 1.729v20.542C0 23.227.792 24 1.771 24h20.451C23.2 24 24 23.227 24 22.271V1.729C24 .774 23.2 0 22.222 0h.003z"
            }
            Self::X => {
                "M18.244 2.25h3.308l-7.227 8.26 8.502 11.24H16.17l-5.214-6.817L4.99 21.75H1.68l7.73-8.835L1.254 2.25H8.08l4.713 6.231zm-1.161 17.52h1.833L7.084 4.126H5.117z"
            }
            Self::GitHub => {
                "M12 0c-6.626 0-12 5.373-12 12 0 5.302 3.438 9.8 8.207 11.387.599.111.793-.261.793-.577v-2.234c-3.338.726-4.033-1.416-4.033-1.416-.546-1.387-1.333-1.756-1.333-1.756-1.089-.745.083-.729.083-.729 1.205.084 1.839 1.237 1.839 1.237 1.07 1.834 2.807 1.304 3.492.997.107-.775.418-1.305.762-1.604-2.665-.305-5.467-1.334-5.467-5.931 0-1.311.469-2.381 1.236-3.221-.124-.303-.535-1.524.117-3.176 0 0 1.008-.322 3.301 1.23.957-.266 1.983-.399 3.003-.404 1.02.005 2.047.138 3.006.404 2.291-1.552 3.297-1.23 3.297-1.23.653 1.653.242 2.874.118 3.176.77.84 1.235 1.911 1.235 3.221 0 4.609-2.807 5.624-5.479 5.921.43.372.823 1.102.823 2.222v3.293c0 .319.192.694.801.576 4.765-1.589 8.199-6.086 8.199-11.386 0-6.627-5.373-12-12-12z"
            }
            Self::YouTube => {
                "M23.498 6.186a3.016 3.016 0 0 0-2.122-2.136C19.505 3.545 12 3.545 12 3.545s-7.505 0-9.377.505A3.017 3.017 0 0 0 .502 6.186C0 8.07 0 12 0 12s0 3.93.502 5.814a3.016 3.016 0 0 0 2.122 2.136c1.871.505 9.376.505 9.376.505s7.505 0 9.377-.505a3.015 3.015 0 0 0 2.122-2.136C24 15.93 24 12 24 12s0-3.93-.502-5.814zM9.545 15.568V8.432L15.818 12l-6.273 3.568z"
            }
            Self::Threads => {
                "M12.186 24h-.007c-3.581-.024-6.334-1.205-8.184-3.509C2.35 18.44 1.5 15.586 1.472 12.01v-.017c.03-3.579.879-6.43 2.525-8.482C5.845 1.205 8.6.024 12.18 0h.014c2.746.02 5.043.725 6.826 2.098 1.677 1.29 2.858 3.13 3.509 5.467l-2.04.569c-1.104-3.96-3.898-5.984-8.304-6.015-2.91.022-5.11.936-6.54 2.717C4.307 6.504 3.616 8.914 3.589 12c.027 3.086.718 5.496 2.057 7.164 1.43 1.781 3.631 2.695 6.54 2.717 2.623-.02 4.358-.631 5.8-2.045 1.647-1.613 1.618-3.593 1.09-4.798-.31-.71-.873-1.3-1.634-1.75-.192 1.352-.622 2.446-1.284 3.272-.886 1.102-2.14 1.704-3.73 1.79-1.202.065-2.361-.218-3.259-.801-1.063-.689-1.685-1.74-1.752-2.964-.065-1.19.408-2.285 1.33-3.082.88-.76 2.119-1.207 3.583-1.291a13.853 13.853 0 0 1 3.02.142c-.126-.742-.375-1.332-.75-1.757-.513-.586-1.308-.883-2.359-.89h-.029c-.844 0-1.992.232-2.721 1.32L7.734 7.847c.98-1.454 2.568-2.256 4.478-2.256h.044c3.194.02 5.097 1.975 5.287 5.388.108.046.216.094.32.143 1.49.7 2.58 1.761 3.154 3.07.797 1.82.871 4.79-1.548 7.158-1.85 1.81-4.094 2.628-7.277 2.65zm1.003-11.69c-.242 0-.487.007-.739.021-1.836.103-2.98.945-2.916 2.143.067 1.256 1.452 1.84 2.784 1.767 1.224-.065 2.818-.543 3.086-3.71a10.5 10.5 0 0 0-2.215-.221z"
            }
            Self::Bluesky => {
                "M12 10.8c-1.087-2.114-4.046-6.053-6.798-7.995C2.566.944 1.561 1.266.902 1.565.139 1.908 0 3.08 0 3.768c0 .69.378 5.65.624 6.479.815 2.736 3.713 3.66 6.383 3.364.136-.02.275-.039.415-.056-.138.022-.276.04-.415.056-3.912.58-7.387 2.005-2.83 7.078 5.013 5.19 6.87-1.113 7.823-4.308.953 3.195 2.05 9.271 7.733 4.308 4.267-4.308 1.172-6.498-2.74-7.078a8.741 8.741 0 0 1-.415-.056c.14.017.279.036.415.056 2.67.297 5.568-.628 6.383-3.364.246-.828.624-5.79.624-6.478 0-.69-.139-1.861-.902-2.206-.659-.298-1.664-.62-4.3 1.24C16.046 4.748 13.087 8.687 12 10.8Z"
            }
            Self::Mastodon => {
                "M23.193 7.88c0-5.207-3.412-6.733-3.412-6.733C18.062.357 15.108.027 12.041 0h-.076c-3.069.027-6.02.357-7.74 1.147 0 0-3.412 1.526-3.412 6.732 0 1.193-.023 2.619.015 4.13.124 5.092.934 10.11 5.641 11.355 2.17.574 4.034.695 5.535.612 2.722-.15 4.25-.972 4.25-.972l-.09-1.975s-1.945.613-4.13.539c-2.165-.074-4.449-.234-4.799-2.892a5.45 5.45 0 0 1-.048-.745s2.125.52 4.82.643c1.647.076 3.193-.097 4.762-.283 3.007-.36 5.626-2.216 5.956-3.913.52-2.673.477-6.521.477-6.521zm-4.024 6.704h-2.497V8.469c0-1.29-.541-1.944-1.628-1.944-1.2 0-1.802.776-1.802 2.312v3.349h-2.484v-3.35c0-1.535-.602-2.31-1.802-2.31-1.087 0-1.628.653-1.628 1.943v6.115H4.831V8.285c0-1.29.328-2.314.987-3.07.68-.757 1.57-1.146 2.674-1.146 1.278 0 2.246.491 2.886 1.474L12 6.585l.622-1.042c.64-.983 1.608-1.474 2.886-1.474 1.104 0 1.994.389 2.674 1.146.658.756.987 1.78.987 3.07z"
            }
            Self::Facebook => {
                "M24 12.073c0-6.627-5.373-12-12-12s-12 5.373-12 12c0 5.99 4.388 10.954 10.125 11.854v-8.385H7.078v-3.47h3.047V9.43c0-3.007 1.792-4.669 4.533-4.669 1.312 0 2.686.235 2.686.235v2.953H15.83c-1.491 0-1.956.925-1.956 1.874v2.25h3.328l-.532 3.47h-2.796v8.385C19.612 23.027 24 18.062 24 12.073z"
            }
            Self::TikTok => {
                "M19.59 6.69a4.83 4.83 0 0 1-3.77-4.25V2h-3.45v13.67a2.89 2.89 0 0 1-5.2 1.74 2.89 2.89 0 0 1 2.31-4.64 2.93 2.93 0 0 1 .88.13V9.4a6.84 6.84 0 0 0-1-.05A6.33 6.33 0 0 0 5.8 20.1a6.34 6.34 0 0 0 10.86-4.43v-7a8.16 8.16 0 0 0 4.77 1.52v-3.4a4.85 4.85 0 0 1-1.84-.1z"
            }
            Self::Orcid => {
                "M12 0C5.372 0 0 5.372 0 12s5.372 12 12 12 12-5.372 12-12S18.628 0 12 0zM7.369 4.378c.525 0 .947.431.947.947 0 .525-.422.947-.947.947-.525 0-.946-.422-.946-.947 0-.516.421-.947.946-.947zm-.722 3.038h1.444v10.041H6.647V7.416zm3.562 0h3.9c3.712 0 5.344 2.653 5.344 5.025 0 2.578-2.016 5.025-5.325 5.025h-3.919V7.416zm1.444 1.303v7.444h2.297c3.272 0 4.022-2.484 4.022-3.722 0-2.016-1.284-3.722-4.097-3.722h-2.222z"
            }
        }
    }
}

/// The host of an address, in small letters and without `www.`.
fn host(url: &str) -> Option<String> {
    let (_, rest) = url.split_once("://")?;
    let end = rest.find(['/', '?', '#', '\\']).unwrap_or(rest.len());
    let place = &rest[..end];
    let place = place.rsplit_once('@').map_or(place, |(_, place)| place);
    let place = place
        .split(':')
        .next()
        .unwrap_or(place)
        .to_ascii_lowercase();
    let place = place.strip_prefix("www.").unwrap_or(&place);
    (!place.is_empty()).then(|| place.to_owned())
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The profile's whole address.
    pub url: String,
    /// How large the mark is, in pixels. 18, unless it is given.
    pub size: Option<u32>,
    /// Its name, in place of the name of the place.
    pub label: Option<String>,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// `url` is missing, or `size` is not a count.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        url: given.need("url")?,
        size: given.count("size")?,
        label: given.some("label"),
    })
}

fn mark(platform: Option<Platform>, size: u32) -> Node {
    let svg = el("svg")
        .attr("width", size)
        .attr("height", size)
        .attr("viewBox", "0 0 24 24")
        .attr("aria-hidden", "true");
    let lines = |svg: crate::node::El| {
        svg.attr("fill", "none")
            .attr("stroke", "currentColor")
            .attr("stroke-width", "1.75")
            .attr("stroke-linecap", "round")
            .attr("stroke-linejoin", "round")
    };
    let path = |d: &str| el("path").attr("d", d);
    let line = |x1: &str, y1: &str, x2: &str, y2: &str| {
        el("line")
            .attr("x1", x1)
            .attr("y1", y1)
            .attr("x2", x2)
            .attr("y2", y2)
    };
    match platform {
        Some(Platform::Instagram) => lines(svg)
            .child(
                el("rect")
                    .attr("x", "2")
                    .attr("y", "2")
                    .attr("width", "20")
                    .attr("height", "20")
                    .attr("rx", "5")
                    .attr("ry", "5"),
            )
            .child(path("M16 11.37A4 4 0 1 1 12.63 8 4 4 0 0 1 16 11.37z"))
            .child(line("17.5", "6.5", "17.51", "6.5")),
        Some(platform) => svg
            .attr("fill", "currentColor")
            .child(path(platform.mark())),
        None => lines(svg)
            .child(
                el("circle")
                    .attr("cx", "12")
                    .attr("cy", "12")
                    .attr("r", "10"),
            )
            .child(line("2", "12", "22", "12"))
            .child(path(
                "M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z",
            )),
    }
    .into()
}

/// The link as a node tree. An address that would run a script, or is none, draws nothing.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let Some(href) = address(&props.url) else {
        return Node::empty();
    };
    let host = host(&props.url).unwrap_or_default();
    let platform = Platform::of(&host);
    let label = match (&props.label, platform) {
        (Some(label), _) => label.as_str(),
        (None, Some(platform)) => platform.name(),
        (None, None) if host.is_empty() => "External link",
        (None, None) => &host,
    };
    el("a")
        .attr("href", href)
        .attr("data-slot", "social-icon")
        .attr("target", "_blank")
        .attr("rel", "me noopener noreferrer")
        .attr("aria-label", label)
        .attr("title", label)
        .attr(
            "data-social-platform",
            platform.map_or("generic", Platform::slug),
        )
        .child(mark(platform, props.size.unwrap_or(18)))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/site/social-icon.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "social-icon"
  label is "LinkedIn"
  class contains "rounded-full"
  when mastodon label is "Mastodon"
  when generic label is "example.org"
  when labelled label is "Someone on GitHub"
  a "LinkedIn" min_height 36
end"#;
