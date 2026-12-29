"use client"

import * as React from "react"

import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { useProfileWords } from "@/components/ui/mzizi-profile-words"
import { Camera, Pencil, Settings, User } from "@/lib/icons"
import { MINERAL_HEXAGONS, profileInitials } from "@/lib/mzizi-identity"

export { profileInitials }

/* ═══════════════════════════════════════════════════════════════
   MZIZI PROFILE CARD: the top of a person's own pages.

   One card for both pages: the profile, with a large photo and the name,
   and Settings, the same card made shorter. One button in the same corner
   moves between them.

   - The card never reads or saves anything. The app passes the values in
     and gets a callback. A callback may return a promise: the card shows
     that it is saving, then that it saved or did not.
   - Leave a callback out and its control is not drawn, as on a TV.
   - Pass `signIn` when nobody is signed in: the card says so and offers the
     button, so that no app has to invent a guest's name.
   - Its own words come from `mzizi-profile-words`, so a page can be in any language.
   - No words are drawn on the hexagons; the corner button has its own
     solid surface.
   - It carries no look of its own: `styles/pattern/mzizi-profile.css`
     targets the `data-slot` names here.
   ═══════════════════════════════════════════════════════════════ */

/** The seven minerals as a band of hexagons, from the Bundu mark. Decorative, and the same in both themes. */
function MineralHexagons() {
  return (
    <svg
      viewBox="0 0 1080 150"
      preserveAspectRatio="xMidYMid slice"
      aria-hidden="true"
      data-slot="profile-band"
    >
      {MINERAL_HEXAGONS.map(({ points, tone }) => (
        <polygon key={points} points={points} data-mineral={tone} />
      ))}
    </svg>
  )
}

/** A person's round photo, or their initials on the product's own colour. */
export function ProfilePhoto({
  name,
  photo,
  alt = "",
  size = "lg",
}: {
  name: string
  photo?: string
  /** Leave empty where the name is written beside it. */
  alt?: string
  /** "sm" for a row, "lg" for the top of a page. */
  size?: "sm" | "lg"
}) {
  // A photo that does not load falls back to the initials, until another is passed.
  const [broken, setBroken] = React.useState<string>()
  const initials = profileInitials(name)
  return (
    <span data-slot="profile-photo" data-size={size}>
      {photo && photo !== broken ? (
        <img src={photo} alt={alt} onError={() => setBroken(photo)} />
      ) : initials ? (
        <span role={alt ? "img" : undefined} aria-label={alt || undefined} aria-hidden={!alt}>
          {initials}
        </span>
      ) : (
        <User aria-hidden="true" />
      )}
    </span>
  )
}

export interface SaveProgress {
  kind: "saving" | "saved" | "failed"
  text: string
}

/** Runs what the app does with a change and keeps the words for it: saving, saved, or not saved. */
export function useSaveProgress() {
  const [progress, setProgress] = React.useState<SaveProgress>()
  const pending = React.useRef(0)
  const failure = React.useRef<string>(undefined)
  const words = useProfileWords()
  const run = async (work: () => unknown, saved: string, unsaved: string): Promise<boolean> => {
    if (!pending.current) failure.current = undefined
    pending.current += 1
    setProgress({ kind: "saving", text: words.saving })
    let ok = true
    try {
      await work()
    } catch {
      ok = false
      failure.current = unsaved
    }
    pending.current -= 1
    // Changes can overlap: speak once all are done, and never let a later "Saved" hide one that failed.
    if (!pending.current)
      setProgress(
        failure.current ? { kind: "failed", text: failure.current } : { kind: "saved", text: saved }
      )
    return ok
  }
  return {
    progress,
    saving: progress?.kind === "saving",
    run,
    // Does nothing while a change is on its way: its "Saving" must stay until it is done.
    clear: () => {
      if (!pending.current) setProgress(undefined)
    },
  }
}

/** Always in the page, so that a screen reader hears the words when they change. */
export function SaveStatus({ progress }: { progress?: SaveProgress }) {
  return (
    <p role="status" data-slot="save-status" data-state={progress?.kind}>
      {progress?.text}
    </p>
  )
}

export interface ProfileSignIn {
  /** Where "Sign in" goes. Give this or `onSignIn`. */
  href?: string
  onSignIn?: () => void
  /** The line beside the button. Keep the default, so that every app says the same. */
  text?: string
}

/** The one Sign in button of the profile and settings pages: a link when there is an address. */
export function SignInButton({
  href,
  onSignIn,
  variant,
}: Omit<ProfileSignIn, "text"> & Pick<React.ComponentProps<typeof Button>, "variant">) {
  const words = useProfileWords()
  return href !== undefined ? (
    <Button asChild variant={variant}>
      <a href={href} onClick={onSignIn}>
        {words.signIn}
      </a>
    </Button>
  ) : (
    <Button type="button" variant={variant} onClick={onSignIn}>
      {words.signIn}
    </Button>
  )
}

export interface MziziProfileCardProps extends Omit<React.ComponentProps<"section">, "title"> {
  /** "profile" is the full card; "settings" is the same card, shorter, with the page's title. */
  view?: "profile" | "settings"
  /** The person's full name, as one field. Leave it out when nobody is signed in. */
  name?: string
  photo?: string
  /** One useful line under the name, such as a town or a family role. Left out when there is nothing to say. */
  detail?: React.ReactNode
  detailIcon?: React.ReactNode
  email?: string
  handle?: string
  /** A badge beside the name, such as `mzizi-verified-badge`. It must say what it means in words. */
  badge?: React.ReactNode
  /** The title in the settings view. */
  title?: string
  /** Where the corner button leads: Settings from the profile, and the profile from Settings. */
  switchHref?: string
  onSwitch?: () => void
  switchLabel?: string
  /** Draws the camera button. Called with the picture the person chose. */
  onPhotoChange?: (file: File) => void | Promise<unknown>
  /** Draws the pencil. Called with the new name, only when it changed. */
  onNameSave?: (name: string) => void | Promise<unknown>
  /** Said once the name is saved. "Saved" when left out, or for example "Saved. Every Bundu app shows this name." */
  nameSavedText?: string
  /** Nobody is signed in. The card says so, and draws no photo, name or pencil of a person. */
  signIn?: ProfileSignIn
  loading?: boolean
  /** The details could not be read. Said in words, never shown as an empty profile. */
  failed?: boolean
  onRetry?: () => void
}

/** Starts again when someone signs in or out, so that nothing half typed passes to the next person. */
export function MziziProfileCard(props: MziziProfileCardProps) {
  return <Card key={props.signIn ? "signed-out" : "signed-in"} {...props} />
}

function Card({
  view = "profile",
  name = "",
  photo,
  detail,
  detailIcon,
  email,
  handle,
  badge,
  title: titleProp,
  switchHref,
  onSwitch,
  switchLabel,
  onPhotoChange,
  onNameSave,
  nameSavedText,
  signIn,
  loading = false,
  failed = false,
  onRetry,
  className,
  ...props
}: MziziProfileCardProps) {
  const words = useProfileWords()
  const settings = view === "settings"
  const title = titleProp ?? words.settings
  const [draft, setDraft] = React.useState<string>()
  const { progress, saving, run, clear } = useSaveProgress()
  const pencil = React.useRef<HTMLButtonElement>(null)
  const file = React.useRef<HTMLInputElement>(null)
  const inputId = React.useId()
  const editing = draft !== undefined
  // Whether the card can show a person at all.
  const known = !loading && !failed && !signIn
  const clean = (draft ?? "").trim().replace(/\s+/g, " ")
  const changed = clean !== "" && clean !== name

  const closeEditor = () => {
    setDraft(undefined)
    // The pencil is drawn again once the form is gone.
    requestAnimationFrame(() => pencil.current?.focus())
  }

  const saveName = async (event: React.FormEvent) => {
    event.preventDefault()
    if (!changed || saving || !onNameSave) return
    if (await run(() => onNameSave(clean), nameSavedText ?? words.saved, words.nameFailed))
      closeEditor()
  }

  const SwitchIcon = settings ? User : Settings
  const cornerInner = (
    <>
      <SwitchIcon aria-hidden="true" />
      {switchLabel ?? (settings ? words.profile : words.settings)}
    </>
  )

  let who: React.ReactNode
  if (loading)
    who = (
      <div role="status" data-slot="profile-loading">
        <span data-slot="profile-spoken">{words.detailsLoading}</span>
        <span aria-hidden="true" data-slot="profile-bone" />
        <span aria-hidden="true" data-slot="profile-bone" />
      </div>
    )
  else if (failed)
    who = (
      <div role="alert" data-slot="profile-failed">
        <p>{words.detailsFailed}</p>
        {onRetry && (
          <Button type="button" variant="outline" onClick={onRetry}>
            {words.retry}
          </Button>
        )}
      </div>
    )
  else if (signIn)
    who = (
      <>
        <h1>{settings ? title : words.signedOut}</h1>
        <p data-slot="profile-card-note">
          {signIn.text ??
            (settings ? words.signedOut : words.signInReason)}
        </p>
        <div data-slot="profile-actions">
          <SignInButton href={signIn.href} onSignIn={signIn.onSignIn} />
        </div>
      </>
    )
  else if (settings)
    who = (
      <>
        <h1>{title}</h1>
        <p data-slot="profile-card-note">{name}</p>
      </>
    )
  else
    who = (
      <>
        {editing ? (
          <form
            data-slot="profile-card-form"
            onSubmit={saveName}
            onKeyDown={(event) => event.key === "Escape" && !saving && closeEditor()}
          >
            <label htmlFor={inputId}>{words.fullName}</label>
            <Input
              id={inputId}
              autoFocus
              autoComplete="name"
              value={draft}
              readOnly={saving}
              onChange={(event) => {
                setDraft(event.target.value)
                if (!saving) clear()
              }}
            />
            <div data-slot="profile-actions">
              {changed && (
                <Button type="submit" disabled={saving}>
                  {words.save}
                </Button>
              )}
              <Button type="button" variant="ghost" disabled={saving} onClick={closeEditor}>
                {words.cancel}
              </Button>
            </div>
          </form>
        ) : (
          <div data-slot="profile-card-name">
            <h1>{name}</h1>
            {badge}
            {onNameSave && (
              <button
                ref={pencil}
                type="button"
                data-slot="profile-card-pencil"
                aria-label={words.changeName}
                disabled={saving}
                onClick={() => {
                  clear()
                  setDraft(name)
                }}
              >
                <Pencil aria-hidden="true" />
              </button>
            )}
          </div>
        )}
        {handle && <p data-slot="profile-card-note">{handle}</p>}
        {detail && (
          <p data-slot="profile-card-detail">
            {detailIcon && <span aria-hidden="true">{detailIcon}</span>}
            <span>{detail}</span>
          </p>
        )}
        {email && <p data-slot="profile-card-note">{email}</p>}
      </>
    )

  return (
    <section
      data-slot="mzizi-profile-card"
      data-portal="https://mzizi.dev/components/mzizi-profile-card"
      data-view={view}
      aria-label={settings ? title : words.yourProfile}
      aria-busy={loading || undefined}
      className={className}
      {...props}
    >
      <MineralHexagons />
      <div data-slot="profile-card-body">
        <div data-slot="profile-card-photo">
          <ProfilePhoto name={known ? name : ""} photo={known ? photo : undefined} />
          {!settings && onPhotoChange && known && (
            <>
              <button
                type="button"
                data-slot="profile-card-camera"
                aria-label={photo ? words.changePhoto : words.addPhoto}
                disabled={saving}
                onClick={() => file.current?.click()}
              >
                <Camera aria-hidden="true" />
              </button>
              <input
                ref={file}
                type="file"
                accept="image/*"
                hidden
                onChange={(event) => {
                  const chosen = event.target.files?.[0]
                  // Cleared so that the same picture can be chosen again after it failed.
                  event.target.value = ""
                  if (chosen)
                    void run(
                      () => onPhotoChange(chosen),
                      words.photoSaved,
                      words.photoFailed
                    )
                }}
              />
            </>
          )}
        </div>
        <div data-slot="profile-card-text">
          {who}
          {!settings && known && <SaveStatus progress={progress} />}
        </div>
      </div>
      {switchHref !== undefined ? (
        <a data-slot="profile-card-switch" href={switchHref} onClick={onSwitch}>
          {cornerInner}
        </a>
      ) : (
        onSwitch && (
          <button type="button" data-slot="profile-card-switch" onClick={onSwitch}>
            {cornerInner}
          </button>
        )
      )}
    </section>
  )
}
