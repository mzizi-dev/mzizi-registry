"use client"

import { Collapsible as CollapsiblePrimitive } from "radix-ui"

import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

function Collapsible({ ...props }: React.ComponentProps<typeof CollapsiblePrimitive.Root>) {
  return (
    <CollapsiblePrimitive.Root
      data-slot="collapsible"
      data-portal="https://mzizi.dev/components/collapsible"
      {...props}
    />
  )
}

function CollapsibleTrigger({
  ...props
}: React.ComponentProps<typeof CollapsiblePrimitive.CollapsibleTrigger>) {
  return <CollapsiblePrimitive.CollapsibleTrigger data-slot="collapsible-trigger" {...props} />
}

function CollapsibleContent({
  label = "This part",
  children,
  ...props
}: React.ComponentProps<typeof CollapsiblePrimitive.CollapsibleContent> & {
  /** What it is called where what is in it couldn't be drawn: "<label> couldn't load". */
  label?: string
}) {
  return (
    <CollapsiblePrimitive.CollapsibleContent data-slot="collapsible-content" {...props}>
      {/* `asChild` gives the props to the one thing inside, so nothing stands between them. */}
      {props.asChild ? (
        children
      ) : (
        <SectionErrorBoundary section={label} look="plain" level={3}>
          {children}
        </SectionErrorBoundary>
      )}
    </CollapsiblePrimitive.CollapsibleContent>
  )
}

export { Collapsible, CollapsibleTrigger, CollapsibleContent }
