//! What is under `mzizi-profile-words`: every word the profile and settings pages say by themselves,
//! in one list, and how a name is put into one.
//!
//! An app gives the words in the reader's language. One it leaves out, or leaves empty, stays in
//! English, so a translation can start with a few. They are whole sentences, never pieces to join,
//! because word order differs. `{name}` and `{label}` stand for what the part fills in.

use alloc::borrow::{Cow, ToOwned};
use alloc::string::String;
use alloc::vec::Vec;

use crate::Error;
use crate::json::{Json, fill};

macro_rules! words {
    ($($(#[$doc:meta])* $field:ident: $key:literal = $english:literal,)*) => {
        /// Every word, by what it is for.
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct Words {
            $(
                #[doc = concat!("In English: \"", $english, "\"")]
                pub $field: Cow<'static, str>,
            )*
        }

        impl Default for Words {
            fn default() -> Self {
                Self { $($field: Cow::Borrowed($english),)* }
            }
        }

        impl Words {
            /// The words an app gives, by the names every host knows them by, and English for the
            /// rest. A name that is not in the list is left out.
            #[must_use]
            pub fn given<'a>(words: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
                let mut all = Self::default();
                for (key, word) in words {
                    match key {
                        _ if word.is_empty() => {}
                        $($key => all.$field = Cow::Owned(word.to_owned()),)*
                        _ => {}
                    }
                }
                all
            }

            /// Each word with its name, in the order of the list.
            #[must_use]
            pub fn all(&self) -> Vec<(&'static str, &str)> {
                alloc::vec![$(($key, &*self.$field),)*]
            }
        }
    };
}

words! {
    // Any part.
    saving: "saving" = "Saving",
    saved: "saved" = "Saved",
    save: "save" = "Save",
    cancel: "cancel" = "Cancel",
    remove: "remove" = "Remove",
    back: "back" = "Back",
    retry: "retry" = "Try again",
    sign_in: "signIn" = "Sign in",
    full_name: "fullName" = "Full name",
    change_failed: "changeFailed" = "That change was not saved. Try again.",
    // The card.
    profile: "profile" = "Profile",
    settings: "settings" = "Settings",
    your_profile: "yourProfile" = "Your profile",
    details_loading: "detailsLoading" = "Loading your details",
    details_failed: "detailsFailed" = "Your details did not load.",
    signed_out: "signedOut" = "You are not signed in",
    sign_in_reason: "signInReason" = "Sign in to see your profile in every app",
    change_name: "changeName" = "Change your name",
    name_failed: "nameFailed" = "Your name was not saved. Try again.",
    change_photo: "changePhoto" = "Change your photo",
    add_photo: "addPhoto" = "Add a photo",
    photo_saved: "photoSaved" = "Your photo is saved",
    photo_failed: "photoFailed" = "Your photo was not saved. Try again.",
    // The theme.
    theme: "theme" = "Theme",
    theme_system: "themeSystem" = "Device",
    theme_light: "themeLight" = "Light",
    theme_dark: "themeDark" = "Dark",
    // Devices.
    devices_loading: "devicesLoading" = "Loading. Your devices",
    devices_failed: "devicesFailed" = "Your devices did not load.",
    devices_empty: "devicesEmpty" = "No other devices are signed in.",
    this_device: "thisDevice" = "This device",
    sign_out: "signOut" = "Sign out",
    sign_out_device: "signOutDevice" = "Sign out {name}",
    signed_out_device: "signedOutDevice" = "{name} is signed out",
    sign_out_failed: "signOutFailed" = "{name} was not signed out. Try again.",
    // Organizations.
    organizations_loading: "organizationsLoading" = "Loading. Your organizations",
    organizations_failed: "organizationsFailed" = "Your organizations did not load.",
    organizations_empty: "organizationsEmpty" = "You are not in an organization.",
    // Interests and activities.
    sign_in_to_keep: "signInToKeep" = "Sign in to keep these in News, Events and Weather",
    interests: "interests" = "Interests",
    interests_loading: "interestsLoading" = "Loading. Your interests",
    interests_failed: "interestsFailed" = "Your interests did not load.",
    interests_empty: "interestsEmpty" = "There are no interests to choose from yet.",
    add_interest: "addInterest" = "Add an interest",
    activities_loading: "activitiesLoading" = "Loading. Your activities",
    activities_failed: "activitiesFailed" = "Your activities did not load.",
    activities_none: "activitiesNone" = "The interests you chose have no activities yet. Add another to see more.",
    activities_first: "activitiesFirst" = "Choose an interest first. Its activities show here.",
    activities_other: "activitiesOther" = "Other activities you chose",
    // Addresses. {label} is the field's own label, with a small first letter.
    address_loading: "addressLoading" = "Loading. Your {label}",
    address_failed: "addressFailed" = "Your {label} did not load.",
    address_not_saved: "addressNotSaved" = "The address was not saved. Try again.",
    address_removed: "addressRemoved" = "The address is removed",
    address_not_removed: "addressNotRemoved" = "It was not removed. Try again.",
    use_location: "useLocation" = "Use my location",
    finding_location: "findingLocation" = "Finding your location",
    location_failed: "locationFailed" = "Your location was not found. You can type the address.",
    // The list of apps.
    you_are_here: "youAreHere" = "You are here",
    // The first screen after signing in.
    welcome: "welcome" = "Welcome",
    welcome_reason: "welcomeReason" = "This is how people see you.",
    welcome_continue: "welcomeContinue" = "Continue",
    welcome_change_photo: "welcomeChangePhoto" = "Change the photo",
    welcome_add_photo: "welcomeAddPhoto" = "Add a photo, if you like",
    photo_unreadable: "photoUnreadable" = "That photo could not be opened. Try another one.",
    welcome_failed: "welcomeFailed" = "Your details were not saved. Try again.",
}

/// A sentence about an address, with the field's own label inside it: "Home address" reads "Your home
/// address did not load."
#[must_use]
pub fn about(text: &str, label: &str) -> String {
    let mut letters = label.chars();
    let inside: String = letters
        .next()
        .into_iter()
        .flat_map(char::to_lowercase)
        .chain(letters)
        .collect();
    fill(text, &[("label", &inside)])
}

/// The part behind [`crate::step`].
///
/// Props: `words`, the ones the app gives. `text` with `values` fills in one sentence, and `label` in
/// place of `values` puts a field's label inside it.
#[allow(clippy::unnecessary_wraps)]
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let props = input.get("props");
    let given = match props.get("words") {
        Json::Object(pairs) => pairs.as_slice(),
        _ => &[],
    };
    let words = Words::given(
        given
            .iter()
            .filter_map(|(key, word)| Some((key.as_str(), word.text()?))),
    );
    let mut view = alloc::vec![(
        "words",
        Json::object(
            words
                .all()
                .into_iter()
                .map(|(k, w)| (k, w.into()))
                .collect()
        ),
    )];
    if let Some(text) = props.get("text").text() {
        let said = match (props.get("label").text(), props.get("values")) {
            (Some(label), _) => about(text, label),
            (None, Json::Object(pairs)) => {
                let values: Vec<(&str, &str)> = pairs
                    .iter()
                    .filter_map(|(key, value)| Some((key.as_str(), value.text()?)))
                    .collect();
                fill(text, &values)
            }
            _ => text.to_owned(),
        };
        view.push(("said", said.as_str().into()));
    }
    Ok(Json::object(alloc::vec![("view", Json::object(view))]))
}
