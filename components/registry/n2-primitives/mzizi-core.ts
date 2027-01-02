/**
 * What joins a page to the Rust core (`mzizi-rs/crates/mzizi-core`), for the Astro
 * and Rust builds of every part that has rules under it.
 *
 * The page comes from the server complete, as a form that works with no script. A
 * part that changes under a person's hand says how, in attributes:
 *
 *   data-core="registration"      the part whose rules these are
 *   data-core-src="/….wasm"       where its family's rules are
 *   data-core-props="{…}"         what the app passed, as JSON
 *   data-on-click="add"           a press does this (click, input, change, submit)
 *   data-on-error="gone"          a picture that does not come does this
 *   data-value="2"                what goes with it, where the element holds no value
 *   data-bind="text:total.text"   this shows that, whenever it changes
 *   data-live                     hidden until the rules are here
 *   data-key="ArrowRight"         this key does what a press of this button does
 *   data-on-swipe="swipe"         so does a swipe across the part, by how far it went
 *   data-swipe                    what moves under the finger: the one of them in reach
 *
 * `setupCore` reads them. It is the only script a page needs for all of these parts,
 * however many it has, and it knows nothing about any of them.
 *
 * The rules are fetched once the page is quiet, or at the first touch if that is
 * sooner, and only at the first touch where the person asked their browser to save
 * data. If they never arrive, the page stays the form it was. A page with a
 * Content-Security-Policy lets them run with `script-src 'wasm-unsafe-eval'`, which
 * allows WebAssembly and not `eval`.
 */

/** A family's rules, as WebAssembly or as the same module in JavaScript. */
export interface Core {
  memory: { buffer: ArrayBuffer };
  /** Room for so many bytes. */
  alloc(len: number): number;
  /** One step: where the name and the input are, how long they are, and how long the name is. */
  step(at: number, len: number, part: number): number;
  /** Every byte since the last one is free again. */
  done(): void;
}

/** What a step answers. */
export interface Answer<
  View = Record<string, unknown>,
  State = Record<string, unknown>,
> {
  view: View;
  state: State;
  /** What the app should hear: "changed", "send". */
  event: string | null;
  /** What a screen reader should say. */
  say: string | null;
  /** What the app is told with the event, where that is not the state. */
  with?: unknown;
  /** What else the app should hear. */
  then?: { event: string; with: unknown }[];
  /** What goes inside the part now, where its elements are not the ones it had. */
  html?: string;
}

/** What a person did: the action's name, and what the control holds. */
export interface Action {
  do: string;
  value?: string | number;
  /** What else the part's rules ask for, by name. */
  [more: string]: unknown;
}

/**
 * One step of a part: what the app passed, what the person has done so far and what
 * they do now go in; what to show comes out. It throws when the props are wrong,
 * with what is wrong, so a page that cannot be right is not drawn.
 */
export function step<View, State = Record<string, unknown>>(
  core: Core,
  part: string,
  input: { props: unknown; state?: unknown; action?: Action },
): Answer<View, State> {
  return call(core, part, input);
}

/** Gives a module the name of a part and its input, and reads what it answers. */
export function call<Out>(core: Core, part: string, input: object): Out {
  const name = new TextEncoder().encode(part);
  const text = new TextEncoder().encode(JSON.stringify(input));
  const len = name.length + text.length;
  const at = core.alloc(len);
  const into = new Uint8Array(core.memory.buffer, at, len);
  into.set(name);
  into.set(text, name.length);
  const out = core.step(at, len, name.length);
  // The memory can have moved while it worked.
  const size = new DataView(core.memory.buffer).getUint32(out, true);
  const answer = JSON.parse(
    new TextDecoder().decode(new Uint8Array(core.memory.buffer, out + 4, size)),
  );
  core.done();
  if (answer.error) throw new Error(`${part}: ${answer.error}`);
  return answer;
}

/** What `tiers.0.chosen` names in the view, and with a `!` in front, whether it is not so. */
function read(view: unknown, path: string): unknown {
  if (path[0] === "!") return !read(view, path.slice(1));
  return path
    .split(".")
    .reduce<unknown>(
      (at, key) => (at as Record<string, unknown> | null)?.[key],
      view,
    );
}

/** A part's own elements: one that an app put inside it has rules of its own. */
function own<E extends HTMLElement = HTMLElement>(
  root: HTMLElement,
  selector: string,
): E[] {
  return [...root.querySelectorAll<E>(selector)].filter((element) =>
    isOwn(root, element),
  );
}

/** Whether an element is the part's, and not that of a part inside it. */
function isOwn(root: HTMLElement, element: Element): boolean {
  return element.closest("[data-core]") === root;
}

/** Shows a view in the elements of a part that are bound to it. */
function show(root: HTMLElement, view: unknown): void {
  for (const element of [root, ...own(root, "[data-bind]")])
    for (const pair of element.dataset.bind?.split(" ") ?? []) {
      const [name, path] = pair.split(":") as [string, string];
      const value = read(view, path);
      if (name === "text") {
        const text = String(value ?? "");
        // A text that is the same is left alone: a screen reader reads one that is set again.
        if (element.textContent !== text) element.textContent = text;
      } else if (typeof value === "boolean" && name in element)
        (element as unknown as Record<string, boolean>)[name] = value;
      // An attribute that is there or not. One with a hyphen says "true" or "false".
      else if (typeof value === "boolean" && !name.includes("-"))
        element.toggleAttribute(name, value);
      else if (name === "value")
        (element as HTMLInputElement).value = String(value ?? "");
      else if (value == null) element.removeAttribute(name);
      else element.setAttribute(name, String(value));
    }
}

/** What a person can be on with the keyboard. */
const FOCUS = "a[href], button, input, select, textarea, summary, [tabindex]";

/** Shows what is only there for a page that answers. */
function reveal(root: HTMLElement): void {
  for (const element of own(root, "[data-live]")) {
    element.hidden = false;
    element.removeAttribute("data-live");
  }
}

/** Puts new elements in a part, and somebody on the keyboard back where they were. */
function redraw(root: HTMLElement, html: string): void {
  const all = () => [...root.querySelectorAll<HTMLElement>(FOCUS)];
  const at = all().indexOf(document.activeElement as HTMLElement);
  root.innerHTML = html;
  reveal(root);
  if (at >= 0) all()[at]?.focus();
}

const loaded = new Map<string, Promise<Core>>();

/** The rules at an address, fetched once for the page. */
function load(src: string): Promise<Core> {
  let core = loaded.get(src);
  if (!core) {
    core = fetch(src)
      .then((answer) => {
        if (!answer.ok) throw new Error(`${src}: ${answer.status}`);
        return answer.arrayBuffer();
      })
      .then((bytes) => WebAssembly.instantiate(bytes))
      .then(({ instance }) => instance.exports as unknown as Core);
    // A phone that was offline can try again at the next touch.
    core.catch(() => loaded.delete(src));
    loaded.set(src, core);
  }
  return core;
}

const EVENTS = ["click", "input", "change", "submit"] as const;

/** Runs one part once its rules are here. */
function run(root: HTMLElement, core: Core): void {
  const part = root.dataset.core!;
  const props = JSON.parse(root.dataset.coreProps ?? "{}");
  let state: unknown;
  let clock: ReturnType<typeof setTimeout> | undefined;
  let since = 0;
  const act = (action?: Action): Answer => {
    if (action) pause();
    const answer: Answer = step(core, part, { props, state, action });
    state = answer.state;
    if (answer.html !== undefined) redraw(root, answer.html);
    show(root, { ...answer.view, say: answer.say });
    go(answer.view.next);
    return answer;
  };
  /** A view can say how long until something in it goes, in milliseconds, and is told when it has. */
  const go = (next: unknown) => {
    // Nothing goes while a person is on it, or is not looking.
    if (
      typeof next !== "number" ||
      document.hidden ||
      root.matches(":hover, :focus-within")
    )
      return;
    since = Date.now();
    clock = setTimeout(pause, next, true);
  };
  /** Stops the clock and says how long it ran. */
  const pause = (on = false) => {
    if (clock === undefined) return;
    clearTimeout(clock);
    clock = undefined;
    const answer: Answer = step(core, part, {
      props,
      state,
      action: { do: "pass", value: String(Date.now() - since) },
    });
    state = answer.state;
    if (!on) return;
    if (answer.html !== undefined) redraw(root, answer.html);
    show(root, { ...answer.view, say: answer.say });
    go(answer.view.next);
  };
  /** Does it, and tells the app. Whether the part has sent something and the app let it go. */
  const perform = (action: Action): boolean => {
    const held = document.activeElement;
    const answer = act(action);
    stay(root, held);
    // The app hears it from the part, with what the person has now. Where it takes what was
    // sent into its own hands with preventDefault, the form stays where it is.
    const tell = (event: string, detail: unknown) =>
      root.dispatchEvent(
        new CustomEvent(`mzizi:${event}`, {
          bubbles: true,
          cancelable: true,
          detail: detail ?? answer.state,
        }),
      );
    const goes = !!answer.event && tell(answer.event, answer.with);
    for (const also of answer.then ?? []) tell(also.event, also.with);
    return goes;
  };
  if (typeof act().view.next === "number" || root.hasAttribute("data-clock")) {
    for (const type of ["pointerenter", "focusin"])
      root.addEventListener(type, () => pause());
    const on = () => setTimeout(() => clock === undefined && act());
    for (const type of ["pointerleave", "focusout"])
      root.addEventListener(type, on);
    document.addEventListener("visibilitychange", () =>
      document.hidden ? pause() : on(),
    );
  }
  // What the app tells the part: see `tell`.
  root.addEventListener("mzizi:do", (event) =>
    act((event as CustomEvent<Action>).detail),
  );
  reveal(root);
  // A part can say what it does once it can answer, such as lay its cards on a stack.
  if (root.dataset.onReady) perform({ do: root.dataset.onReady });
  for (const type of EVENTS)
    root.addEventListener(type, (event) => {
      const from = (event.target as Element).closest<HTMLInputElement>(
        `[data-on-${type}]`,
      );
      if (!from || !isOwn(root, from)) return;
      const go = perform({
        do: from.getAttribute(`data-on-${type}`)!,
        value: from.value ?? from.dataset.value,
      });
      if (type === "submit" && !go) event.preventDefault();
      // A button that the rules answered does not send the form as well, as it does with no script.
      if (type === "click" && from.type === "submit") event.preventDefault();
    });
  // A picture that did not come says so once: new elements with the same one do not ask again.
  const missing = new Set<string>();
  const gone = (picture: HTMLElement) => {
    const { onError: action, value } = picture.dataset;
    const which = `${action} ${value} ${picture.getAttribute("src")}`;
    if (!action || !isOwn(root, picture) || missing.has(which)) return;
    missing.add(which);
    perform({ do: action, value });
  };
  root.addEventListener(
    "error",
    (event) => gone(event.target as HTMLElement),
    true,
  );
  // One that failed before the rules were here says it now. A lazy one can say it is complete
  // before it was asked for, and `decode` waits for that.
  for (const picture of own<HTMLImageElement>(root, "img[data-on-error]"))
    if (picture.complete) picture.decode().catch(() => gone(picture));
  root.addEventListener("keydown", (event) => {
    const { target, key } = event;
    if (
      event.defaultPrevented ||
      event.altKey ||
      event.ctrlKey ||
      event.metaKey ||
      event.shiftKey
    )
      return;
    // In a field the key is the field's.
    if (
      (target as Element).closest("input, select, textarea, [contenteditable]")
    )
      return;
    for (const button of own<HTMLButtonElement>(root, "[data-key]"))
      if (button.dataset.key === key && !button.disabled) {
        event.preventDefault();
        perform({ do: button.dataset.onClick! });
        return;
      }
  });
  const swipe = root.dataset.onSwipe;
  if (swipe) setupSwipe(root, (by) => perform({ do: swipe, value: by }));
}

/** Keeps somebody on the keyboard with the part: what they were on can be out of reach now. */
function stay(root: HTMLElement, held: Element | null): void {
  const away = held && root.contains(held) && held.closest("[inert]");
  if (!away) return;
  for (const beside of away.parentElement!.children)
    if (!beside.hasAttribute("inert"))
      return beside
        .querySelector<HTMLElement>("a[href], button, input, [tabindex]")
        ?.focus();
}

/** Sideways travel, in pixels, that is a swipe and no longer a tap. */
const DRAG_FROM = 8;

/**
 * A swipe with a finger or a mouse. A finger that goes up or down scrolls the page: the stylesheet
 * says so, with `touch-action`. The press that ends a swipe never opens what is under it.
 */
function setupSwipe(root: HTMLElement, done: (by: number) => void): void {
  let drag:
    | {
        card: HTMLElement;
        from: number;
        by: number;
        moving: boolean;
        onCard: boolean;
      }
    | undefined;
  let skipClick = false;
  const end = (counts: boolean) => {
    const now = drag;
    drag = undefined;
    if (!now?.moving) return;
    delete root.dataset.dragging;
    now.card.style.removeProperty("transform");
    if (!counts) return;
    const before = now.card.hasAttribute("inert");
    done(Math.round(now.by));
    // A tap on a button that slipped a little is still a tap.
    skipClick = now.onCard || now.card.hasAttribute("inert") !== before;
  };
  root.addEventListener("pointerdown", (event) => {
    skipClick = false;
    const onCard = !!(event.target as Element).closest("[data-swipe]");
    // A mouse on a button only presses it.
    if (
      !event.isPrimary ||
      event.button !== 0 ||
      (!onCard && event.pointerType === "mouse")
    )
      return;
    const card = root.querySelector<HTMLElement>("[data-swipe]:not([inert])");
    if (card)
      drag = { card, from: event.clientX, by: 0, moving: false, onCard };
  });
  root.addEventListener("pointermove", (event) => {
    if (!drag || !event.isPrimary) return;
    // A mouse that let go outside the window. A finger is always down until it is lifted, whatever
    // `buttons` reads on an iPhone.
    if (event.pointerType === "mouse" && event.buttons === 0) return end(false);
    drag.by = event.clientX - drag.from;
    if (!drag.moving) {
      if (Math.abs(drag.by) < DRAG_FROM) return;
      drag.moving = true;
      root.dataset.dragging = "";
      // A finger that came down on a button stays the button's until it lifts.
      if (drag.onCard) root.setPointerCapture?.(event.pointerId);
    }
    drag.card.style.transform = `translateX(${drag.by}px)`;
  });
  root.addEventListener("pointerup", () => end(true));
  root.addEventListener("pointercancel", () => end(false));
  root.addEventListener("dragstart", (event) => event.preventDefault());
  root.addEventListener(
    "click",
    (event) => {
      if (!skipClick) return;
      skipClick = false;
      event.preventDefault();
      event.stopPropagation();
    },
    true,
  );
}

/**
 * Tells a part of the page something the person did not do by hand, such as
 * `tell("toasts", { do: "show", kind: "success", value: "Saved" })`. One that is told
 * before its rules are here does it once they are.
 */
export function tell(part: string, action: Action): void {
  document
    .querySelector(`[data-core="${part}"]`)
    ?.dispatchEvent(new CustomEvent("mzizi:do", { detail: action }));
}

const ready = new WeakSet<Element>();

let quiet = false;

/**
 * Escape puts a tooltip away (WCAG 1.4.13). The stylesheet shows and hides it for everything
 * else. It comes back once the mouse or the focus has left its control.
 */
function setupTooltips(): void {
  if (quiet) return;
  quiet = true;
  document.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;
    for (const tip of document.querySelectorAll<HTMLElement>(
      '[data-slot="tooltip"]',
    ))
      if (tip.matches(":hover, :focus-within")) tip.dataset.quiet = "";
  });
  const back = (event: Event) => {
    const tip = (event.target as Element).closest?.<HTMLElement>(
      "[data-quiet]",
    );
    const to = (event as FocusEvent | PointerEvent)
      .relatedTarget as Node | null;
    if (tip && !tip.contains(to)) delete tip.dataset.quiet;
  };
  document.addEventListener("pointerout", back);
  document.addEventListener("focusout", back);
}

/**
 * Brings every part on the page to life. Call it again after the page gains one.
 * A part tells the app what happened with events that bubble from it:
 * `mzizi:changed` and `mzizi:send`, each with the part's state in `detail`.
 */
export function setupCore(): void {
  setupTooltips();
  for (const root of document.querySelectorAll<HTMLElement>(
    "[data-core][data-core-src]",
  )) {
    if (ready.has(root)) continue;
    ready.add(root);
    let started = false;
    // What the person did before the rules came, in the order they did it.
    const waiting = new Set<HTMLInputElement>();
    const note = (event: Event) => {
      const field = (event.target as Element).closest<HTMLInputElement>(
        "[data-on-change]",
      );
      if (field) waiting.add(field);
    };
    // What the app told it before the rules came.
    const told: Action[] = [];
    const hear = (event: Event) => {
      told.push((event as CustomEvent<Action>).detail);
      start();
    };
    const start = () => {
      if (started) return;
      started = true;
      load(root.dataset.coreSrc!).then(
        (core) => {
          root.removeEventListener("change", note);
          root.removeEventListener("mzizi:do", hear);
          // A browser that comes back to a page fills its form again without saying so.
          for (const field of root.querySelectorAll<HTMLInputElement>(
            "[data-on-change]",
          ))
            if (
              field.type === "radio"
                ? field.checked && !field.defaultChecked
                : field.value !== field.defaultValue
            )
              waiting.add(field);
          const held = [...waiting].map(
            (field) => [field, field.value] as const,
          );
          run(root, core);
          for (const [field, value] of held) {
            if (field.type === "radio") field.checked = true;
            else field.value = value;
            field.dispatchEvent(new Event("change", { bubbles: true }));
          }
          for (const detail of told)
            root.dispatchEvent(new CustomEvent("mzizi:do", { detail }));
        },
        () => (started = false),
      );
    };
    root.addEventListener("change", note);
    root.addEventListener("mzizi:do", hear);
    for (const type of ["pointerdown", "focusin"])
      root.addEventListener(type, start, { passive: true });
    const { saveData } =
      (navigator as { connection?: { saveData?: boolean } }).connection ?? {};
    if (!saveData) {
      const quiet = () => (window.requestIdleCallback ?? setTimeout)(start);
      if (document.readyState === "complete") quiet();
      else addEventListener("load", quiet, { once: true });
    }
  }
}
