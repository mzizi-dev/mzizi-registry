"use client"

import * as React from "react"

import { ChevronLeft, ChevronRight } from "@/lib/icons"
import { SectionErrorBoundary } from "@/components/ui/section-error-boundary"

/* ═══════════════════════════════════════════════════════════════
   CARD DECK: a stack of cards to swipe through.

   Put any cards in it as children, such as `discover-card` with
   `as="div"`. The front one is in reach, the next two show behind it.

   - A finger, a mouse, the two buttons, or the left and right arrow keys
     turn it. It goes round, and never moves by itself.
   - A finger that goes up or down scrolls the page, as it would anywhere.
   - A swipe never opens the card, and a tap does.
   - A swipe can start on one of the two buttons, which stand on the picture on
     a phone. A tap there still turns one card.
   - Every card comes with the page, so the front one is there before any
     script runs. The others can't be reached until it is their turn.
   - The look is in `styles/pattern/card-deck.css`.
   ═══════════════════════════════════════════════════════════════ */

export interface CardDeckProps extends Omit<React.ComponentProps<"div">, "children"> {
  /** Names the deck for screen readers, e.g. "Cities to explore". */
  label: string
  /** The cards, front one first. */
  children: React.ReactNode
  /** The words for screen readers, for a page in another language. */
  labels?: Partial<CardDeckLabels>
}

export interface CardDeckLabels {
  previous: string
  next: string
  /** Where the reader is, e.g. "2 of 5". It is on show, too. */
  count: (at: number, of: number) => string
}

const LABELS: CardDeckLabels = {
  previous: "Previous card",
  next: "Next card",
  count: (at, of) => `${at} of ${of}`,
}

/** Sideways travel, in pixels, that starts a drag and that turns a card. */
const DRAG_FROM = 8
const TURN_AT = 40

/**
 * A mouse says when its button is up. A finger is always down until it is lifted, whatever `buttons`
 * reads: on an iPhone the signal that it moved on from one part of a card to the next comes with
 * `buttons` at 0.
 */
const letGo = (event: React.PointerEvent) => event.pointerType === "mouse" && event.buttons === 0

/** Where a card sits, by how many cards are in front of it. */
function placeOf(depth: number, count: number) {
  if (depth === 0) return "front"
  // The card before the front one has just left, or is the next to come back.
  if (count > 2 && depth === count - 1) return "turned"
  return depth === 1 ? "next" : depth === 2 ? "after" : "waiting"
}

export function CardDeck({ label, labels, children, onKeyDown, ...props }: CardDeckProps) {
  const words = { ...LABELS, ...labels }
  const cards = React.Children.toArray(children)
  const count = cards.length
  const [turned, setTurned] = React.useState(0)
  const front = count > 0 ? turned % count : 0

  const stack = React.useRef<HTMLDivElement>(null)
  const drag = React.useRef<{ card: HTMLElement; from: number; by: number; moving: boolean; onButton: boolean } | null>(
    null,
  )
  /** The press that ends a drag must not open the card. */
  const skipClick = React.useRef(false)
  /** Someone on the keyboard stays on the front card's link as it changes. */
  const keepFocus = React.useRef(false)

  const turn = (by: 1 | -1) => setTurned((now) => ((now % count) + by + count) % count)

  React.useEffect(() => {
    if (!keepFocus.current) return
    keepFocus.current = false
    stack.current?.children[front]?.querySelector<HTMLElement>("a, button")?.focus()
  }, [front])

  if (count === 0) return null
  const many = count > 1

  function onKey(event: React.KeyboardEvent<HTMLDivElement>) {
    onKeyDown?.(event)
    if (!many || event.defaultPrevented) return
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return
    skipClick.current = false
    event.preventDefault()
    keepFocus.current = !!stack.current?.contains(document.activeElement)
    turn(event.key === "ArrowRight" ? 1 : -1)
  }

  function onPointerDown(event: React.PointerEvent) {
    skipClick.current = false
    const onButton = event.currentTarget !== stack.current
    // A mouse on a button only presses it.
    if (onButton && event.pointerType === "mouse") return
    const card = stack.current?.children[front]
    if (many && card instanceof HTMLElement && event.isPrimary && event.button === 0)
      drag.current = { card, from: event.clientX, by: 0, moving: false, onButton }
  }

  function onPointerMove(event: React.PointerEvent) {
    const now = drag.current
    const el = stack.current
    if (!now || !el) return
    // The press ended somewhere the deck couldn't see it.
    if (letGo(event)) return endDrag(false)
    now.by = event.clientX - now.from
    if (!now.moving) {
      if (Math.abs(now.by) < DRAG_FROM) return
      now.moving = true
      el.dataset.dragging = ""
      // A finger that came down on a button stays the button's until it lifts.
      if (!now.onButton) el.setPointerCapture(event.pointerId)
    }
    now.card.style.transform = `translateX(${now.by}px)`
  }

  function endDrag(turns: boolean) {
    const now = drag.current
    const el = stack.current
    drag.current = null
    if (!now?.moving || !el) return
    delete el.dataset.dragging
    now.card.style.removeProperty("transform")
    const far = turns && Math.abs(now.by) >= TURN_AT
    // A tap on a button that slipped a little is still a tap.
    skipClick.current = now.onButton ? far : turns
    if (far) turn(now.by < 0 ? 1 : -1)
  }

  /** Both the cards and the buttons take a swipe. */
  const swipe: React.ComponentProps<"div"> = {
    onPointerDown,
    onPointerMove,
    onPointerUp: () => endDrag(true),
    onPointerCancel: () => endDrag(false),
    onClickCapture: (event) => {
      if (!skipClick.current) return
      skipClick.current = false
      event.preventDefault()
      event.stopPropagation()
    },
  }

  return (
    <div {...props} role="group" aria-roledescription="carousel" aria-label={label} data-slot="card-deck" onKeyDown={onKey}>
      <div
        ref={stack}
        data-slot="card-deck-stack"
        data-many={many || undefined}
        {...swipe}
        // A fast mouse can be off the card before its first move is seen. A finger can't: it belongs to
        // the card it came down on until it lifts.
        onPointerLeave={(event) => {
          if (event.pointerType === "mouse") onPointerMove(event)
        }}
        onDragStart={(event) => event.preventDefault()}
      >
        {cards.map((card, i) => {
          const depth = (i - front + count) % count
          return (
            <div
              key={i}
              role="group"
              aria-roledescription="slide"
              aria-label={words.count(i + 1, count)}
              inert={depth > 0}
              data-slot="card-deck-card"
              data-place={placeOf(depth, count)}
            >
              {/* A card that fails leaves the others, and the way on. */}
              <SectionErrorBoundary section={label} look="plain">
                {card}
              </SectionErrorBoundary>
            </div>
          )
        })}
      </div>
      {many && (
        <div data-slot="card-deck-nav" {...swipe}>
          <button type="button" data-slot="card-deck-turn" aria-label={words.previous} onClick={() => turn(-1)}>
            <ChevronLeft aria-hidden="true" />
          </button>
          <button type="button" data-slot="card-deck-turn" aria-label={words.next} onClick={() => turn(1)}>
            <ChevronRight aria-hidden="true" />
          </button>
          <p data-slot="card-deck-count" aria-live="polite">
            {words.count(front + 1, count)}
          </p>
        </div>
      )}
    </div>
  )
}
