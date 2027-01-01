/**
 * AddressPrivateRow — one of your own private addresses in a list: a lock, the name, the
 * Kweli code in the mono face, who can open it (in words), and a manage link. The React
 * build of contract `ui/address-private-row`, beside `address-private-row.astro`.
 */
import { cn } from "@/lib/utils"
import { Lock } from "@/lib/icons"

export interface AddressPrivateRowProps {
  /** "Home", "Mum's place". */
  label: string
  /** The Kweli address code. */
  code: string
  /** Who can open it. */
  visibility?: "private" | "link"
  /** A line under the code: "Opened 3 times this week". */
  detail?: string
  /** Where the owner manages it. */
  href?: string
  linkLabel?: string
  className?: string
}

export function AddressPrivateRow({
  label,
  code,
  visibility = "private",
  detail,
  href,
  linkLabel = "Manage",
  className,
}: AddressPrivateRowProps) {
  const who = visibility === "link" ? "Link only" : "Private"
  return (
    <div
      data-slot="address-private-row"
      data-portal="https://mzizi.dev/components/address-private-row"
      data-visibility={visibility}
      className={cn(
        "flex min-h-14 w-full min-w-0 items-center gap-3 rounded-lg border border-border bg-card px-4 py-3 text-foreground",
        className
      )}
    >
      <Lock className="size-5 shrink-0 text-muted-foreground" />
      <span className="flex min-w-0 flex-1 flex-col gap-2">
        <span className="flex items-center gap-2">
          <span className="truncate text-body-sm font-medium">{label}</span>
          <span data-slot="address-private-row-visibility" className="shrink-0 text-caption text-muted-foreground">
            {who}
          </span>
        </span>
        <code data-slot="address-private-row-code" className="truncate font-mono text-caption tracking-wider text-muted-foreground">
          {code}
        </code>
        {detail && (
          <span data-slot="address-private-row-detail" className="truncate text-caption text-muted-foreground">
            {detail}
          </span>
        )}
      </span>
      {href && (
        <a
          href={href}
          data-slot="address-private-row-link"
          aria-label={`${linkLabel} ${label}`}
          className="inline-flex min-h-control-dense pointer-coarse:min-h-touch-min max-lg:min-h-touch-min shrink-0 items-center rounded-full px-3.5 text-body-sm font-medium text-primary no-underline outline-none hover:bg-foreground/6 focus-visible:ring-[3px] focus-visible:ring-ring/50"
        >
          {linkLabel}
        </a>
      )}
    </div>
  )
}
