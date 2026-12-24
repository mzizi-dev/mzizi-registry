"use client"

import * as React from "react"

import { Switch } from "@/components/ui/switch"
import { cn } from "@/lib/utils"

/* ═══════════════════════════════════════════════════════════════
   MZIZI SETTINGS LAYOUT: the parts of a settings screen.

   A menu of sections beside the section shown, and the rows a section
   is made of. `mzizi-settings-page` composes them into a whole page;
   use the parts on their own when the app has its own shell.

   - The menu is a column from the md breakpoint, with an optional quiet
     label over each group. On a phone it is one row that scrolls
     sideways, with the current item scrolled into view, or a full
     list (`phoneLayout="list"`).
   - The current item carries aria-current="page", so it is never told
     by colour alone.
   - A row is a name, what it does, and its control. In a
     SettingsSwitchRow the whole row is the switch's label, so it can be
     pressed anywhere.
   - A switch that cannot be changed says why in words (`note`).
   ═══════════════════════════════════════════════════════════════ */

const focusRing =
  "outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"

function SettingsLayout({
  className,
  children,
  sidebar,
  landmark = true,
  ...props
}: React.ComponentProps<"div"> & {
  sidebar: React.ReactNode
  /** Pass false inside a shell that already draws `<main>`: a page has one. */
  landmark?: boolean
}) {
  const Content = landmark ? "main" : "div"
  return (
    <div
      data-slot="settings-layout"
      data-portal="https://mzizi.dev/components/settings-layout"
      className={cn("flex flex-col gap-5 md:flex-row md:gap-[42px]", className)}
      {...props}
    >
      <div
        data-slot="settings-layout-sidebar"
        className="w-full shrink-0 md:sticky md:top-20 md:w-56 md:self-start"
      >
        {sidebar}
      </div>
      <Content data-slot="settings-layout-content" className="min-w-0 flex-1">
        {children}
      </Content>
    </div>
  )
}

function SettingsNav({
  className,
  "aria-label": label = "Settings sections",
  phoneLayout = "row",
  ...props
}: React.ComponentProps<"nav"> & {
  /** On a phone: one row that scrolls sideways, or the full list. From the md breakpoint it is always a list. */
  phoneLayout?: "row" | "list"
}) {
  const ref = React.useRef<HTMLElement>(null)
  const shown = React.useRef<Element | null>(null)

  // On a phone the menu is one row that scrolls sideways: bring the current item into view.
  // Only the menu moves (never scrollIntoView, which can move the page as well).
  React.useEffect(() => {
    const nav = ref.current
    const item = nav?.querySelector<HTMLElement>("[aria-current]")
    // Once per item: a redraw must not undo the person's own scrolling.
    if (!nav || !item || item === shown.current) return
    shown.current = item
    if (nav.scrollWidth <= nav.clientWidth) return
    const box = nav.getBoundingClientRect()
    const at = item.getBoundingClientRect()
    if (at.left < box.left) nav.scrollLeft += at.left - box.left
    else if (at.right > box.right) nav.scrollLeft += at.right - box.right
  })

  return (
    <nav
      ref={ref}
      data-slot="settings-nav"
      aria-label={label}
      data-phone-layout={phoneLayout}
      className={cn(
        // The padding keeps the focus ring inside the box that scrolls.
        "group/settings-nav flex gap-2 p-1 md:flex-col md:overflow-visible",
        phoneLayout === "list" ? "flex-col" : "scrollbar-none overflow-x-auto",
        className
      )}
      {...props}
    />
  )
}

/** A named group of menu items. The label is drawn wherever the menu is a list; it is always the group's name. */
function SettingsNavGroup({
  className,
  label,
  children,
  ...props
}: React.ComponentProps<"div"> & { label: string }) {
  const id = React.useId()
  return (
    <div
      role="group"
      aria-labelledby={id}
      data-slot="settings-nav-group"
      className={cn(
        "flex shrink-0 gap-2 group-data-[phone-layout=list]/settings-nav:flex-col group-data-[phone-layout=list]/settings-nav:not-first:mt-3 md:flex-col md:not-first:mt-3",
        className
      )}
      {...props}
    >
      <p
        id={id}
        data-slot="settings-nav-group-label"
        className="px-3 py-1 text-sm font-medium text-muted-foreground group-data-[phone-layout=row]/settings-nav:max-md:sr-only"
      >
        {label}
      </p>
      {children}
    </div>
  )
}

/** A menu item: a link when it has an `href`, otherwise a button. */
function SettingsNavItem({
  className,
  active = false,
  href,
  ...props
}: React.ComponentProps<"a"> & {
  active?: boolean
}) {
  const shared = {
    "data-slot": "settings-nav-item",
    "data-active": active || undefined,
    "aria-current": active ? ("page" as const) : undefined,
    className: cn(
      "inline-flex min-h-[45px] shrink-0 cursor-pointer items-center gap-2 rounded-[var(--radius-md,12px)] px-3 py-1 text-left text-sm font-medium whitespace-nowrap transition-colors group-data-[phone-layout=list]/settings-nav:w-full md:w-full md:pointer-fine:min-h-[33px] [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-[21px]",
      "text-muted-foreground hover:bg-muted hover:text-foreground",
      focusRing,
      active && "bg-muted text-foreground",
      className
    ),
  }
  if (href !== undefined) return <a {...shared} href={href} {...props} />
  return <button type="button" {...shared} {...(props as React.ComponentProps<"button">)} />
}

function SettingsSection({
  className,
  title,
  description,
  rows = false,
  children,
  ...props
}: Omit<React.ComponentProps<"section">, "title"> & {
  title: string
  description?: string
  /** The children are SettingsRow or SettingsSwitchRow: draw them edge to edge, with a line between. */
  rows?: boolean
}) {
  const id = React.useId()
  return (
    <section
      data-slot="settings-section"
      aria-labelledby={id}
      className={cn("flex flex-col gap-3.5 not-first:mt-[35px]", className)}
      {...props}
    >
      <div className="flex flex-col gap-2">
        <h2 id={id} className="text-lg font-semibold tracking-tight">
          {title}
        </h2>
        {description && <p className="text-sm text-muted-foreground">{description}</p>}
      </div>
      <div
        data-slot="settings-section-card"
        className={cn(
          "rounded-[var(--radius-lg,14px)] bg-card ring-1 ring-foreground/10",
          rows ? "divide-y divide-border" : "p-5"
        )}
      >
        {children}
      </div>
    </section>
  )
}

const rowClasses = "flex min-h-[56px] items-center gap-3.5 px-5 py-3.5"

interface SettingsRowText {
  /** What the setting is called. */
  label: React.ReactNode
  /** What it does, in a sentence. */
  description?: React.ReactNode
  /** Why it is as it is, for example "Set by your school". Said in words, never only by greying out. */
  note?: React.ReactNode
}

function RowText({ id, label, description, note }: SettingsRowText & { id: string }) {
  return (
    <span className="flex min-w-0 flex-1 flex-col gap-[7px]">
      <span id={`${id}-label`} className="text-base leading-snug font-medium text-foreground">
        {label}
      </span>
      {description && (
        <span id={`${id}-description`} className="text-sm leading-normal text-muted-foreground">
          {description}
        </span>
      )}
      {note && (
        <span id={`${id}-note`} className="text-sm leading-normal font-medium text-foreground">
          {note}
        </span>
      )}
    </span>
  )
}

/** A setting with any control: a button, a link, a select or a value. The control names itself. */
function SettingsRow({
  className,
  label,
  description,
  note,
  children,
  ...props
}: React.ComponentProps<"div"> & SettingsRowText) {
  const id = React.useId()
  return (
    <div
      role="group"
      aria-labelledby={`${id}-label`}
      data-slot="settings-row"
      className={cn(rowClasses, "flex-wrap", className)}
      {...props}
    >
      <RowText id={id} label={label} description={description} note={note} />
      {children != null && (
        <div data-slot="settings-row-control" className="flex shrink-0 items-center gap-2">
          {children}
        </div>
      )}
    </div>
  )
}

/** A setting that is on or off. Pressing anywhere on the row changes it. */
function SettingsSwitchRow({
  className,
  label,
  description,
  note,
  disabled,
  ...props
}: Omit<React.ComponentProps<typeof Switch>, "children" | "asChild"> & SettingsRowText) {
  const id = React.useId()
  const describedBy = [description && `${id}-description`, note && `${id}-note`]
    .filter(Boolean)
    .join(" ")
  return (
    <label
      data-slot="settings-switch-row"
      data-disabled={disabled || undefined}
      className={cn(rowClasses, disabled ? "cursor-default" : "cursor-pointer", className)}
    >
      <RowText id={id} label={label} description={description} note={note} />
      <Switch
        aria-labelledby={`${id}-label`}
        aria-describedby={describedBy || undefined}
        disabled={disabled}
        {...props}
      />
    </label>
  )
}

export {
  SettingsLayout,
  SettingsNav,
  SettingsNavGroup,
  SettingsNavItem,
  SettingsRow,
  SettingsSection,
  SettingsSwitchRow,
}
