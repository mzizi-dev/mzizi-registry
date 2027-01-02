//! What an app says about a device, from its user agent: "Safari on iOS".
//!
//! Only a coarse label comes out: the system, the browser and the kind of device. Nothing here keeps
//! or gives back the user agent, and an IP address is never read. `device-info.ts` has the same
//! rules, and both are held to `device.cases.json`.

use alloc::string::String;

/// A longer user agent is cut here, so nobody can make this slow.
const MAX_UA: usize = 512;

/// The system a device runs, as `Sec-CH-UA-Platform` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    /// An iPhone or an iPad.
    Ios,
    /// Android.
    Android,
    /// A Mac, and an iPad that says it is one.
    MacOs,
    /// Windows.
    Windows,
    /// Linux.
    Linux,
    /// A Chromebook.
    ChromeOs,
    /// It does not say.
    Unknown,
}

impl Os {
    /// What a person reads.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ios => "iOS",
            Self::Android => "Android",
            Self::MacOs => "macOS",
            Self::Windows => "Windows",
            Self::Linux => "Linux",
            Self::ChromeOs => "Chrome OS",
            Self::Unknown => "Unknown",
        }
    }

    /// The system a browser's own hint names.
    fn hinted(platform: &str) -> Option<Self> {
        Some(match platform {
            "iOS" => Self::Ios,
            "Android" => Self::Android,
            "macOS" => Self::MacOs,
            "Windows" => Self::Windows,
            "Linux" => Self::Linux,
            "Chrome OS" | "Chromium OS" => Self::ChromeOs,
            _ => return None,
        })
    }

    fn read(ua: &Agent) -> Self {
        if ua.says_any(&["iphone", "ipad", "ipod"]) {
            Self::Ios
        } else if ua.says("android") {
            Self::Android
        } else if ua.has_word("CrOS") {
            // As it is written: "Microsoft" has these letters too.
            Self::ChromeOs
        } else if ua.says("windows") {
            Self::Windows
        } else if ua.says_any(&["macintosh", "mac os x"]) {
            Self::MacOs
        } else if ua.says_any(&["linux", "x11"]) {
            Self::Linux
        } else {
            Self::Unknown
        }
    }
}

/// The browser it was opened with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Browser {
    /// Safari.
    Safari,
    /// Chrome.
    Chrome,
    /// Firefox.
    Firefox,
    /// Edge.
    Edge,
    /// Opera.
    Opera,
    /// The browser on a Samsung phone.
    SamsungInternet,
    /// Another one, or an app.
    Other,
}

impl Browser {
    /// What a person reads.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Safari => "Safari",
            Self::Chrome => "Chrome",
            Self::Firefox => "Firefox",
            Self::Edge => "Edge",
            Self::Opera => "Opera",
            Self::SamsungInternet => "Samsung Internet",
            Self::Other => "Other",
        }
    }

    /// The id a push registration keeps for it.
    #[must_use]
    pub const fn web_platform(self) -> &'static str {
        match self {
            Self::Chrome => "web_chrome",
            Self::Firefox => "web_firefox",
            Self::Safari => "web_safari",
            _ => "web_other",
        }
    }

    fn read(ua: &Agent) -> Self {
        // In this order: most of these also say "Chrome" or "Safari".
        let named = |names: &[&str]| names.iter().any(|name| ua.text.contains(name));
        if named(&["Edg/", "EdgA/", "EdgiOS/"]) {
            Self::Edge
        } else if named(&["OPR/", "OPiOS/"]) {
            Self::Opera
        } else if named(&["SamsungBrowser/"]) {
            Self::SamsungInternet
        } else if named(&["Firefox/", "FxiOS/"]) {
            Self::Firefox
        } else if named(&["Chrome/", "CriOS/"]) {
            Self::Chrome
        } else if named(&["Safari/"]) && named(&["Version/"]) {
            Self::Safari
        } else {
            Self::Other
        }
    }
}

/// The kind of device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// A phone.
    Phone,
    /// A tablet.
    Tablet,
    /// A computer, or something that does not say.
    Desktop,
}

impl Form {
    /// What the app knows it by.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Phone => "phone",
            Self::Tablet => "tablet",
            Self::Desktop => "desktop",
        }
    }
}

/// What a browser says of itself beside its user agent (`Sec-CH-UA-Platform`, `Sec-CH-UA-Mobile`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hints<'a> {
    /// The system, without the quotes the header has.
    pub platform: Option<&'a str>,
    /// Whether it is a phone.
    pub mobile: Option<bool>,
}

/// What is known of a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Device {
    /// Its system.
    pub os: Os,
    /// Its browser.
    pub browser: Browser,
    /// What kind it is.
    pub form: Form,
}

impl Device {
    /// A coarse description of a user agent.
    #[must_use]
    pub fn read(user_agent: &str, hints: Hints<'_>) -> Self {
        let ua = Agent::new(user_agent);
        let os = hints
            .platform
            .and_then(Os::hinted)
            .unwrap_or_else(|| Os::read(&ua));
        let tablet = ua.says_any(&["ipad", "tablet"]);
        let form = if tablet {
            Form::Tablet
        } else if hints.mobile == Some(true) || ua.says_any(&["iphone", "ipod"]) {
            // The hint is right about a phone. It cannot say "tablet".
            Form::Phone
        } else if os == Os::Android {
            if ua.says("mobile") {
                Form::Phone
            } else {
                Form::Tablet
            }
        } else {
            Form::Desktop
        };
        Self {
            os,
            browser: Browser::read(&ua),
            form,
        }
    }

    /// "Safari on iOS", or as much of it as is known.
    #[must_use]
    pub fn label(self) -> String {
        match (self.browser, self.os) {
            (Browser::Other, Os::Unknown) => "Unknown device".into(),
            (browser, Os::Unknown) => browser.name().into(),
            (Browser::Other, os) => os.name().into(),
            (browser, os) => [browser.name(), " on ", os.name()].concat(),
        }
    }
}

/// A user agent, as it is and in small letters.
struct Agent {
    text: String,
    small: String,
}

impl Agent {
    fn new(text: &str) -> Self {
        let text: String = text.chars().take(MAX_UA).collect();
        let small = text.to_ascii_lowercase();
        Self { text, small }
    }

    fn says(&self, what: &str) -> bool {
        self.small.contains(what)
    }

    fn says_any(&self, what: &[&str]) -> bool {
        what.iter().any(|one| self.says(one))
    }

    fn has_word(&self, word: &str) -> bool {
        self.text
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .any(|one| one == word)
    }
}
