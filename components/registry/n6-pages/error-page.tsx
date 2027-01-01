"use client"

import { Button } from "@/components/ui/button"
import { ArrowLeft, Home } from "@/lib/icons"

interface ErrorPageProps {
  code?: 404 | 500 | 503
  title?: string
  description?: string
}

function ErrorPage({ code = 404, title, description }: ErrorPageProps) {
  const defaults: Record<number, { title: string; description: string }> = {
    404: {
      title: "Page not found",
      description: "The page you are looking for does not exist or has been moved.",
    },
    500: {
      title: "Something went wrong",
      description: "An unexpected error occurred. Our team has been notified.",
    },
    503: {
      title: "Service unavailable",
      description: "We are performing maintenance. Please try again shortly.",
    },
  }

  const resolvedTitle = title ?? defaults[code]?.title ?? "Error"
  const resolvedDescription = description ?? defaults[code]?.description ?? "An error occurred."

  return (
    <div
      data-slot="error-page"
      data-portal="https://mzizi.dev/components/error-page"
      role="alert"
      aria-live="assertive"
      className="flex min-h-screen flex-col items-center justify-center bg-background px-4"
    >
      <div className="text-center">
        {/* Mukoko logo mark */}
        <div className="mx-auto mb-6 flex size-12 items-center justify-center rounded-[var(--radius-xl,17px)] bg-muted">
          <span className="font-serif text-xl font-bold text-status-info-text">m</span>
        </div>

        {/* Error code */}
        <p className="text-[8.0625rem] leading-none font-bold text-muted-foreground/20 sm:text-[12rem]">
          {code}
        </p>

        {/* Title and description */}
        <h1 className="-mt-4 font-serif text-2xl font-semibold text-foreground sm:text-3xl">
          {resolvedTitle}
        </h1>
        <p className="mt-2 max-w-md text-sm text-muted-foreground">{resolvedDescription}</p>

        {/* Actions */}
        <div className="mt-8 flex items-center justify-center gap-3">
          {/*
            Was `<a href="javascript:history.back()">`. A `javascript:` URL is
            blocked by any Content-Security-Policy without `unsafe-inline`, so
            in a consumer app with a CSP — which an app shipping an error page
            probably has — the button rendered and did nothing. It is also not
            a link: it navigates history rather than to an href, so it has no
            meaningful target for middle-click or "open in new tab", and screen
            readers announced a link with no destination.
          */}
          <Button variant="outline" type="button" onClick={() => window.history.back()}>
            <ArrowLeft className="size-4" />
            Go back
          </Button>
          <Button asChild>
            <a href="/">
              <Home className="size-4" />
              Go home
            </a>
          </Button>
        </div>
      </div>

      {/* Mineral accent at bottom */}
      <div className="fixed bottom-0 left-0 flex h-1 w-full">
        <div className="flex-1 bg-status-info" />
        <div className="flex-1 bg-status-premium" />
        <div className="flex-1 bg-status-success" />
        <div className="flex-1 bg-status-warning" />
        <div className="flex-1 bg-status-danger" />
      </div>
    </div>
  )
}

export { ErrorPage }
export type { ErrorPageProps }
