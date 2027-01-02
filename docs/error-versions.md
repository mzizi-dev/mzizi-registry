# Error versions: what a part shows when things go wrong

One part can fail and the page stays up (owner, 2027-01-01). The shells, layouts and pages already hold whatever stands in them. This is the other half: a part's own calm version of itself, in its own words and its own room.

To see what is left in a family, run `pnpm versions:list overlays`. Without a family it lists them all. When a part has its version, run `pnpm versions:write`, and it leaves the list in `lib/error-versions.json`. The list never gets longer: a new part that lacks a version fails `__tests__/lib/error-versions.test.ts`.

## Which version a part needs

| The part                                                                     | Needs                                            |
| ---------------------------------------------------------------------------- | ------------------------------------------------ |
| only draws what it is given: a button, an icon, a badge                      | nothing                                          |
| draws a list that it can't do without                                        | an **empty** version                             |
| waits for something (`loading`), or asks for its data itself                 | a **failed** version, which is also "not found"  |
| draws something the app works out (`renderItem`), or opens or switches to it | to **hold** it: a dialog, a tab, a card, a slide |

Where the check reads a part wrongly, add it to `needsNo` in `lib/error-versions.json` with the reason. Don't write a version that no reader will ever see.

## How to write it in React

Everything comes from two parts that Mzizi already has: `section-error-boundary` and `app-empty-state`. Don't write another boundary, and don't draw another error card.

`activity-feed.tsx` is the finished example. It has all three:

```tsx
interface ActivityFeedProps {
  loading?: boolean
  items: ActivityFeedItem[]
  /** What this feed is called where it stands: "<label> couldn't load" (default "Activity"). */
  label?: string
  /** Draws the failed or the not found version: the request for `items` went wrong. */
  state?: "failed" | "missing"
  /** Asks for the items again. Without it the failed version has no button. */
  onRetry?: () => void
  emptyTitle?: string
  emptyMessage?: string
}

/** Drawn inside the boundary, so a record with something missing takes only the feed's own room. */
function Items({ items, emptyTitle, emptyMessage }) {
  if (items.length === 0)
    return <EmptyState look="plain" icon="inbox" title={emptyTitle} message={emptyMessage} />
  return items.map((item) => <Row key={item.id} {...item} />)
}

<SectionErrorBoundary section={label} look="plain" state={state} onRetry={onRetry}>
  <Items items={items} emptyTitle={emptyTitle} emptyMessage={emptyMessage} />
</SectionErrorBoundary>
```

1. **Use these prop names**: `label`, `state`, `onRetry`, `emptyTitle`, `emptyMessage`. An app then learns them once.
2. **Draw the content in a component of its own, inside the boundary.** What the part works out in its own body runs outside the boundary, and nothing there can catch it. `chart.tsx` shows the same for a part that takes `children`.
3. **Keep the part's frame.** The boundary goes inside it, with `look="plain"`, so the failed version has the size and the edge that the part had. Leave `look` out only where the part draws no frame. A card or a row that is held whole gives its frame as `frame={<div … />}`, with its class, its role and its name.
4. **Use `size="inline"`** where there is no room for words: a bar, a row, a chip. A card that is one row, such as a place or a contact, is a row too: its name and the button, never a tall empty card. A row whose name isn't known uses `size="row"`, which says what failed beside the button.
5. **Something that opens** (a dialog, a sheet, a popover) holds its `children` and keeps its close button outside the boundary. A reader must always be able to close it.
6. **Something with panels** (tabs, an accordion, a carousel) holds each panel by itself. If one panel is drawn at a time, pass its id as `resetKey`.
7. **A list with `renderItem`** holds each row. Copy it from `mzizi-feed-page.tsx`, which also keeps the row's own key.

8. **Keep what is known.** A figure keeps its label and a row keeps its name, and only what didn't come is replaced. `kpi-card.tsx` and `mzizi-conversation-row.tsx` show it.
9. **Claim nothing that isn't known.** A failed gauge has no 0, a failed task has no box to tick, and a failed check has no "inactive".
10. **A gate stays shut.** A check that failed lets nobody through, so put the failed version before the line that draws `children`. `__tests__/components/gates-stay-shut.test.tsx` holds every gate to it.
11. **Say only what failed.** A page that draws its own title or figures above `children` gives `PageErrorBoundary` a `section` and its `onRetry`, or a broken child reads "This page couldn't load".
12. **Good data brings the part back.** Pass all of the data as `resetKey` (`resetKey={card}`: a new object with the same data in it changes nothing), or the open tab or step, and `onRetry` to every boundary that can catch a bad row, or Try again only draws the same row again. `__tests__/components/part-comes-back.test.tsx` holds the pages to both.

13. **Nothing to choose, nothing to press.** A menu, a set of steps or a bar of tabs with nothing in it draws nothing, and so does the button that opens it. A page that stands on it still draws.
14. **Hooks come before every version.** A `return` for loading or for failed never stands above a hook.
15. **`asChild` goes round the boundary.** The one thing inside gets its props from its parent, and a boundary in between would drop them.

Add `section-error-boundary` (and `app-empty-state`) to the part's `registryDependencies` in `registry.json`, or `mz add` won't bring them.

## How to write it in Rust and Astro

Write the Rust one first. Where it works by itself, the part needs no Astro copy (owner, 2027-01-01).

- **Rust**: `section_error_boundary` in `mzizi-roots`. Rust has nothing to catch, so a part that can fail gives a `Result` to `hold(&props, part, report)`, and `report` gets the error and says whether it broke (`State::Failed`) or isn't there (`State::Missing`). `hold_panic` holds a part that may panic, on a native server. A part with a request that it knows went wrong returns `node(&props, State::Failed)`. Trying again is a link, so pass the page's own path as `retry_href`.
- **Astro**: `section-error-boundary.astro` takes the same props and holds its slot. Trying again is a link, so there is no `onRetry`. Only what is inside the slot is held, so read data in a component inside it, or catch it in the frontmatter and pass `state`.

## The words

- Say which part it was and what still works. Never say "Oops", "Error" or "Something went wrong".
- Never show the error's own words. They can hold an address, a name or a key. They go to `onSectionError`.
- An empty version says what belongs there and, where the reader can do something about it, how: "No activity yet. What people do here shows up in this list."
- Every word is a prop, so an app can pass its own language.

## The look

It is the soft card's, in both themes: no red, no edge down one side, the icon and the words in quiet text. `EmptyState` draws it, so there is nothing to style.

## Keep its size

Nothing on the page moves that the reader didn't move (rule 15 of #995), so a part keeps its place between loading, ready, empty and failed.

- Give every version the `className` that the app gave the part: `className={cn("h-32 animate-pulse", className)}`.
- Give a picture its height before it arrives: `width` and `height`, an `aspect-*`, `h-*` or `size-*` class, or a box of that size that it fills.
- Use the same padding and the same number of lines in the loading version as in the ready one. No check can read that from the source: slow the network down, load the page, and watch for anything that jumps.

`__tests__/lib/layout-shifts.test.ts` checks the first two in every React part. `lib/layout-shifts.json` lists what is left, and it never gets longer.

## The test

Add the part to its family in `__tests__/fixtures/resilience/family-versions.tsx` or `more-family-versions.tsx`. What a part draws when there is nothing to show is in `__tests__/components/nothing-to-show.test.tsx`. Where one row or one panel fails by itself, `breaks` names it and `keeps` is what must still be there. The same checks then run on it: the failed version asks again, the not found one has nothing to press, the empty one has its title, and something broken inside it leaves what is beside it.
