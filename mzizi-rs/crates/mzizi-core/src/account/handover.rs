//! Telling an account site who is signed in to an app, so that somebody who opens their account from
//! it does not sign in a second time. These are the rules; the app brings the sealing.
//!
//! 1. The account site sends the browser to the app's [`PATH`] with a `state` and a PKCE
//!    `code_challenge` (RFC 7636).
//! 2. If somebody is signed in there, the browser goes back with a code: [`grant`], sealed with the
//!    app's own secret for its own [`purpose`], for one minute and for that challenge.
//! 3. The account site sends the code back to the app itself, with the verifier only it has. The app
//!    unseals it, hashes the verifier, and answers what [`redeem`] gives.
//!
//! So no address holds a token anybody can read, a code somebody finds is no use without the
//! verifier, and a browser is sent to no site that is not on the app's list. There is no place here
//! for a refresh token.
//!
//! The account site has four things to do, or this is not safe:
//!
//! - It keeps the verifier and the `state` with the browser that asked, and refuses an answer whose
//!   `state` is not that browser's. Otherwise somebody could be signed in to an account that is not
//!   theirs.
//! - It refuses an answer whose `iss` is not the app it asked (RFC 9207). Otherwise one app that was
//!   broken into could collect sign-ins from others.
//! - Its callback answers with a redirect and `no-referrer`, loads nothing, and keeps its query out
//!   of logs: anybody can make a challenge of their own, and then has the verifier for the code it
//!   brings.
//! - It asks for the token on a server, never in a browser.
//!
//! An app brings what this crate has none of: AES-256-GCM with a fresh 12-byte nonce, its key made
//! from the secret, with [`purpose`] as the associated data. So a code opens as nothing else, and
//! nothing else opens as a code. It writes the code as base64url without padding, refuses one longer
//! than [`MAX_CODE`], and reads no body longer than [`MAX_BODY`]. `server-account-handover.ts` has
//! the same rules, and both are held to `handover.cases.json`.

use alloc::borrow::ToOwned;
use alloc::string::{String, ToString};
use alloc::vec;

use crate::json::{self, Json};

/// Where the account site asks: the browser with `GET`, the site with `POST`.
pub const PATH: &str = "/auth/account";
/// Where the browser goes back to on the account site.
pub const CALLBACK: &str = "/auth/callback/app";
/// How long a code lasts.
pub const CODE_SECONDS: i64 = 60;
/// A code holds an access token, so it is long. Much longer than this is not one.
pub const MAX_CODE: usize = 6000;
/// The longest body that can hold a code and its verifier, in bytes.
pub const MAX_BODY: usize = 8 * 1024;

/// What a code is sealed for: this, and this app, by its own origin. So it opens as nothing else, and
/// in no other app, even where two share a secret.
#[must_use]
pub fn purpose(app: &str) -> String {
    ["mzizi/account-handover/v1/", app].concat()
}

/// Whether this is an https origin as a browser writes one, with nothing after the host.
#[must_use]
pub fn is_origin(text: &str) -> bool {
    let Some(host) = text.strip_prefix("https://") else {
        return false;
    };
    let (host, port) = host
        .split_once(':')
        .map_or((host, "443"), |(host, port)| (host, port));
    let digits = (1..=5).contains(&port.len()) && port.bytes().all(|b| b.is_ascii_digit());
    digits
        && host.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

fn base64url(text: &str, from: usize, to: usize) -> bool {
    (from..=to).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Whether this can be a verifier. Checked before anything is opened.
#[must_use]
pub fn is_verifier(text: &str) -> bool {
    base64url(text, 43, 128)
}

/// What the account site asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    site: String,
    state: String,
    challenge: String,
}

impl Ask {
    /// The `site`, `state` and `code_challenge` of the query, or nothing for what an account site
    /// would not send. `sites` are the https origins a browser may be sent back to.
    #[must_use]
    pub fn read(site: &str, state: &str, challenge: &str, sites: &[&str]) -> Option<Self> {
        let good = sites.contains(&site)
            && is_origin(site)
            && base64url(state, 16, 128)
            // 32 bytes as base64url, which is what a SHA-256 hash is.
            && base64url(challenge, 43, 43);
        good.then(|| Self {
            site: site.to_owned(),
            state: state.to_owned(),
            challenge: challenge.to_owned(),
        })
    }

    /// Back to the account site: with a code, or without one when nobody is signed in. `app` is the
    /// app's own origin, which the site checks as `iss`.
    #[must_use]
    pub fn back(&self, app: &str, code: Option<&str>) -> String {
        // Origins and base64url, so nothing needs escaping.
        let (and, code) = code.map_or(("", ""), |code| ("&code=", code));
        [
            &self.site,
            CALLBACK,
            "?state=",
            &self.state,
            "&iss=",
            app,
            and,
            code,
        ]
        .concat()
    }
}

/// Who is signed in to the app, as the app knows them. It has no `Debug`, so no log shows the token.
#[derive(Clone, Copy)]
pub struct SignedIn<'a> {
    /// The access token they have now.
    pub access_token: &'a str,
    /// Their id at the identity provider.
    pub id: &'a str,
    /// Their email address.
    pub email: &'a str,
    /// Their first name, or nothing in it.
    pub first_name: &'a str,
    /// Their last name, or nothing in it.
    pub last_name: &'a str,
}

/// What to seal for this ask, as JSON. `now` is in seconds since 1970.
#[must_use]
pub fn grant(ask: &Ask, who: &SignedIn<'_>, now: i64) -> String {
    let name = |text: &str| match text {
        "" => Json::Null,
        text => text.into(),
    };
    Json::object(vec![
        ("challenge", ask.challenge.as_str().into()),
        ("exp", Json::Int(now + CODE_SECONDS)),
        (
            "answer",
            Json::object(vec![
                ("access_token", who.access_token.into()),
                (
                    "user",
                    Json::object(vec![
                        ("id", who.id.into()),
                        ("email", who.email.into()),
                        ("first_name", name(who.first_name)),
                        ("last_name", name(who.last_name)),
                    ]),
                ),
            ]),
        ),
    ])
    .to_string()
}

/// What the account site gets, as JSON, for whoever has the verifier while the code lasts.
///
/// `grant` is what the code held. `verifier_hash` is the SHA-256 hash, as base64url, of the verifier
/// that came with it, made here and never taken from the request. Both are hashes, so comparing them
/// tells nobody anything about the verifier.
#[must_use]
pub fn redeem(grant: &str, verifier_hash: &str, now: i64) -> Option<String> {
    let grant = json::parse(grant).ok()?;
    let mine =
        base64url(verifier_hash, 43, 43) && grant.get("challenge").text() == Some(verifier_hash);
    let answer = grant.get("answer");
    (mine && grant.get("exp").int()? > now && *answer != Json::Null).then(|| answer.to_string())
}
