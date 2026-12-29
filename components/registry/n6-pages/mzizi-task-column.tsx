/**
 * TaskColumn (React) — one column of a board: its name, how many are in it, and
 * its tasks (`<li>` elements as the children, each holding a TaskItem). Put the
 * columns in one element with `data-slot="task-columns"`: they stand beside each
 * other where there is room and under each other on a phone, so nothing scrolls
 * sideways.
 *
 * It carries no class: the look is in `styles/pattern/mzizi-workspace.css`,
 * which an app loads once.
 *
 * Implements contract `app/task-column` beside `mzizi-task-column.astro`, with
 * the same markup.
 */
import type { ReactNode } from "react";

interface TaskColumnProps {
  title: string;
  /** Unique on the page: it names the column. */
  id: string;
  count?: number;
  /** Said when the column holds nothing. */
  empty?: string;
  level?: 2 | 3;
  children?: ReactNode;
}

function TaskColumn({
  title,
  id,
  count,
  empty,
  level = 2,
  children,
}: TaskColumnProps) {
  const Heading = `h${level}` as "h2" | "h3";
  return (
    <section data-slot="mzizi-task-column" aria-labelledby={id}>
      <Heading id={id} data-slot="task-column-title">
        {title}
        {count !== undefined && (
          <>
            {" "}
            <span data-slot="task-column-count">{count}</span>
          </>
        )}
      </Heading>
      {empty === undefined ? (
        <ul role="list" data-slot="task-column-list">
          {children}
        </ul>
      ) : (
        <p data-slot="task-column-empty">{empty}</p>
      )}
    </section>
  );
}

export { TaskColumn, type TaskColumnProps };
