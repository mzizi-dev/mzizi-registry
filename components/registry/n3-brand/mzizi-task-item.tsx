/**
 * TaskItem (React) — one task, as a row in a list or a card on a board: the
 * same markup in both, so an app moves between them by changing `look`. Its
 * state is always a picture and words, never a colour alone. What is not given
 * is not drawn.
 *
 * With `tick` a box to tick stands where the picture would, named by `tick`,
 * and `onTick` hears of it. `preview` is what the task made, `review` accepts it
 * or sends it back, `control` is a menu or the buttons that move it (dragging
 * can only ever be an extra).
 *
 * It carries no class: the look is in `styles/pattern/mzizi-workspace.css`,
 * which an app loads once.
 *
 * Implements contract `app/task-item` beside `mzizi-task-item.astro`, with the
 * same markup.
 */
import type { ReactNode } from "react";

import { Icon } from "@/components/ui/site-icon";
import { safeHref } from "@/lib/markdown-parse";
import {
  TASK_STATES,
  type TaskAttention,
  type TaskProgress,
  type TaskState,
} from "@/lib/mzizi-task-state";

interface TaskItemProps {
  title: string;
  /** A short, app-provided description of the task. */
  description?: string | null;
  /** A named attention marker; the app supplies the reason, not inferred from state. */
  attention?: TaskAttention | null;
  state: TaskState;
  /** The state in words, in the reader's language. Null when the list it stands in already says it. */
  stateLabel?: string | null;
  look?: "row" | "card";
  /** The task's own page. */
  href?: string;
  /** The project it belongs to. */
  project?: string | null;
  /** When, in short words, such as "Today". */
  when?: string | null;
  assignee?: string | null;
  progress?: TaskProgress | null;
  /** Names the box to tick, and must hold the title: "Mark Buy seed as done". Leave it out when a person may not finish it. */
  tick?: string;
  onTick?: (done: boolean) => void;
  /** The app's own id for it, on `data-task`. */
  task?: string;
  preview?: ReactNode;
  review?: ReactNode;
  control?: ReactNode;
}

const has = (node: ReactNode) =>
  node !== undefined && node !== null && node !== false;

function TaskItem({
  title,
  description,
  attention,
  state,
  stateLabel = TASK_STATES[state].label,
  look = "row",
  href: address,
  project,
  when,
  assignee,
  progress,
  tick,
  onTick,
  task,
  preview,
  review,
  control,
}: TaskItemProps) {
  const done = state === "done";
  // An address that runs a script is never drawn as a link.
  const href =
    address === undefined ? undefined : (safeHref(address) ?? undefined);
  const about = [
    { slot: "task-state", text: stateLabel },
    { slot: "task-project", text: project },
    { slot: "task-assignee", text: assignee },
    { slot: "task-when", text: when },
  ].filter((part) => part.text);
  const text = (
    <>
      <span data-slot="task-title">
        {title}
        {attention?.label.trim() && (
          <span
            data-slot="task-attention"
            data-attention={attention.kind}
            role="img"
            aria-label={attention.label.trim()}
          />
        )}
      </span>
      {description?.trim() && (
        <span data-slot="task-description">{description}</span>
      )}
      {about.length > 0 && (
        <span data-slot="task-about">
          {about.map(({ slot, text }) => (
            <span key={slot} data-slot={slot}>
              {text}{" "}
            </span>
          ))}
        </span>
      )}
    </>
  );
  const progressLabel =
    progress && (progress.label ?? `${progress.done} of ${progress.total}`);
  return (
    <div
      data-slot="mzizi-task-item"
      data-look={look}
      data-state={state}
      data-task={task}
    >
      {tick === undefined ? (
        <span data-slot="task-mark">
          <Icon name={TASK_STATES[state].icon} />
        </span>
      ) : (
        <label data-slot="task-tick">
          {onTick ? (
            <input
              type="checkbox"
              aria-label={tick}
              checked={done}
              onChange={(e) => onTick(e.currentTarget.checked)}
            />
          ) : (
            <input
              key={state}
              type="checkbox"
              aria-label={tick}
              defaultChecked={done}
            />
          )}
        </label>
      )}
      {href === undefined ? (
        <div data-slot="task-text">{text}</div>
      ) : (
        <a href={href} data-slot="task-text">
          {text}
        </a>
      )}
      {has(control) && <div data-slot="task-control">{control}</div>}
      {progress && (
        <span data-slot="task-progress">
          <progress
            value={progress.done}
            max={progress.total}
            aria-label={progressLabel ?? undefined}
          />
          <span aria-hidden="true">{progressLabel}</span>
        </span>
      )}
      {has(preview) && <div data-slot="task-preview">{preview}</div>}
      {has(review) && <div data-slot="task-review">{review}</div>}
    </div>
  );
}

export { TaskItem, type TaskItemProps };
