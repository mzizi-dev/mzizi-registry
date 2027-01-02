/**
 * The parts of Data, Chat, Content, Work, Health, Developer, Safety, Assurance and Foundations,
 * with what each shows when things go wrong. `__tests__/components/error-versions.test.tsx`
 * runs the same checks on every one.
 */
import * as React from "react"

import { ChatList } from "@/components/registry/n3-brand/chat-list"
import { MessageThread } from "@/components/registry/n3-brand/message-thread"
import { MziziConversationRow } from "@/components/registry/n3-brand/mzizi-conversation-row"
import { MziziGroupCard } from "@/components/registry/n3-brand/mzizi-group-card"
import { MziziMessageBubble } from "@/components/registry/n3-brand/mzizi-message-bubble"
import { Poll } from "@/components/registry/n3-brand/poll"
import { ChapterList } from "@/components/registry/n3-brand/chapter-list"
import { CommentThread } from "@/components/registry/n3-brand/comment-thread"
import { MziziArticleCard } from "@/components/registry/n3-brand/mzizi-article-card"
import {
  MziziImageGallery,
  MziziMediaMessage,
  MziziReaderMode,
} from "@/components/registry/n3-brand/mzizi-media"
import { MziziReviewCard } from "@/components/registry/n3-brand/mzizi-review-card"
import { MziziSourceBadge } from "@/components/registry/n3-brand/mzizi-source-badge"
import { PresetPicker } from "@/components/registry/n3-brand/preset-picker"
import { ReviewCard } from "@/components/registry/n3-brand/review-card"
import { MziziGaugeCard } from "@/components/registry/n3-brand/mzizi-gauge-card"
import { MziziHeroStat } from "@/components/registry/n3-brand/mzizi-hero-stat"
import { MziziStatsRow } from "@/components/registry/n3-brand/mzizi-stats-row"
import { MziziTimeline } from "@/components/registry/n3-brand/mzizi-timeline"
import { MziziApplicationTracker } from "@/components/registry/n3-brand/mzizi-application-tracker"
import { MziziJobCard } from "@/components/registry/n3-brand/mzizi-job-card"
import { MziziLessonCard } from "@/components/registry/n3-brand/mzizi-lesson-card"
import { MziziPhraseCard } from "@/components/registry/n3-brand/mzizi-phrase-card"
import { NoteCard } from "@/components/registry/n3-brand/note-card"
import { TodoItem } from "@/components/registry/n3-brand/todo-item"
import { MziziHealthDashboard } from "@/components/registry/n3-brand/mzizi-health-dashboard"
import { VitalsDisplay } from "@/components/registry/n3-brand/vitals-display"
import { CodeTabs } from "@/components/registry/n3-brand/code-tabs"
import { EndpointCard } from "@/components/registry/n3-brand/endpoint-card"
import { EnvEditor } from "@/components/registry/n3-brand/env-editor"
import { WebhookCard } from "@/components/registry/n3-brand/webhook-card"
import { DetailPanel } from "@/components/registry/n2-primitives/app-detail-panel"
import { ArcGauge } from "@/components/registry/n2-primitives/arc-gauge"
import { CanvasChart } from "@/components/registry/n2-primitives/canvas-chart"
import { DescriptionList } from "@/components/registry/n2-primitives/description-list"
import { InfoRow } from "@/components/registry/n2-primitives/info-row"
import { KPICard } from "@/components/registry/n2-primitives/kpi-card"
import { PropertyList } from "@/components/registry/n2-primitives/property-list"
import { TimeSeriesChart } from "@/components/registry/n2-primitives/time-series-chart"
import { MziziListView } from "@/components/registry/n1-tokens/mzizi-data"
import { AnalyticsDashboardPage } from "@/components/registry/n6-pages/analytics-dashboard-page"
import { APIExplorerPage } from "@/components/registry/n6-pages/api-explorer-page"
import { ArticlePage } from "@/components/registry/n6-pages/article-page"
import { ChatPage } from "@/components/registry/n6-pages/chat-page"
import { ConsoleDashboardPage } from "@/components/registry/n6-pages/console-dashboard-page"
import { DataExplorerPage } from "@/components/registry/n6-pages/data-explorer-page"
import { HealthDashboardPage } from "@/components/registry/n6-pages/health-dashboard-page"
import { InfrastructurePage } from "@/components/registry/n6-pages/infrastructure-page"
import { JobBoardPage } from "@/components/registry/n6-pages/job-board-page"
import { LearningPage } from "@/components/registry/n6-pages/learning-page"
import { LogsPage } from "@/components/registry/n6-pages/logs-page"
import { MediaPlayerPage } from "@/components/registry/n6-pages/media-player-page"
import { ReportPage } from "@/components/registry/n6-pages/report-page"
import { SocialFeedPage } from "@/components/registry/n6-pages/social-feed-page"
import { MziziSection } from "@/components/registry/n5-resilience/mzizi-section"
import { MziziPlatformHealth } from "@/components/registry/n8-assurance/mzizi-platform-health"

export interface Versions {
  /** What the part is called by default: "<name> couldn't load". */
  name: string
  /** It has room for one small button only: the title is the button's name. */
  inline?: boolean
  /** The request went wrong. */
  failed?: (props: { state: "failed" | "missing"; onRetry?: () => void }) => React.ReactNode
  /** The list has nothing in it, and the title it then shows. */
  empty?: { title: string; draw: () => React.ReactNode }
  /** Something the app gave it throws, or a record has something missing. */
  broken?: () => React.ReactNode
  /** The smaller part that the failure stays in, where that is not the whole part. */
  breaks?: string
  /** What is still there beside the smaller part that failed. */
  keeps?: string
}

export const Broken = (): React.ReactNode => {
  throw new Error("connect postgres://admin@10.0.0.4")
}

const none = null as never
const noop = () => {}

export const FAMILY_PARTS: Record<string, Versions> = {
  // Data
  "analytics-dashboard-page": {
    name: "Analytics",
    failed: (p) => <AnalyticsDashboardPage {...p} />,
    broken: () => (
      <AnalyticsDashboardPage kpis={[none]}>
        <p>A chart</p>
      </AnalyticsDashboardPage>
    ),
    breaks: "Key metrics",
    keeps: "A chart",
  },
  "app-detail-panel": {
    name: "Tendai",
    empty: {
      title: "No details yet",
      draw: () => <DetailPanel title="Tendai" items={[]} />,
    },
  },
  "arc-gauge": {
    name: "Battery",
    inline: true,
    failed: (p) => <ArcGauge percent={0} value="" ariaLabel="Battery" {...p} />,
  },
  "canvas-chart": {
    name: "Rain",
    failed: (p) => (
      <CanvasChart type="line" data={{ datasets: [] }} config={{}} ariaLabel="Rain" {...p} />
    ),
    broken: () => (
      <CanvasChart type="line" data={{ datasets: [] }} config={none} ariaLabel="Rain" />
    ),
  },
  "data-explorer-page": {
    name: "Rainfall",
    failed: (p) => <DataExplorerPage datasetName="Rainfall" {...p} />,
    broken: () => (
      <DataExplorerPage datasetName="Rainfall" queryBuilder={<p>The query box</p>}>
        <Broken />
      </DataExplorerPage>
    ),
    keeps: "The query box",
  },
  "description-list": {
    name: "Details",
    empty: {
      title: "No details yet",
      draw: () => <DescriptionList items={[]} />,
    },
  },
  "info-row": {
    name: "Phone",
    inline: true,
    failed: (p) => <InfoRow label="Phone" value="" {...p} />,
    broken: () => <InfoRow label="Phone" value={<Broken />} />,
    keeps: "Phone",
  },
  "kpi-card": {
    name: "Visits",
    inline: true,
    failed: (p) => <KPICard label="Visits" value="" {...p} />,
    broken: () => <KPICard label="Visits" value={{} as never} />,
    keeps: "Visits",
  },
  "mzizi-gauge-card": {
    name: "Sunshine",
    inline: true,
    failed: (p) => <MziziGaugeCard label="Sunshine" value="" percent={0} {...p} />,
    broken: () => <MziziGaugeCard label="Sunshine" value={{} as never} percent={0} />,
    keeps: "Sunshine",
  },
  "mzizi-hero-stat": {
    name: "Harare now",
    failed: (p) => <MziziHeroStat title="Harare now" value="" {...p} />,
    broken: () => <MziziHeroStat title="Harare now" value="21" secondaryStats={[none]} />,
  },
  "mzizi-stats-row": {
    name: "Statistics",
    failed: (p) => <MziziStatsRow stats={[]} {...p} />,
    empty: {
      title: "No figures yet",
      draw: () => <MziziStatsRow stats={[]} />,
    },
    broken: () => <MziziStatsRow stats={[none]} />,
  },
  "mzizi-timeline": {
    name: "Timeline",
    failed: (p) => <MziziTimeline items={[]} {...p} />,
    broken: () => <MziziTimeline items={[none]} />,
  },
  "property-list": {
    name: "Details",
    empty: { title: "No details yet", draw: () => <PropertyList items={[]} /> },
  },
  "report-page": {
    name: "Harvest 2026",
    failed: (p) => <ReportPage title="Harvest 2026" {...p} />,
    broken: () => (
      <ReportPage title="Harvest 2026">
        <p>The first chapter</p>
        <Broken />
      </ReportPage>
    ),
    breaks: "This part",
    keeps: "The first chapter",
  },
  "time-series-chart": {
    name: "Rain by hour",
    failed: (p) => (
      <TimeSeriesChart data={[]} labelKey="t" series={[]} ariaLabel="Rain by hour" {...p} />
    ),
    empty: {
      title: "No readings yet",
      draw: () => <TimeSeriesChart data={[]} labelKey="t" series={[]} />,
    },
    broken: () => <TimeSeriesChart data={none} labelKey="t" series={[]} ariaLabel="Rain by hour" />,
  },

  // Chat
  "chat-list": {
    name: "Conversations",
    failed: (p) => <ChatList conversations={[]} {...p} />,
    empty: {
      title: "No conversations yet",
      draw: () => <ChatList conversations={[]} />,
    },
    broken: () => (
      <ChatList
        conversations={[
          none,
          {
            id: "2",
            name: "Rudo Moyo",
            lastMessage: "See you there",
            timestamp: "9:12",
          },
        ]}
      />
    ),
    breaks: "This conversation",
    keeps: "Rudo Moyo",
  },
  "chat-page": {
    name: "Messages",
    failed: (p) => <ChatPage {...p} />,
    broken: () => (
      <ChatPage title="Rudo" variant="conversation" inputArea={<p>The box</p>}>
        {[<Broken key="a" />, <p key="b">See you there</p>]}
      </ChatPage>
    ),
    breaks: "This part",
    keeps: "See you there",
  },
  "message-thread": {
    name: "Messages",
    failed: (p) => <MessageThread messages={[]} {...p} />,
    empty: {
      title: "No messages yet",
      draw: () => <MessageThread messages={[]} />,
    },
    broken: () => (
      <MessageThread
        messages={[
          none,
          {
            id: "2",
            sender: "Rudo",
            content: "See you there",
            timestamp: "9:12",
          },
        ]}
      />
    ),
    breaks: "This message",
    keeps: "See you there",
  },
  "mzizi-conversation-row": {
    name: "The chat with Rudo",
    inline: true,
    failed: (p) => <MziziConversationRow name="Rudo" {...p} />,
    broken: () => <MziziConversationRow name={none} />,
    breaks: "This conversation",
  },
  "mzizi-group-card": {
    name: "Beekeepers",
    failed: (p) => <MziziGroupCard name="Beekeepers" memberCount={0} {...p} />,
    broken: () => <MziziGroupCard name="Beekeepers" memberCount={none} />,
  },
  "mzizi-message-bubble": {
    name: "This message",
    inline: true,
    failed: (p) => <MziziMessageBubble content="" {...p} />,
    broken: () => <MziziMessageBubble content={{} as never} senderName="Rudo" />,
    keeps: "Rudo",
  },
  poll: {
    name: "Lunch?",
    empty: {
      title: "No choices yet",
      draw: () => <Poll question="Lunch?" options={[]} totalVotes={0} />,
    },
  },

  // Content
  "article-page": {
    name: "This article",
    failed: (p) => <ArticlePage title="Bees" {...p} />,
    broken: () => (
      <ArticlePage title="Bees">
        <p>The first paragraph</p>
        <Broken />
      </ArticlePage>
    ),
    breaks: "This part",
    keeps: "The first paragraph",
  },
  "chapter-list": {
    name: "Chapters",
    empty: {
      title: "No chapters yet",
      draw: () => <ChapterList chapters={[]} />,
    },
  },
  "comment-thread": {
    name: "Comments",
    failed: (p) => <CommentThread comments={[]} {...p} />,
    empty: {
      title: "No comments yet",
      draw: () => <CommentThread comments={[]} />,
    },
    broken: () => (
      <CommentThread
        comments={[none, { id: "2", author: "Rudo", content: "Well said", timestamp: "9:12" }]}
      />
    ),
    breaks: "This comment",
    keeps: "Well said",
  },
  "media-player-page": {
    name: "The video",
    failed: (p) => <MediaPlayerPage title="Bees" {...p} />,
    broken: () => <MediaPlayerPage title="Bees" player={<Broken />} />,
    keeps: "Bees",
  },
  "mzizi-article-card": {
    name: "Bees are back",
    failed: (p) => <MziziArticleCard title="Bees are back" {...p} />,
    broken: () => <MziziArticleCard title="Bees are back" category={{} as never} />,
  },
  "mzizi-media (gallery)": {
    name: "Photos",
    failed: (p) => <MziziImageGallery images={[]} {...p} />,
    empty: {
      title: "No photos yet",
      draw: () => <MziziImageGallery images={[]} />,
    },
    broken: () => <MziziImageGallery images={[none]} />,
  },
  "mzizi-media (reader)": {
    name: "The text",
    failed: (p) => <MziziReaderMode title="Chapter one" content="" {...p} />,
  },
  "mzizi-media (message)": {
    name: "This attachment",
    broken: () => <MziziMediaMessage type={"hologram" as never} />,
  },
  "mzizi-review-card": {
    name: "This review",
    failed: (p) => <MziziReviewCard reviewer="Rudo" rating={4} text="" {...p} />,
    broken: () => <MziziReviewCard reviewer={none} rating={4} text="Good" />,
  },
  "mzizi-source-badge": {
    name: "The check on The Herald",
    inline: true,
    failed: (p) => <MziziSourceBadge sourceName="The Herald" {...p} />,
  },
  "preset-picker": {
    name: "Sizes",
    empty: {
      title: "No sizes yet",
      draw: () => (
        <PresetPicker
          groups={[]}
          active=""
          onActiveChange={noop}
          included={[]}
          onIncludedChange={noop}
        />
      ),
    },
  },
  "review-card": {
    name: "This review",
    failed: (p) => <ReviewCard author="Rudo" rating={4} content="" {...p} />,
    broken: () => <ReviewCard author={none} rating={4} content="Good" />,
  },
  "social-feed-page": {
    name: "The feed",
    failed: (p) => <SocialFeedPage {...p} />,
    broken: () => (
      <SocialFeedPage stories={<Broken />}>
        <p>A post</p>
      </SocialFeedPage>
    ),
    breaks: "Stories",
    keeps: "A post",
  },

  // Work
  "job-board-page": {
    name: "The jobs",
    failed: (p) => <JobBoardPage {...p} />,
    broken: () => (
      <JobBoardPage filters={<Broken />}>
        <p>A job</p>
      </JobBoardPage>
    ),
    breaks: "Filters",
    keeps: "A job",
  },
  "learning-page": {
    name: "This lesson",
    failed: (p) => <LearningPage {...p} />,
    broken: () => (
      <LearningPage sidebar={<Broken />}>
        <p>The words</p>
      </LearningPage>
    ),
    breaks: "The list of lessons",
    keeps: "The words",
  },
  "mzizi-application-tracker": {
    name: "The steps",
    failed: (p) => (
      <MziziApplicationTracker jobTitle="Nurse" company="Parirenyatwa" stages={[]} {...p} />
    ),
    empty: {
      title: "No news yet",
      draw: () => <MziziApplicationTracker jobTitle="Nurse" company="Parirenyatwa" stages={[]} />,
    },
    broken: () => (
      <MziziApplicationTracker
        jobTitle="Nurse"
        company="Parirenyatwa"
        stages={[{ stage: "called" as never }]}
      />
    ),
    keeps: "Nurse",
  },
  "mzizi-job-card": {
    name: "Nurse",
    failed: (p) => <MziziJobCard title="Nurse" company="" {...p} />,
    broken: () => <MziziJobCard title="Nurse" company={none} />,
  },
  "mzizi-lesson-card": {
    name: "Greetings",
    failed: (p) => <MziziLessonCard title="Greetings" language="" {...p} />,
    broken: () => <MziziLessonCard title="Greetings" language={{} as never} />,
  },
  "mzizi-phrase-card": {
    name: "Makadii",
    failed: (p) => <MziziPhraseCard phrase="Makadii" translation="" language="" {...p} />,
    broken: () => <MziziPhraseCard phrase="Makadii" translation={{} as never} language="Shona" />,
  },
  "note-card": {
    name: "This note",
    failed: (p) => <NoteCard title="Seeds" content="" timestamp="" {...p} />,
    broken: () => <NoteCard title="Seeds" content={{} as never} timestamp="" />,
  },
  "todo-item": {
    name: "This task",
    inline: true,
    failed: (p) => <TodoItem title="Water the beans" {...p} />,
  },

  // Health
  "health-dashboard-page": {
    name: "Your health record",
    failed: (p) => <HealthDashboardPage {...p} />,
    broken: () => <HealthDashboardPage vitals={<Broken />} medications={<p>Two a day</p>} />,
    breaks: "Vitals",
    keeps: "Two a day",
  },
  "mzizi-health-dashboard": {
    name: "Your health record",
    failed: (p) => <MziziHealthDashboard {...p} />,
    broken: () => (
      <MziziHealthDashboard
        vitals={[none]}
        medications={[{ name: "Amodiaquine", dosage: "10 ml" }]}
      />
    ),
    breaks: "Vitals",
    keeps: "Amodiaquine",
  },
  "vitals-display": {
    name: "Vitals",
    empty: {
      title: "No readings yet",
      draw: () => <VitalsDisplay vitals={[]} />,
    },
  },

  // Developer
  "api-explorer-page": {
    name: "This API",
    failed: (p) => <APIExplorerPage {...p} />,
    broken: () => <APIExplorerPage endpoints={[none]} responseViewer={<p>200</p>} />,
    breaks: "The list of endpoints",
    keeps: "200",
  },
  "code-tabs": {
    name: "Code",
    empty: { title: "No code yet", draw: () => <CodeTabs tabs={[]} /> },
  },
  "console-dashboard-page": {
    name: "The dashboard",
    failed: (p) => <ConsoleDashboardPage {...p} />,
    broken: () => <ConsoleDashboardPage projects={[none]} usage={<p>12 GB</p>} />,
    breaks: "Projects",
    keeps: "12 GB",
  },
  "endpoint-card": {
    name: "/v1/towns",
    inline: true,
    failed: (p) => <EndpointCard method="GET" path="/v1/towns" {...p} />,
  },
  "env-editor": {
    name: "Variables",
    empty: {
      title: "No variables yet",
      draw: () => <EnvEditor variables={[]} onChange={noop} />,
    },
  },
  "infrastructure-page": {
    name: "The state of the services",
    failed: (p) => <InfrastructurePage {...p} />,
    broken: () => <InfrastructurePage services={[none]} incidents={<p>None today</p>} />,
    breaks: "Service health",
    keeps: "None today",
  },
  "logs-page": {
    name: "Logs",
    failed: (p) => <LogsPage {...p} />,
    broken: () => (
      <LogsPage search={<Broken />}>
        <p>GET / 200</p>
      </LogsPage>
    ),
    breaks: "Search",
    keeps: "GET / 200",
  },
  "webhook-card": {
    name: "This webhook",
    inline: true,
    failed: (p) => (
      <WebhookCard url="https://example.com/hook" events={[]} status="inactive" {...p} />
    ),
    broken: () => <WebhookCard url="https://example.com/hook" events={none} status="active" />,
    keeps: "https://example.com/hook",
  },

  // Resilience
  "mzizi-section": {
    name: "Near you",
    failed: (p) => (
      <MziziSection name="Near you" {...p}>
        <p />
      </MziziSection>
    ),
    broken: () => (
      <MziziSection name="Near you">
        <Broken />
      </MziziSection>
    ),
  },

  // Assurance and Foundations. The gates have a test of their own: what they guard stays shut.
  "mzizi-platform-health": {
    name: "The state of the services",
    failed: (p) => <MziziPlatformHealth services={[]} {...p} />,
    empty: {
      title: "No services yet",
      draw: () => <MziziPlatformHealth services={[]} />,
    },
    broken: () => (
      <MziziPlatformHealth
        services={[{ name: "API", status: "on fire" as never }]}
        title="Mukoko"
      />
    ),
    keeps: "Mukoko",
  },
  "mzizi-data": {
    name: "This list",
    failed: ({ state, onRetry }) =>
      // It knows one way to fail, by the error that its own hook gives back.
      state === "failed" ? (
        <MziziListView
          items={[]}
          renderItem={() => null}
          error={new Error("postgres://admin@10.0.0.4")}
          onRetry={onRetry}
        />
      ) : (
        <p>This list can't be found</p>
      ),
    broken: () => (
      <MziziListView
        items={["a", "b"]}
        renderItem={(item) => (item === "a" ? <Broken /> : <p>The second</p>)}
      />
    ),
    breaks: "This item",
    keeps: "The second",
  },
}
