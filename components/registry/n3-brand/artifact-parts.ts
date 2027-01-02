/**
 * The script of `mzizi-artifact`: the button that copies, and the slides one at a time. It finds its
 * parts on the page by what they are called, so a page drawn by Rust, by Astro or by a React server runs
 * the same lines. Framework-free, and safe to call again after a router changes the page. What only a
 * script can do is not on the page until this has run.
 */
import { copyFrom } from "./app-nav";

// Not a mark on the page: a router that puts a saved page back would keep the mark and lose the listeners.
const ready = new WeakSet<Element>();

/** Which slide a key leads to, or null where it leads to none. */
export function nextSlide(at: number, all: number, key: string): number | null {
  const to = {
    ArrowRight: at + 1,
    ArrowDown: at + 1,
    PageDown: at + 1,
    " ": at + 1,
    ArrowLeft: at - 1,
    ArrowUp: at - 1,
    PageUp: at - 1,
    Home: 0,
    End: all - 1,
  }[key];
  return to === undefined ? null : Math.max(0, Math.min(all - 1, to));
}

function setupCopy(root: HTMLElement): void {
  const button = root.querySelector<HTMLButtonElement>("[data-copies]");
  const said = root.querySelector<HTMLElement>('[data-slot="artifact-said"]');
  if (!button) return;
  button.hidden = false;
  let clear: ReturnType<typeof setTimeout> | undefined;
  button.addEventListener("click", async () => {
    const ok = await copyFrom(button.dataset.copies ?? "");
    if (!said) return;
    said.textContent = (ok ? said.dataset.copied : said.dataset.failed) ?? "";
    clearTimeout(clear);
    clear = setTimeout(() => (said.textContent = ""), 5000);
  });
}

function setupShow(root: HTMLElement): void {
  const button = root.querySelector<HTMLButtonElement>(
    'button[data-does="present"][hidden]',
  );
  const show = root.querySelector<HTMLDialogElement>(
    '[data-slot="artifact-show"]',
  );
  const stage = show?.querySelector<HTMLElement>('[data-slot="show-stage"]');
  const slides = [
    ...root.querySelectorAll<HTMLElement>(
      '[data-slot="artifact-slides"] > [data-slot="slide"]',
    ),
  ];
  if (!button || !show || !stage || slides.length === 0) return;
  button.hidden = false;
  const count = show.querySelector<HTMLElement>('[data-slot="show-count"]');
  const press = (does: string) =>
    show.querySelector<HTMLButtonElement>(`[data-show="${does}"]`);
  let at = 0;
  const turn = (to: number) => {
    at = to;
    const slide = slides[at]!.cloneNode(true) as HTMLElement;
    // A list item outside its list is only a box.
    slide.setAttribute("role", "presentation");
    stage.replaceChildren(slide);
    stage.scrollTop = 0;
    if (count)
      count.textContent = (show.dataset.said ?? "{n} / {all}")
        .replace("{n}", String(at + 1))
        .replace("{all}", String(slides.length));
    const [back, next] = [press("back"), press("next")];
    if (back) back.disabled = at === 0;
    if (next) next.disabled = at === slides.length - 1;
    // The button that was pressed can be off now: the keys go on working from the one beside it.
    const on = document.activeElement;
    if (!on || !show.contains(on) || on.matches(":disabled"))
      (next?.disabled ? back : next)?.focus();
  };
  button.addEventListener("click", () => {
    show.showModal();
    turn(0);
    // The browser's own bars go too, where it can. Where it can't, the slides have the page.
    show.requestFullscreen?.().catch(() => {});
  });
  press("back")?.addEventListener("click", () => turn(Math.max(0, at - 1)));
  press("next")?.addEventListener("click", () =>
    turn(Math.min(slides.length - 1, at + 1)),
  );
  press("end")?.addEventListener("click", () => show.close());
  show.addEventListener("keydown", (e) => {
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    // Space presses the button it is on.
    if (e.key === " " && e.target instanceof HTMLButtonElement) return;
    const to = nextSlide(at, slides.length, e.key);
    if (to === null) return;
    e.preventDefault();
    turn(to);
  });
  show.addEventListener("close", () => {
    if (document.fullscreenElement === show)
      document.exitFullscreen().catch(() => {});
    stage.replaceChildren();
    button.focus();
  });
  // Escape leaves the full screen first, and the slides with it.
  show.addEventListener("fullscreenchange", () => {
    if (document.fullscreenElement !== show && show.open) show.close();
  });
}

/** Puts the buttons of every artifact on the page to work. */
export function setupArtifacts(): void {
  for (const root of document.querySelectorAll<HTMLElement>(
    '[data-slot="mzizi-artifact"]',
  )) {
    if (ready.has(root)) continue;
    ready.add(root);
    setupCopy(root);
    setupShow(root);
  }
}
