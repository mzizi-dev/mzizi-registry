import * as React from "react"
import { MailIcon, PhoneIcon, MapPinIcon } from "@/lib/icons"
import { cn } from "@/lib/utils"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

interface ContactCardProps {
  /** Render the skeleton instead of the content. */
  loading?: boolean
  /** Draws the failed or the not found version: the request for it went wrong. */
  state?: "failed" | "missing"
  /** Asks for it again. Without it the failed version has no button. */
  onRetry?: () => void
  name: string
  email?: string
  phone?: string
  address?: string
  avatar?: string
  role?: string
  className?: string
}

function ContactCard({ state: asked, onRetry, ...card }: ContactCardProps) {
  // While it is asked for again it is loading, whatever the last answer was.
  const state = card.loading ? undefined : asked
  return (
    <SectionErrorBoundary
      section={card.name || "This contact"}
      size="inline"
      state={state}
      onRetry={onRetry}
      resetKey={card}
      // The app's own class places it in its list, so the failed version keeps it.
      frame={
        <div
          data-slot="contact-card"
          className={cn(
            "flex flex-wrap items-center gap-x-3 rounded-[var(--radius-lg,14px)] bg-card px-4 py-3 shadow-soft",
            card.className
          )}
        >
          {state !== "missing" && (
            <span className="min-w-0 flex-auto text-sm font-medium text-foreground">{`${card.name ?? ""}`}</span>
          )}
        </div>
      }
    >
      <Contact {...card} />
    </SectionErrorBoundary>
  )
}

/** Drawn inside the boundary. */
function Contact({
  loading = false,
  name,
  email,
  phone,
  address,
  avatar,
  role,
  className,
}: Omit<ContactCardProps, "state" | "onRetry">) {
  if (loading)
    return (
      <div
        data-slot="contact-card"
        data-portal="https://mzizi.dev/components/contact-card"
        data-loading
        className={cn("animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] bg-card p-4 shadow-soft", className)}
      >
        <div className="h-4 w-2/3 rounded bg-muted" />
        <div className="h-3 w-full rounded bg-muted" />
        <div className="h-3 w-1/2 rounded bg-muted" />
      </div>
    )

  return (
    <div
      data-slot="contact-card"
      className={cn(
        "flex flex-col gap-4 rounded-[var(--radius-lg,14px)] bg-card p-6 text-sm text-card-foreground shadow-soft",
        className
      )}
    >
      <div className="flex items-center gap-3">
        {avatar ? (
          <img src={avatar} alt={name} className="size-12 rounded-full object-cover" />
        ) : (
          <div className="flex size-12 items-center justify-center rounded-full bg-muted text-lg font-medium text-muted-foreground">
            {name.charAt(0).toUpperCase()}
          </div>
        )}
        <div className="flex flex-col">
          <span className="text-base font-medium">{name}</span>
          {role && <span className="text-xs text-muted-foreground">{role}</span>}
        </div>
      </div>
      <div className="flex flex-col gap-2">
        {email && (
          <a
            href={`mailto:${email}`}
            className="inline-flex items-center gap-2 text-sm text-muted-foreground transition-colors hover:text-foreground"
          >
            <MailIcon className="size-4 shrink-0" />
            {email}
          </a>
        )}
        {phone && (
          <a
            href={`tel:${phone}`}
            className="inline-flex items-center gap-2 text-sm text-muted-foreground transition-colors hover:text-foreground"
          >
            <PhoneIcon className="size-4 shrink-0" />
            {phone}
          </a>
        )}
        {address && (
          <span className="inline-flex items-center gap-2 text-sm text-muted-foreground">
            <MapPinIcon className="size-4 shrink-0" />
            {address}
          </span>
        )}
      </div>
    </div>
  )
}

export { ContactCard }
export type { ContactCardProps }
