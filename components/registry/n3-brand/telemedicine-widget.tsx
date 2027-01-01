"use client"

import * as React from "react"
import { cn } from "@/lib/utils"
import { Camera, CameraOff, Mic, MicOff, PhoneOff } from "@/lib/icons"

type CallStatus = "connecting" | "active" | "paused" | "ended"

interface TelemedicineWidgetProps extends React.ComponentProps<"div"> {
  providerName: string
  providerAvatar?: string
  status?: CallStatus
  elapsed?: number
  micOn?: boolean
  cameraOn?: boolean
  onToggleMic?: () => void
  onToggleCamera?: () => void
  onEndCall?: () => void
}

function formatElapsed(s: number): string {
  const m = Math.floor(s / 60)
  const sec = s % 60
  return `${m}:${sec.toString().padStart(2, "0")}`
}

function TelemedicineWidget({
  providerName,
  providerAvatar,
  status = "connecting",
  elapsed = 0,
  micOn = true,
  cameraOn = true,
  onToggleMic,
  onToggleCamera,
  onEndCall,
  className,
  ...props
}: TelemedicineWidgetProps) {
  return (
    <div
      data-slot="telemedicine-widget"
      data-portal="https://mzizi.dev/components/telemedicine-widget"
      className={cn(
        "overflow-hidden rounded-[var(--radius-xl,17px)] border border-border bg-muted",
        className
      )}
      {...props}
    >
      {/* Video area */}
      <div className="relative flex aspect-video items-center justify-center bg-card">
        <div className="flex flex-col items-center gap-2">
          <div className="flex size-16 items-center justify-center rounded-full bg-muted text-xl font-medium text-foreground">
            {providerAvatar ? (
              <img src={providerAvatar} alt="" className="size-full rounded-full object-cover" />
            ) : (
              providerName.charAt(0)
            )}
          </div>
          <span className="text-sm font-medium text-foreground">{providerName}</span>
          <span className="text-xs text-muted-foreground">
            {status === "connecting"
              ? "Connecting…"
              : status === "active"
                ? formatElapsed(elapsed)
                : status === "paused"
                  ? "On hold"
                  : "Call ended"}
          </span>
        </div>

        {/* Connection pulse */}
        {status === "connecting" && (
          <div className="absolute inset-0 flex items-center justify-center">
            <div className="absolute size-24 animate-ping rounded-full bg-status-success/10" />
          </div>
        )}

        {/* Self preview (bottom right) */}
        {status === "active" && cameraOn && (
          <div className="absolute right-3 bottom-3 h-20 w-28 rounded-[var(--radius-md,12px)] border border-white/10 bg-[#2A2A2A]" />
        )}
      </div>

      {/* Controls bar */}
      <div className="flex items-center justify-center gap-3 py-4">
        <button
          onClick={onToggleMic}
          aria-label={micOn ? "Mute" : "Unmute"}
          className={cn(
            "flex size-12 items-center justify-center rounded-full transition-colors",
            micOn ? "bg-secondary text-foreground ring-1 ring-border-control ring-inset hover:bg-secondary/80" : "bg-destructive text-destructive-foreground"
          )}
        >
          {micOn ? (
            <Mic className="size-5" aria-hidden="true" />
          ) : (
            <MicOff className="size-5" aria-hidden="true" />
          )}
        </button>
        <button
          onClick={onToggleCamera}
          aria-label={cameraOn ? "Camera off" : "Camera on"}
          className={cn(
            "flex size-12 items-center justify-center rounded-full transition-colors",
            cameraOn ? "bg-secondary text-foreground ring-1 ring-border-control ring-inset hover:bg-secondary/80" : "bg-foreground text-background"
          )}
        >
          {cameraOn ? (
            <Camera className="size-5" aria-hidden="true" />
          ) : (
            <CameraOff className="size-5" aria-hidden="true" />
          )}
        </button>
        <button
          onClick={onEndCall}
          aria-label="End call"
          className="flex size-14 items-center justify-center rounded-full bg-destructive text-lg text-destructive-foreground shadow-lg hover:bg-destructive/80"
        >
          <PhoneOff className="size-5" aria-hidden="true" />
        </button>
      </div>
    </div>
  )
}

export { TelemedicineWidget }
export type { TelemedicineWidgetProps }
