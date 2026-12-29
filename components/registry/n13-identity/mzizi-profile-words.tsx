"use client"

import * as React from "react"

/* ═══════════════════════════════════════════════════════════════
   MZIZI PROFILE WORDS: every word the profile and settings pages say
   by themselves, in one list.

   Put `ProfileWordsProvider` round the page with the words in the
   reader's language. A word that is left out stays in English, so a
   translation can start with a few. Whole sentences, never pieces to
   join, because word order differs. `{name}` and `{label}` stand for a
   name the part fills in, and can go anywhere in the sentence.
   ═══════════════════════════════════════════════════════════════ */

export const PROFILE_WORDS = {
  // Any part.
  saving: "Saving",
  saved: "Saved",
  save: "Save",
  cancel: "Cancel",
  remove: "Remove",
  back: "Back",
  retry: "Try again",
  signIn: "Sign in",
  fullName: "Full name",
  changeFailed: "That change was not saved. Try again.",
  // The card.
  profile: "Profile",
  settings: "Settings",
  yourProfile: "Your profile",
  detailsLoading: "Loading your details",
  detailsFailed: "Your details did not load.",
  signedOut: "You are not signed in",
  signInReason: "Sign in to see your profile in every app",
  changeName: "Change your name",
  nameFailed: "Your name was not saved. Try again.",
  changePhoto: "Change your photo",
  addPhoto: "Add a photo",
  photoSaved: "Your photo is saved",
  photoFailed: "Your photo was not saved. Try again.",
  // The theme.
  theme: "Theme",
  themeSystem: "Device",
  themeLight: "Light",
  themeDark: "Dark",
  // Devices.
  devicesLoading: "Loading. Your devices",
  devicesFailed: "Your devices did not load.",
  devicesEmpty: "No other devices are signed in.",
  thisDevice: "This device",
  signOut: "Sign out",
  signOutDevice: "Sign out {name}",
  signedOutDevice: "{name} is signed out",
  signOutFailed: "{name} was not signed out. Try again.",
  // Organizations.
  organizationsLoading: "Loading. Your organizations",
  organizationsFailed: "Your organizations did not load.",
  organizationsEmpty: "You are not in an organization.",
  // Interests and activities.
  signInToKeep: "Sign in to keep these in News, Events and Weather",
  interests: "Interests",
  interestsLoading: "Loading. Your interests",
  interestsFailed: "Your interests did not load.",
  interestsEmpty: "There are no interests to choose from yet.",
  addInterest: "Add an interest",
  activitiesLoading: "Loading. Your activities",
  activitiesFailed: "Your activities did not load.",
  activitiesNone: "The interests you chose have no activities yet. Add another to see more.",
  activitiesFirst: "Choose an interest first. Its activities show here.",
  activitiesOther: "Other activities you chose",
  // Addresses. {label} is the field's own label, with a small first letter.
  addressLoading: "Loading. Your {label}",
  addressFailed: "Your {label} did not load.",
  addressNotSaved: "The address was not saved. Try again.",
  addressRemoved: "The address is removed",
  addressNotRemoved: "It was not removed. Try again.",
  useLocation: "Use my location",
  findingLocation: "Finding your location",
  locationFailed: "Your location was not found. You can type the address.",
  // The list of apps.
  youAreHere: "You are here",
  // The first screen after signing in.
  welcome: "Welcome",
  welcomeReason: "This is how people see you.",
  welcomeContinue: "Continue",
  welcomeChangePhoto: "Change the photo",
  welcomeAddPhoto: "Add a photo, if you like",
  photoUnreadable: "That photo could not be opened. Try another one.",
  welcomeFailed: "Your details were not saved. Try again.",
}

export type ProfileWords = typeof PROFILE_WORDS

const Words = React.createContext<ProfileWords>(PROFILE_WORDS)

/** The words for everything inside it. Any that are left out, or empty, stay as they are outside it. */
export function ProfileWordsProvider({
  words,
  children,
}: {
  words?: Partial<ProfileWords>
  children?: React.ReactNode
}) {
  const outside = React.useContext(Words)
  const all = React.useMemo(() => {
    const given = Object.entries(words ?? {}).filter(([, word]) => typeof word === "string" && word)
    return { ...outside, ...Object.fromEntries(given) } as ProfileWords
  }, [outside, words])
  return <Words.Provider value={all}>{children}</Words.Provider>
}

export const useProfileWords = () => React.useContext(Words)

/** Puts a name in its place in a sentence: `fillWords("Sign out {name}", { name: "Pixel" })`. */
export function fillWords(text: string, values: Record<string, string>) {
  return text.replace(/\{(\w+)\}/g, (whole, key: string) =>
    Object.prototype.hasOwnProperty.call(values, key) ? values[key] : whole
  )
}
