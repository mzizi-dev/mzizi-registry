import * as React from "react";

import { cn } from "@/lib/ui-utils";
import {
  alertDescriptionClasses,
  alertTitleClasses,
  alertVariants,
} from "@/lib/ui-variants";

/**
 * Alert — the Dashboard Standard alert (`contracts/app/alert`), held to that whole
 * contract: `role="alert"`, `title` as the heading line and `children` as the
 * description, with info, success and warning as status-container colours. The React
 * twin of `app-alert.astro`; a server component. The registry primitive is `alert`.
 */
export function Alert({
  variant,
  title,
  className,
  state,
  look,
  children,
}: {
  variant?: "default" | "info" | "success" | "warning" | "destructive";
  title?: string;
  className?: string;
  /** Extra data attribute, e.g. which state a StateMessage shows. */
  state?: string;
  /** "plain" draws no edge or fill, for standing inside a card. */
  look?: "card" | "plain";
  children?: React.ReactNode;
}) {
  return (
    <div
      role="alert"
      data-slot="alert"
      data-state={state}
      data-look={look === "plain" ? "plain" : undefined}
      className={cn(
        alertVariants({ variant }),
        look === "plain" && "border-0 bg-transparent px-1 py-1",
        className,
      )}
    >
      {title && (
        <p data-slot="alert-title" className={alertTitleClasses}>
          {title}
        </p>
      )}
      {children != null && children !== false && (
        <div data-slot="alert-description" className={alertDescriptionClasses}>
          {children}
        </div>
      )}
    </div>
  );
}
