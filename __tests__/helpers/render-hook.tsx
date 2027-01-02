/** Runs a hook in a component of its own, for the tests of a hook that no part draws. */
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, vi } from "vitest";

const open = new Set<Root>();

export function renderHook<Result, Props = undefined>(
  hook: (props: Props) => Result,
  initialProps?: Props,
) {
  const result = { current: undefined as Result };
  const root = createRoot(document.createElement("div"));
  open.add(root);
  const Host = ({ given }: { given: Props }) => {
    result.current = hook(given);
    return null;
  };
  const rerender = (given: Props) =>
    act(() => root.render(<Host given={given} />));
  rerender(initialProps as Props);
  const unmount = () => {
    open.delete(root);
    act(() => root.unmount());
  };
  return { result, rerender, unmount };
}

/** Until this holds, with what React has to do in between done. */
export const until = (holds: () => void) =>
  vi.waitFor(async () => {
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 0));
    });
    holds();
  });

afterEach(() => {
  for (const root of open) act(() => root.unmount());
  open.clear();
});
