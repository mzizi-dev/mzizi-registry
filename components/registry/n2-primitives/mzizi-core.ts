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
 *   data-bind="text:total.text"   this shows that, whenever it changes
 *   data-live                     hidden until the rules are here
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
export interface Answer<View = Record<string, unknown>, State = Record<string, unknown>> {
  view: View;
  state: State;
  /** What the app should hear: "changed", "send". */
  event: string | null;
  /** What a screen reader should say. */
  say: string | null;
}

/** What a person did: the action's name, and what the control holds. */
export interface Action {
  do: string;
  value?: string;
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
    .reduce<unknown>((at, key) => (at as Record<string, unknown> | null)?.[key], view);
}

/** Shows a view in the elements of a part that are bound to it. */
function show(root: HTMLElement, view: unknown): void {
  for (const element of root.querySelectorAll<HTMLElement>("[data-bind]"))
    for (const pair of element.dataset.bind!.split(" ")) {
      const [name, path] = pair.split(":") as [string, string];
      const value = read(view, path);
      if (name === "text") {
        const text = String(value ?? "");
        // A text that is the same is left alone: a screen reader reads one that is set again.
        if (element.textContent !== text) element.textContent = text;
      } else if (typeof value === "boolean" && name in element)
        (element as unknown as Record<string, boolean>)[name] = value;
      else if (name === "value") (element as HTMLInputElement).value = String(value ?? "");
      else if (value == null) element.removeAttribute(name);
      else element.setAttribute(name, String(value));
    }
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
  const act = (action?: Action): Answer => {
    const answer: Answer = step(core, part, { props, state, action });
    state = answer.state;
    show(root, { ...answer.view, say: answer.say });
    return answer;
  };
  act();
  for (const element of root.querySelectorAll<HTMLElement>("[data-live]")) {
    element.hidden = false;
    element.removeAttribute("data-live");
  }
  for (const type of EVENTS)
    root.addEventListener(type, (event) => {
      const from = (event.target as Element).closest<HTMLInputElement>(`[data-on-${type}]`);
      if (!from) return;
      const answer = act({ do: from.getAttribute(`data-on-${type}`)!, value: from.value });
      // The app hears it from the part, with what the person has now. Where it takes what was
      // sent into its own hands with preventDefault, the form stays where it is.
      const go =
        !answer.event ||
        root.dispatchEvent(
          new CustomEvent(`mzizi:${answer.event}`, {
            bubbles: true,
            cancelable: true,
            detail: answer.state,
          }),
        );
      if (type === "submit" && !(answer.event && go)) event.preventDefault();
    });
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
    for (const tip of document.querySelectorAll<HTMLElement>('[data-slot="tooltip"]'))
      if (tip.matches(":hover, :focus-within")) tip.dataset.quiet = "";
  });
  const back = (event: Event) => {
    const tip = (event.target as Element).closest?.<HTMLElement>("[data-quiet]");
    const to = (event as FocusEvent | PointerEvent).relatedTarget as Node | null;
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
  for (const root of document.querySelectorAll<HTMLElement>("[data-core][data-core-src]")) {
    if (ready.has(root)) continue;
    ready.add(root);
    let started = false;
    // What the person did before the rules came, in the order they did it.
    const waiting = new Set<HTMLInputElement>();
    const note = (event: Event) => {
      const field = (event.target as Element).closest<HTMLInputElement>("[data-on-change]");
      if (field) waiting.add(field);
    };
    const start = () => {
      if (started) return;
      started = true;
      load(root.dataset.coreSrc!).then(
        (core) => {
          root.removeEventListener("change", note);
          // A browser that comes back to a page fills its form again without saying so.
          for (const field of root.querySelectorAll<HTMLInputElement>("[data-on-change]"))
            if (field.type === "radio" ? field.checked && !field.defaultChecked : field.value !== field.defaultValue)
              waiting.add(field);
          const held = [...waiting].map((field) => [field, field.value] as const);
          run(root, core);
          for (const [field, value] of held) {
            if (field.type === "radio") field.checked = true;
            else field.value = value;
            field.dispatchEvent(new Event("change", { bubbles: true }));
          }
        },
        () => (started = false),
      );
    };
    root.addEventListener("change", note);
    for (const type of ["pointerdown", "focusin"]) root.addEventListener(type, start, { passive: true });
    const { saveData } = (navigator as { connection?: { saveData?: boolean } }).connection ?? {};
    if (!saveData) {
      const quiet = () => (window.requestIdleCallback ?? setTimeout)(start);
      if (document.readyState === "complete") quiet();
      else addEventListener("load", quiet, { once: true });
    }
  }
}
