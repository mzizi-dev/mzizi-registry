/**
 * The states a task can be in, with the picture and the words of each. Shared by
 * the Astro and React builds of `mzizi-task-item`. Tied to no product's records:
 * an app says which of its own states is which.
 */
import type { IconName } from "./site-icons";

export type TaskState =
  | "todo"
  | "queued"
  | "running"
  | "needs-input"
  | "review"
  | "done"
  | "failed"
  | "stopped";

export const TASK_STATES: Record<TaskState, { icon: IconName; label: string }> =
  {
    todo: { icon: "circle", label: "To do" },
    queued: { icon: "clock", label: "Waiting to start" },
    running: { icon: "loader", label: "In progress" },
    "needs-input": { icon: "alert-circle", label: "Needs an answer" },
    review: { icon: "eye", label: "Ready to review" },
    done: { icon: "check-circle", label: "Done" },
    failed: { icon: "close-circle", label: "Failed" },
    stopped: { icon: "square", label: "Stopped" },
  };

export interface TaskProgress {
  done: number;
  total: number;
  /** Said and drawn, such as "2 of 5". */
  label?: string;
}

/** An app-owned attention signal, independent of lifecycle state. */
export interface TaskAttention {
  kind: "unread" | "needs-attention";
  /** Localized reason, not inferred from the lifecycle state. */
  label: string;
}
