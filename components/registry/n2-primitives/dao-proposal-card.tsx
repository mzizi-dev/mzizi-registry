"use client"

import * as React from "react"
import { cn } from "@/lib/utils"

type ProposalStatus = "active" | "passed" | "rejected" | "pending" | "executed"

interface DaoProposalCardProps extends React.ComponentProps<"div"> {
  title: string
  description?: string
  proposerName: string
  proposerAvatar?: string
  status: ProposalStatus
  votesFor: number
  votesAgainst: number
  votesAbstain?: number
  quorumPct?: number
  currentQuorumPct?: number
  deadline?: Date | string
  onVote?: (vote: "for" | "against" | "abstain") => void
  userVote?: "for" | "against" | "abstain" | null
}

const statusStyles: Record<ProposalStatus, string> = {
  active: "bg-status-success-container text-status-success-on-container",
  passed: "bg-status-info-container text-status-info-on-container",
  rejected: "bg-destructive-container text-destructive-text",
  pending: "bg-status-warning-container text-status-warning-on-container",
  executed: "bg-muted text-muted-foreground",
}

function DaoProposalCard({
  title,
  description,
  proposerName,
  proposerAvatar,
  status,
  votesFor,
  votesAgainst,
  votesAbstain = 0,
  quorumPct,
  currentQuorumPct,
  deadline,
  onVote,
  userVote,
  className,
  ...props
}: DaoProposalCardProps) {
  const totalVotes = votesFor + votesAgainst + votesAbstain
  const forPct = totalVotes > 0 ? (votesFor / totalVotes) * 100 : 0
  const againstPct = totalVotes > 0 ? (votesAgainst / totalVotes) * 100 : 0

  return (
    <div
      data-slot="dao-proposal-card"
      data-portal="https://mzizi.dev/components/dao-proposal-card"
      role="article"
      className={cn("rounded-[var(--radius-xl,17px)] shadow-soft bg-card p-5", className)}
      {...props}
    >
      <div className="flex items-start justify-between gap-2">
        <h3 className="text-sm font-semibold" style={{ fontFamily: "var(--font-serif, serif)" }}>
          {title}
        </h3>
        <span
          className={cn(
            "shrink-0 rounded-full px-2 py-0.5 text-sm font-medium capitalize",
            statusStyles[status]
          )}
        >
          {status}
        </span>
      </div>
      {description && (
        <p className="mt-1.5 line-clamp-2 text-xs text-muted-foreground">{description}</p>
      )}

      <div className="mt-1.5 flex items-center gap-2 text-xs text-muted-foreground">
        <div className="flex h-6 min-w-6 px-1 items-center justify-center rounded-full bg-muted text-sm font-medium leading-none">
          {proposerAvatar ? (
            <img src={proposerAvatar} alt="" className="size-full rounded-full object-cover" />
          ) : (
            proposerName.charAt(0)
          )}
        </div>
        <span>{proposerName}</span>
        {deadline && <span>· Ends {new Date(deadline).toLocaleDateString()}</span>}
      </div>

      {/* Vote bar */}
      <div className="mt-4">
        <div className="flex h-2 overflow-hidden rounded-full bg-muted">
          <div
            className="h-full bg-status-success"
            style={{ width: `${forPct}%` }}
          />
          <div className="h-full bg-destructive" style={{ width: `${againstPct}%` }} />
        </div>
        <div className="mt-1.5 flex justify-between text-sm">
          <span className="text-status-success-text">
            For {votesFor.toLocaleString()} ({forPct.toFixed(0)}%)
          </span>
          <span className="text-destructive-text">
            Against {votesAgainst.toLocaleString()} ({againstPct.toFixed(0)}%)
          </span>
        </div>
        {quorumPct !== undefined && currentQuorumPct !== undefined && (
          <div className="mt-1 text-sm text-muted-foreground">
            Quorum: {currentQuorumPct.toFixed(0)}% / {quorumPct}% required
          </div>
        )}
      </div>

      {/* Vote actions */}
      {onVote && status === "active" && !userVote && (
        <div className="mt-3 flex gap-2">
          <button
            onClick={() => onVote("for")}
            className="h-9 flex-1 rounded-full bg-status-success-container text-xs font-medium text-status-success-on-container"
          >
            For
          </button>
          <button
            onClick={() => onVote("against")}
            className="h-9 flex-1 rounded-full bg-destructive-container text-xs font-medium text-destructive-text"
          >
            Against
          </button>
          <button
            onClick={() => onVote("abstain")}
            className="h-9 flex-1 rounded-full bg-secondary text-xs font-medium text-muted-foreground"
          >
            Abstain
          </button>
        </div>
      )}
      {userVote && (
        <div className="mt-3 text-xs text-muted-foreground">
          You voted: <span className="font-medium capitalize">{userVote}</span>
        </div>
      )}
    </div>
  )
}

export { DaoProposalCard }
export type { DaoProposalCardProps }
