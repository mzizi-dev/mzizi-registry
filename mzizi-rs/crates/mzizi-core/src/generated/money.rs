// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/money.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MONEY — N2 library, Mzizi Roots.
//!
//! The Rust sibling of `money.ts`: an amount in integer minor units plus an ISO 4217 code, written
//! for a reader's locale. Nothing guesses a currency: the caller passes it, or the country the amount
//! is priced in ([`Currency::of_country`], where Zimbabwe is US dollars). An amount that has its own
//! keeps it, and nothing is converted. A [`Currency`] can only be three capital letters, so a [`Money`] is never malformed and
//! formatting it cannot fail.
//!
//! # Which locales it knows
//!
//! Rust has no `Intl`, and a full locale database would weigh more than a pay page. So this module
//! holds the rules of the locales in [`LOCALES`] and writes the same characters as `Intl` does for
//! them, which `tests/money.rs` holds to the case list the TypeScript suite runs too
//! (`__tests__/fixtures/money.cases.json`). For any other locale it writes the ISO code, a space
//! that does not break, groups of three with a thin space, and a point: `EUR 1 234.50`. That form
//! reads the same everywhere, where a comma or a point between groups does not.

use alloc::string::String;

/// An ISO 4217 currency code: three capital letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Currency([u8; 3]);

/// Codes whose minor unit is not two digits, from ISO 4217.
const DIGITS: &[(&str, u32)] = &[
    ("BHD", 3),
    ("BIF", 0),
    ("CLF", 4),
    ("CLP", 0),
    ("DJF", 0),
    ("GNF", 0),
    ("IQD", 3),
    ("ISK", 0),
    ("JOD", 3),
    ("JPY", 0),
    ("KMF", 0),
    ("KRW", 0),
    ("KWD", 3),
    ("LYD", 3),
    ("OMR", 3),
    ("PYG", 0),
    ("RWF", 0),
    ("TND", 3),
    ("UGX", 0),
    ("UYI", 0),
    ("UYW", 4),
    ("VND", 0),
    ("VUV", 0),
    ("XAF", 0),
    ("XOF", 0),
    ("XPF", 0),
];

/// The currency prices are set in, by country: a code, then the countries that use it, in ISO 3166's
/// two letters. From Unicode's CLDR 49, with two choices of our own. **Zimbabwe is US dollars**,
/// which is how prices are shown there (owner, 2027-01-02); CLDR puts ZWG first. Lesotho is its own
/// loti and not the rand beside it. `money.ts` has the same text, and a test holds the two together.
const COUNTRIES: &str = "AEDAE AFNAF ALLAL AMDAM AOAAO ARSAR AUDAUCCCXHMKINFNRTV AWGAW AZNAZ BAMBA BBDBB BDTBD BHDBH BIFBI BMDBM \
    BNDBN BOBBO BRLBR BSDBS BTNBT BWPBW BYNBY BZDBZ CADCA CDFCD CHFCHLI CLPCL CNYCN COPCO CRCCR CUPCU CVECV \
    CZKCZ DJFDJ DKKDKFOGL DOPDO DZDDZ EGPEG ERNER ETBET \
    EURADATAXBEBGBLCYDEEAEEESEUFIFRGFGPGRHRICIEITLTLULVMCMEMFMQMTNLPMPTRESISKSMTFVAXKYT FJDFJ FKPFK \
    GBPGBGGGSIMJETA GELGE GHSGH GIPGI GMDGM GNFGN GTQGT GYDGY HKDHK HNLHN HTGHT HUFHU IDRID ILSILPS INRIN \
    IQDIQ IRRIR ISKIS JMDJM JODJO JPYJP KESKE KGSKG KHRKH KMFKM KPWKP KRWKR KWDKW KYDKY KZTKZ LAKLA LBPLB \
    LKRLK LRDLR LSLLS LYDLY MADEHMA MDLMD MGAMG MKDMK MMKMM MNTMN MOPMO MRUMR MURMU MVRMV MWKMW MXNMX MYRMY \
    MZNMZ NADNA NGNNG NIONI NOKBVNOSJ NPRNP NZDCKNUNZPNTK OMROM PABPA PENPE PGKPG PHPPH PKRPK PLNPL PYGPY \
    QARQA RONRO RSDRS RUBRU RWFRW SARSA SBDSB SCRSC SDGSD SEKSE SGDSG SHPACSH SLESL SOSSO SRDSR SSPSS STNST \
    SYPSY SZLSZ THBTH TJSTJ TMTTM TNDTN TOPTO TRYTR TTDTT TWDTW TZSTZ UAHUA UGXUG \
    USDASBQDGECFMGUIOMHMPPRPWSVTCTLUMUSVGVIZW UYUUY UZSUZ VESVE VNDVN VUVVU WSTWS XAFCFCGCMGAGQTD \
    XCDAGAIDMGDKNLCMSVC XCGCWSX XOFBFBJCIGWMLNESNTG XPFNCPFWF YERYE ZARZA ZMWZM";

/// A country's two letters, in capitals, or nothing where they are not two letters.
fn two(country: &str) -> Option<[u8; 2]> {
    let bytes: [u8; 2] = country.trim().as_bytes().try_into().ok()?;
    bytes
        .iter()
        .all(u8::is_ascii_alphabetic)
        .then(|| bytes.map(|b| b.to_ascii_uppercase()))
}

/// The locale with the country in it where it names none: `en` in Zimbabwe is `en-ZW`. One that
/// names a country keeps it.
#[must_use]
pub fn locale_in(locale: &str, country: &str) -> String {
    let named = locale.split('-').enumerate().any(|(i, part)| {
        let region = part.len() == 2 && part.bytes().all(|b| b.is_ascii_alphabetic())
            || part.len() == 3 && part.bytes().all(|b| b.is_ascii_digit());
        part.len() == 1 || i > 0 && region
    });
    let region = two(country).filter(|_| Currency::of_country(country).is_some());
    let mut out = String::from(locale);
    if let (false, false, Some(region)) = (locale.is_empty(), named, region) {
        out.push('-');
        out.extend(region.iter().map(|b| *b as char));
    }
    out
}

impl Currency {
    /// The currency prices are set in in a country (`ZW` is `USD`), or `None` for letters that are
    /// no country. An amount that has its own currency keeps it: this is for one that has none.
    #[must_use]
    pub fn of_country(country: &str) -> Option<Self> {
        let country = two(country)?;
        COUNTRIES.split(' ').find_map(|row| {
            let (code, countries) = row.split_at(3);
            let used = countries.as_bytes().chunks(2).any(|c| c == country);
            used.then(|| Self::parse(code)).flatten()
        })
    }

    /// The currency a code names, or `None` when it is not three capital letters.
    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        let bytes: [u8; 3] = code.as_bytes().try_into().ok()?;
        bytes
            .iter()
            .all(u8::is_ascii_uppercase)
            .then_some(Self(bytes))
    }

    /// The code, such as `USD`.
    #[must_use]
    pub fn code(&self) -> &str {
        // Three ASCII capitals by construction.
        core::str::from_utf8(&self.0).unwrap_or_default()
    }

    /// How many digits its minor unit has: 2 for USD, 0 for JPY, 3 for KWD.
    #[must_use]
    pub fn digits(&self) -> u32 {
        DIGITS
            .iter()
            .find(|(code, _)| *code == self.code())
            .map_or(2, |&(_, digits)| digits)
    }
}

/// An amount of money: integer minor units and a currency.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Money {
    /// The amount in the currency's minor unit: 1250 is 12.50 US dollars.
    pub amount_minor: i64,
    /// The currency.
    pub currency: Currency,
}

/// How the currency is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurrencyDisplay {
    /// Its symbol where the locale has one, else its code.
    #[default]
    Symbol,
    /// Its ISO 4217 code.
    Code,
}

/// The locales this module writes the way `Intl` does. A region it does not list, and any other
/// language, takes the form that reads the same everywhere.
pub const LOCALES: &[&str] = &[
    "en", "en-BW", "en-GB", "en-GH", "en-KE", "en-MW", "en-NG", "en-RW", "en-SG", "en-TZ", "en-UG",
    "en-US", "en-ZA", "en-ZM", "en-ZW", "nd", "nd-ZW", "sn", "sn-ZW",
];

/// A space that does not break, between a currency's letters and the figures.
const NBSP: &str = "\u{a0}";
/// The thin space that does not break, between groups in the form that reads the same everywhere.
const THIN: &str = "\u{202f}";

/// A currency's symbol in a locale of [`LOCALES`], or `None` when the locale writes its code.
fn symbol(locale: &str, code: &str) -> Option<&'static str> {
    let own = match (locale, code) {
        ("en" | "en-US", "USD") => "$",
        ("en" | "en-US", "JPY") => "¥",
        ("en-BW", "BWP") => "P",
        ("en-GH", "GHS") => "GH₵",
        ("en-KE", "KES") => "Ksh",
        ("en-MW", "MWK") => "MK",
        ("en-NG", "NGN") => "₦",
        ("en-RW", "RWF") => "RF",
        ("en-SG", "SGD") => "$",
        ("en-TZ", "TZS") => "TSh",
        ("en-UG", "UGX") => "USh",
        ("en-ZA", "ZAR") => "R",
        ("en-ZM", "ZMW") => "K",
        (_, "USD") => "US$",
        (_, "EUR") => "€",
        (_, "GBP") => "£",
        (_, "JPY") => "JP¥",
        (_, "CNY") => "CN¥",
        (_, "INR") => "₹",
        (_, "XAF") => "FCFA",
        (_, "XOF") => "F\u{202f}CFA",
        _ => return None,
    };
    Some(own)
}

/// What a reader of `locale` expects between groups of three, and before what is after the point.
pub(crate) fn separators(locale: &str) -> (&'static str, &'static str) {
    match LOCALES.iter().find(|l| l.eq_ignore_ascii_case(locale)) {
        Some(&"en-ZA") => (NBSP, ","),
        Some(_) => (",", "."),
        None => (THIN, "."),
    }
}

/// A number's figures. `to_string` does the same and brings all of `core::fmt` with it, which is more
/// than the rest of this file in what a page downloads.
pub(crate) fn figures(n: u64) -> String {
    let mut out = if n < 10 {
        String::new()
    } else {
        figures(n / 10)
    };
    out.push((b'0' + (n % 10) as u8) as char);
    out
}

/// The figures in groups of three.
pub(crate) fn grouped(major: &str, separator: &str) -> String {
    let mut out = String::with_capacity(major.len() * 2);
    for (i, c) in major.chars().enumerate() {
        if i > 0 && (major.len() - i) % 3 == 0 {
            out.push_str(separator);
        }
        out.push(c);
    }
    out
}

impl Money {
    /// An amount of `currency`, in its minor unit.
    #[must_use]
    pub const fn new(amount_minor: i64, currency: Currency) -> Self {
        Self {
            amount_minor,
            currency,
        }
    }

    /// The figures before and after the point, without a sign.
    fn parts(&self) -> (String, String) {
        let digits = self.currency.digits();
        let ten = 10_u64.pow(digits);
        let all = self.amount_minor.unsigned_abs();
        let mut minor = String::new();
        if digits > 0 {
            // A 1 in front keeps the zeros: 5 of 100 is 105.
            minor = figures(ten + all % ten);
            minor.remove(0);
        }
        (figures(all / ten), minor)
    }

    /// The exact decimal, for a machine to read: `12.50`, `-0.05`, `1235`.
    #[must_use]
    pub fn value(&self) -> String {
        let (major, minor) = self.parts();
        let sign = if self.amount_minor < 0 { "-" } else { "" };
        let point = if minor.is_empty() { "" } else { "." };
        [sign, &major, point, &minor].concat()
    }

    /// The amount in words a reader of `locale` knows: `US$12.50` for `en-ZW`.
    #[must_use]
    pub fn format(&self, locale: &str, display: CurrencyDisplay) -> String {
        let known = LOCALES.iter().find(|l| l.eq_ignore_ascii_case(locale));
        let (group, point) = separators(locale);
        let mark = known
            .filter(|_| display == CurrencyDisplay::Symbol)
            .and_then(|l| symbol(l, self.currency.code()))
            .unwrap_or(self.currency.code());
        // Letters stand off the figures; a sign such as `$` does not. Every mark above ends in a sign or
        // a plain letter, so this needs no table of the world's letters.
        let gap = if mark.ends_with(|c: char| c.is_ascii_alphabetic()) {
            NBSP
        } else {
            ""
        };
        let sign = if self.amount_minor < 0 { "-" } else { "" };
        let (major, minor) = self.parts();
        let major = grouped(&major, group);
        let point = if minor.is_empty() { "" } else { point };
        [sign, mark, gap, &major, point, &minor].concat()
    }
}
