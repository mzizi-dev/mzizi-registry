/**
 * The parts of Forms, Layout, Overlays, Navigation, Feedback, Site, Account, Commerce, Events
 * and Places, with what each shows when things go wrong. The checks are the ones that
 * `family-versions.tsx` has.
 */
import * as React from "react"

import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from "@/components/registry/n2-primitives/accordion"
import { Card } from "@/components/registry/n2-primitives/app-card"
import { Autocomplete } from "@/components/registry/n2-primitives/autocomplete"
import { BentoGrid, BentoTile } from "@/components/registry/n2-primitives/bento-grid"
import { BottomSheet } from "@/components/registry/n2-primitives/bottom-sheet"
import { Collapsible, CollapsibleContent } from "@/components/registry/n2-primitives/collapsible"
import { HorizontalScroll } from "@/components/registry/n2-primitives/horizontal-scroll"
import { InfiniteScroll } from "@/components/registry/n2-primitives/infinite-scroll"
import { MasonryGrid } from "@/components/registry/n2-primitives/masonry-grid"
import { SidePanel } from "@/components/registry/n2-primitives/mzizi-side-panel"
import { NotificationList } from "@/components/registry/n2-primitives/notification-list"
import { PullToRefresh } from "@/components/registry/n2-primitives/pull-to-refresh"
import * as ReactTabs from "@/components/registry/n2-primitives/react-tabs"
import { RoleSelector } from "@/components/registry/n2-primitives/role-selector"
import { SeverityBadge } from "@/components/registry/n2-primitives/severity-badge"
import { SplitView } from "@/components/registry/n2-primitives/split-view"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/registry/n2-primitives/tabs"
import { TreeView } from "@/components/registry/n2-primitives/tree-view"
import { VirtualList } from "@/components/registry/n2-primitives/virtual-list"
import { BookingCalendar } from "@/components/registry/n3-brand/booking-calendar"
import { CartItem } from "@/components/registry/n3-brand/cart-item"
import { CategoryBrowser } from "@/components/registry/n3-brand/category-browser"
import { ContactCard } from "@/components/registry/n3-brand/contact-card"
import { FareCalculator } from "@/components/registry/n3-brand/fare-calculator"
import { InvoiceRow } from "@/components/registry/n3-brand/invoice-row"
import { ItineraryTimeline } from "@/components/registry/n3-brand/itinerary-timeline"
import { MziziBadgeDisplay } from "@/components/registry/n3-brand/mzizi-badge-display"
import { MziziBalanceDisplay } from "@/components/registry/n3-brand/mzizi-balance-display"
import { MziziCalendar } from "@/components/registry/n3-brand/mzizi-calendar"
import { ChangelogRenderer } from "@/components/registry/n3-brand/mzizi-changelog-renderer"
import { MziziCommuteCard } from "@/components/registry/n3-brand/mzizi-commute-card"
import { FormSection } from "@/components/registry/n3-brand/mzizi-create-listing"
import { MziziCredentialCard } from "@/components/registry/n3-brand/mzizi-credential-card"
import { DocsEngine } from "@/components/registry/n3-brand/mzizi-docs-engine"
import { MziziEscalationCard } from "@/components/registry/n3-brand/mzizi-escalation-card"
import { MziziForecastCard } from "@/components/registry/n3-brand/mzizi-forecast-card"
import { MziziLeaderboardRow } from "@/components/registry/n3-brand/mzizi-leaderboard-row"
import { MziziListingCard } from "@/components/registry/n3-brand/mzizi-listing-card"
import { MziziMissionCard } from "@/components/registry/n3-brand/mzizi-mission-card"
import { MziziNotificationItem } from "@/components/registry/n3-brand/mzizi-notification-item"
import { MziziOfferCard } from "@/components/registry/n3-brand/mzizi-offer-card"
import { MziziPaymentMandateCard } from "@/components/registry/n3-brand/mzizi-payment-mandate-card"
import { MziziPaymentSummary } from "@/components/registry/n3-brand/mzizi-payment-summary"
import { MziziPlaceCard } from "@/components/registry/n3-brand/mzizi-place-card"
import { MziziProfileBlock } from "@/components/registry/n3-brand/mzizi-profile-block"
import { ProfileHeader } from "@/components/registry/n3-brand/mzizi-profile-header"
import { ProfileSettings } from "@/components/registry/n3-brand/mzizi-profile-settings"
import { MziziProgrammeItem } from "@/components/registry/n3-brand/mzizi-programme-item"
import { MziziProviderCard } from "@/components/registry/n3-brand/mzizi-provider-card"
import { MziziRegistrationCard } from "@/components/registry/n3-brand/mzizi-registration-card"
import { MziziRoutePlanner } from "@/components/registry/n3-brand/mzizi-route-planner"
import { MziziRSVPButton } from "@/components/registry/n3-brand/mzizi-rsvp-button"
import { MziziSearchView } from "@/components/registry/n3-brand/mzizi-search-view"
import { MziziSuitabilityCard } from "@/components/registry/n3-brand/mzizi-suitability-card"
import { MziziTicketCard } from "@/components/registry/n3-brand/mzizi-ticket-card"
import { MziziTransactionRow } from "@/components/registry/n3-brand/mzizi-transaction-row"
import { MziziTrustMeter } from "@/components/registry/n3-brand/mzizi-trust-meter"
import { UserCard } from "@/components/registry/n3-brand/mzizi-user-card"
import { MziziVerifiedBadge } from "@/components/registry/n3-brand/mzizi-verified-badge"
import { PaymentMethodCard } from "@/components/registry/n3-brand/payment-method-card"
import { PricingCard } from "@/components/registry/n3-brand/pricing-card"
import { SessionList } from "@/components/registry/n3-brand/session-list"
import { SubscriptionCard } from "@/components/registry/n3-brand/subscription-card"
import { TimeSlotPicker } from "@/components/registry/n3-brand/time-slot-picker"
import { TokenBalanceCard } from "@/components/registry/n3-brand/token-balance-card"
import { AdminPage } from "@/components/registry/n6-pages/admin-page"
import { BillingPage } from "@/components/registry/n6-pages/billing-page"
import { BookingPage } from "@/components/registry/n6-pages/booking-page"
import { CheckoutPage } from "@/components/registry/n6-pages/checkout-page"
import { IndividualProfilePage } from "@/components/registry/n6-pages/individual-profile-page"
import { MapPage } from "@/components/registry/n6-pages/map-page"
import { MarketplacePage } from "@/components/registry/n6-pages/marketplace-page"
import { ProfilePage } from "@/components/registry/n6-pages/mzizi-profile-page"
import { OrgProfilePage } from "@/components/registry/n6-pages/org-profile-page"
import { PaymentPage } from "@/components/registry/n6-pages/payment-page"
import { TeamManagementPage } from "@/components/registry/n6-pages/team-management-page"
import { TransactionHistoryPage } from "@/components/registry/n6-pages/transaction-history-page"
import { VerificationPage } from "@/components/registry/n6-pages/verification-page"
import { WalletPage } from "@/components/registry/n6-pages/wallet-page"
import { MziziCommandPalette } from "@/components/registry/n7-shell/mzizi-command-palette"

import { Broken, type Versions } from "./family-versions"

const none = null as never
const odd = "on fire" as never
const noop = () => {}
const later = async () => {}

/** A page that holds what the app puts in it, one part at a time. */
const page = (
  Page: React.ComponentType<{
    state?: "failed" | "missing"
    onRetry?: () => void
    children?: React.ReactNode
  }>,
  name: string
): Versions => ({
  name,
  failed: (p) => <Page {...p} />,
  broken: () => (
    <Page>
      <Broken />
      <p>The second part</p>
    </Page>
  ),
  breaks: "This part",
  keeps: "The second part",
})

export const MORE_FAMILY_PARTS: Record<string, Versions> = {
  // Forms
  autocomplete: {
    name: "Suggestions",
    failed: (p) => <Autocomplete value="Har" onChange={noop} {...p} />,
  },
  "mzizi-calendar": {
    name: "Events",
    failed: (p) => <MziziCalendar {...p} />,
    broken: () => (
      <MziziCalendar
        selectedDate={new Date(2027, 0, 2)}
        events={[none, { date: undefined } as never]}
        renderAgenda={() => {
          throw new Error("connect postgres://admin@10.0.0.4")
        }}
      />
    ),
    breaks: "This day",
  },
  "role-selector": {
    name: "The roles",
    failed: (p) => <RoleSelector roles={[]} onChange={noop} {...p} />,
    empty: {
      title: "No roles yet",
      draw: () => <RoleSelector roles={[]} onChange={noop} />,
    },
  },

  // Layout
  accordion: {
    name: "Opening hours",
    broken: () => (
      <Accordion type="single" defaultValue="a">
        <AccordionItem value="a">
          <AccordionTrigger>When are you open?</AccordionTrigger>
          <AccordionContent label="Opening hours">
            <Broken />
          </AccordionContent>
        </AccordionItem>
      </Accordion>
    ),
    keeps: "When are you open?",
  },
  "app-card": {
    name: "Rainfall",
    broken: () => (
      <Card label="Rainfall">
        <Broken />
      </Card>
    ),
  },
  "bento-grid": {
    name: "This part",
    broken: () => (
      <BentoGrid>
        <BentoTile>
          <Broken />
        </BentoTile>
        <BentoTile>The second tile</BentoTile>
      </BentoGrid>
    ),
    keeps: "The second tile",
  },
  collapsible: {
    name: "This part",
    broken: () => (
      <Collapsible open>
        <CollapsibleContent>
          <Broken />
        </CollapsibleContent>
      </Collapsible>
    ),
  },
  "horizontal-scroll": {
    name: "Near you",
    failed: (p) => (
      <HorizontalScroll ariaLabel="Near you" {...p}>
        <p />
      </HorizontalScroll>
    ),
    broken: () => (
      <HorizontalScroll>
        <Broken />
        <p>The second one</p>
      </HorizontalScroll>
    ),
    breaks: "This one",
    keeps: "The second one",
  },
  "infinite-scroll": {
    name: "The next items",
    failed: ({ onRetry = noop, ...p }) => (
      <InfiniteScroll hasMore onLoadMore={onRetry} {...p}>
        <p>The first</p>
      </InfiniteScroll>
    ),
    broken: () => (
      <InfiniteScroll hasMore={false} onLoadMore={noop}>
        <Broken />
        <p>The first</p>
      </InfiniteScroll>
    ),
    breaks: "This part",
    keeps: "The first",
  },
  "masonry-grid": {
    name: "This one",
    broken: () => (
      <MasonryGrid>
        <Broken />
        <p>The second one</p>
      </MasonryGrid>
    ),
    keeps: "The second one",
  },
  "mzizi-side-panel": {
    name: "Beehives",
    broken: () => (
      <SidePanel id="bees" title="Beehives" foot={<button type="button">Save</button>}>
        <Broken />
      </SidePanel>
    ),
    keeps: "Save",
  },
  "pull-to-refresh": {
    name: "The latest",
    failed: ({ onRetry = noop, ...p }) => (
      <PullToRefresh onRefresh={async () => onRetry()} {...p}>
        <p>What was here</p>
      </PullToRefresh>
    ),
    broken: () => (
      <PullToRefresh onRefresh={later}>
        {[<Broken key="a" />, <p key="b">What was here</p>]}
      </PullToRefresh>
    ),
    breaks: "This part",
    keeps: "What was here",
  },
  "split-view": {
    name: "The side list",
    broken: () => <SplitView sidebar={<Broken />} content={<p>The letter</p>} />,
    keeps: "The letter",
  },
  "virtual-list": {
    name: "Messages",
    failed: (p) => (
      <VirtualList label="Messages" items={[]} itemHeight={40} renderItem={() => null} {...p} />
    ),
    empty: {
      title: "Nothing here yet",
      draw: () => <VirtualList items={[]} itemHeight={40} renderItem={() => null} />,
    },
    broken: () => (
      <VirtualList
        items={["a", "b"]}
        itemHeight={40}
        renderItem={(item) => {
          if (item === "a") throw new Error("connect postgres://admin@10.0.0.4")
          return <p>The second one</p>
        }}
      />
    ),
    breaks: "This one",
    keeps: "The second one",
  },

  // Overlays
  "bottom-sheet": {
    name: "Ways to pay",
    broken: () => (
      <BottomSheet open onClose={noop} title="Ways to pay">
        <Broken />
      </BottomSheet>
    ),
  },
  "mzizi-command-palette": {
    name: "Search",
    failed: (p) => <MziziCommandPalette open onOpenChange={noop} items={[]} {...p} />,
  },

  // Navigation
  "mzizi-search-view": {
    name: "Results",
    failed: (p) => <MziziSearchView query="bees" {...p} />,
  },
  "react-tabs": {
    name: "Members",
    broken: () => (
      <ReactTabs.Tabs defaultValue="a">
        <ReactTabs.TabsList>
          <ReactTabs.TabsTrigger value="a">People</ReactTabs.TabsTrigger>
        </ReactTabs.TabsList>
        <ReactTabs.TabsContent value="a" label="Members">
          <Broken />
        </ReactTabs.TabsContent>
      </ReactTabs.Tabs>
    ),
    keeps: "People",
  },
  tabs: {
    name: "Members",
    broken: () => (
      <Tabs defaultValue="a">
        <TabsList>
          <TabsTrigger value="a">People</TabsTrigger>
        </TabsList>
        <TabsContent value="a" label="Members">
          <Broken />
        </TabsContent>
      </Tabs>
    ),
    keeps: "People",
  },
  "tree-view": {
    name: "This list",
    failed: (p) => <TreeView data={[]} {...p} />,
    empty: { title: "Nothing here yet", draw: () => <TreeView data={[]} /> },
  },

  // Feedback
  "mzizi-notification-item": {
    name: "Rudo wrote to you",
    inline: true,
    failed: (p) => (
      <MziziNotificationItem title="Rudo wrote to you" type={odd} timestamp="" {...p} />
    ),
    broken: () => (
      <MziziNotificationItem
        title="Rudo wrote to you"
        message={{} as never}
        type={odd}
        timestamp=""
      />
    ),
  },
  "notification-list": {
    name: "Notifications",
    failed: (p) => <NotificationList notifications={[]} {...p} />,
    empty: {
      title: "No notifications",
      draw: () => <NotificationList notifications={[]} />,
    },
    broken: () => (
      <NotificationList
        notifications={[
          none,
          {
            id: "2",
            title: "Rudo wrote",
            timestamp: "2027-01-02T09:00",
            read: false,
          } as never,
        ]}
      />
    ),
    breaks: "This notification",
    keeps: "Rudo wrote",
  },
  "severity-badge": {
    name: "The severity",
    inline: true,
    failed: (p) => <SeverityBadge severity="low" {...p} />,
    broken: () => <SeverityBadge severity={none} />,
  },

  // Site
  "mzizi-changelog-renderer": {
    name: "The releases",
    failed: (p) => <ChangelogRenderer entries={[]} {...p} />,
    empty: {
      title: "No releases yet",
      draw: () => <ChangelogRenderer entries={[]} />,
    },
  },
  "mzizi-docs-engine": {
    name: "Start here",
    broken: () => (
      <DocsEngine
        pages={[
          {
            slug: "start",
            title: "Start here",
            content: "x",
            category: "guide",
          },
        ]}
        currentSlug="start"
        renderContent={() => {
          throw new Error("connect postgres://admin@10.0.0.4")
        }}
      />
    ),
    keeps: "Start here",
  },

  // Account
  "admin-page": page(AdminPage, "This part"),
  "contact-card": {
    name: "Rudo",
    inline: true,
    failed: (p) => <ContactCard name="Rudo" {...p} />,
    broken: () => <ContactCard name={none} />,
    breaks: "This contact",
  },
  "individual-profile-page": {
    name: "This profile",
    failed: (p) => <IndividualProfilePage {...p} />,
    broken: () => (
      <IndividualProfilePage user={{ name: "Rudo" }}>
        <Broken />
      </IndividualProfilePage>
    ),
    breaks: "This part",
    keeps: "Rudo",
  },
  "mzizi-badge-display": {
    name: "Badges",
    failed: (p) => <MziziBadgeDisplay badges={[]} {...p} />,
    empty: {
      title: "No badges yet",
      draw: () => <MziziBadgeDisplay badges={[]} />,
    },
    broken: () => <MziziBadgeDisplay badges={[none]} />,
  },
  "mzizi-credential-card": {
    name: "Nurse",
    failed: (p) => <MziziCredentialCard name="Nurse" issuingBody="" {...p} />,
    broken: () => <MziziCredentialCard name="Nurse" issuingBody="" status={odd} />,
  },
  "mzizi-leaderboard-row": {
    name: "Rudo",
    inline: true,
    failed: (p) => <MziziLeaderboardRow name="Rudo" position={1} score={0} {...p} />,
    broken: () => <MziziLeaderboardRow name={none} position={1} score={0} />,
    breaks: "This row",
  },
  "mzizi-mission-card": {
    name: "Plant a tree",
    failed: (p) => <MziziMissionCard title="Plant a tree" description="" pointsReward={0} {...p} />,
    broken: () => (
      <MziziMissionCard title="Plant a tree" description="" pointsReward={0} difficulty={odd} />
    ),
  },
  "mzizi-profile-block": {
    name: "Rudo",
    failed: (p) => <MziziProfileBlock name="Rudo" {...p} />,
    broken: () => <MziziProfileBlock name="Rudo" platformStatus={odd} trustScore={0.5} />,
  },
  "mzizi-profile-header": {
    name: "Rudo",
    failed: (p) => <ProfileHeader name="Rudo" {...p} />,
    broken: () => <ProfileHeader name={none} />,
    breaks: "This profile",
  },
  "mzizi-profile-page": {
    name: "This profile",
    failed: (p) => <ProfilePage {...p} />,
  },
  "mzizi-profile-settings": {
    name: "Your settings",
    failed: (p) => <ProfileSettings {...p} />,
  },
  "mzizi-trust-meter": {
    name: "Address trust",
    failed: (p) => <MziziTrustMeter title="Address trust" trustScore={0} {...p} />,
    broken: () => (
      <MziziTrustMeter
        title="Address trust"
        trustScore={0.5}
        signals={[{ label: "Visits" } as never]}
      />
    ),
  },
  "mzizi-user-card": {
    name: "Rudo",
    inline: true,
    failed: (p) => <UserCard name="Rudo" {...p} />,
    broken: () => <UserCard name={none} />,
    breaks: "This person",
  },
  "mzizi-verified-badge": {
    // It draws nothing: nobody is shown as checked by mistake.
    name: "The badge",
    broken: () => (
      <p>
        Rudo <MziziVerifiedBadge tier={odd} />
      </p>
    ),
    keeps: "Rudo",
  },
  "org-profile-page": {
    name: "This organization",
    failed: (p) => <OrgProfilePage {...p} />,
    broken: () => (
      <OrgProfilePage org={{ name: "Bees and Co" }}>
        <Broken />
      </OrgProfilePage>
    ),
    breaks: "This part",
    keeps: "Bees and Co",
  },
  "session-list": {
    name: "The devices",
    failed: (p) => <SessionList sessions={[]} onRevoke={noop} {...p} />,
    empty: {
      title: "No devices signed in",
      draw: () => <SessionList sessions={[]} onRevoke={noop} />,
    },
  },
  "team-management-page": {
    name: "The members",
    failed: (p) => <TeamManagementPage {...p} />,
    empty: {
      title: "No members yet",
      draw: () => <TeamManagementPage members={[]} />,
    },
    broken: () => (
      <TeamManagementPage teamName="Beekeepers" members={[none]}>
        <p>The roles</p>
      </TeamManagementPage>
    ),
    keeps: "The roles",
  },
  "verification-page": {
    name: "Your verification",
    failed: (p) => <VerificationPage {...p} />,
    broken: () => (
      <VerificationPage tiers={[none]}>
        <p>Your phone number</p>
      </VerificationPage>
    ),
    breaks: "The levels",
    keeps: "Your phone number",
  },

  // Commerce
  "billing-page": {
    ...page(BillingPage, "Your plan"),
    broken: () => <BillingPage usage={<Broken />} invoices={<p>The invoices</p>} />,
    breaks: "Usage",
    keeps: "The invoices",
  },
  "cart-item": {
    name: "Honey",
    inline: true,
    failed: (p) => (
      <CartItem
        title="Honey"
        image=""
        price={0}
        quantity={1}
        onQuantityChange={noop}
        onRemove={noop}
        {...p}
      />
    ),
    broken: () => (
      <CartItem
        title="Honey"
        image=""
        price={0}
        quantity={1}
        currency="not a currency"
        onQuantityChange={noop}
        onRemove={noop}
      />
    ),
  },
  "category-browser": {
    name: "The categories",
    failed: (p) => <CategoryBrowser categories={[]} {...p} />,
    empty: {
      title: "No categories yet",
      draw: () => <CategoryBrowser categories={[]} />,
    },
  },
  "checkout-page": {
    name: "Your order",
    failed: (p) => <CheckoutPage step="confirmed" {...p} />,
    broken: () => (
      <CheckoutPage orderSummary={<p>The order</p>}>
        <Broken />
      </CheckoutPage>
    ),
    breaks: "This step",
    keeps: "The order",
  },
  "invoice-row": {
    name: "Invoice 42",
    inline: true,
    failed: (p) => <InvoiceRow id="42" date="" amount={0} status="paid" {...p} />,
    broken: () => <InvoiceRow id="42" date="" amount={0} status="paid" currency="not a currency" />,
  },
  "marketplace-page": {
    name: "The products",
    failed: (p) => <MarketplacePage {...p} />,
    broken: () => (
      <MarketplacePage search={<p>The search box</p>}>
        <Broken />
      </MarketplacePage>
    ),
    keeps: "The search box",
  },
  "mzizi-balance-display": {
    name: "Your balance",
    failed: (p) => <MziziBalanceDisplay balance={0} {...p} />,
    broken: () => <MziziBalanceDisplay balance={none} />,
  },
  "mzizi-create-listing": {
    name: "Photos",
    broken: () => (
      <FormSection label="Photos">
        <Broken />
      </FormSection>
    ),
  },
  "mzizi-escalation-card": {
    name: "The choices",
    failed: (p) => <MziziEscalationCard title="Approve?" options={[]} onChoose={noop} {...p} />,
    empty: {
      title: "No choices right now",
      draw: () => <MziziEscalationCard title="Approve?" options={[]} onChoose={noop} />,
    },
  },
  "mzizi-listing-card": {
    name: "Honey",
    failed: (p) => <MziziListingCard title="Honey" {...p} />,
    broken: () => <MziziListingCard title="Honey" price={1} currency="not a currency" />,
  },
  "mzizi-offer-card": {
    name: "Honey",
    failed: (p) => <MziziOfferCard title="Honey" price={0} {...p} />,
    broken: () => <MziziOfferCard title="Honey" price={1} currency="not a currency" />,
  },
  "mzizi-payment-mandate-card": {
    name: "The ways to pay",
    failed: (p) => (
      <MziziPaymentMandateCard
        summary="Honey"
        amount={4}
        currency="USD"
        handlers={[]}
        onAuthorize={later}
        {...p}
      />
    ),
    empty: {
      title: "No way to pay yet",
      draw: () => (
        <MziziPaymentMandateCard
          summary="Honey"
          amount={4}
          currency="USD"
          handlers={[]}
          onAuthorize={later}
        />
      ),
    },
  },
  "mzizi-payment-summary": {
    name: "The total",
    failed: (p) => (
      <MziziPaymentSummary title="Honey" items={[]} total="4" onConfirm={noop} {...p} />
    ),
    broken: () => <MziziPaymentSummary title="Honey" items={[none]} total="4" onConfirm={noop} />,
  },
  "mzizi-provider-card": {
    name: "Dr Moyo",
    inline: true,
    failed: (p) => <MziziProviderCard name="Dr Moyo" specialty="" {...p} />,
    broken: () => <MziziProviderCard name="Dr Moyo" specialty={{} as never} />,
  },
  "mzizi-transaction-row": {
    name: "Honey",
    inline: true,
    failed: (p) => (
      <MziziTransactionRow type="purchase" description="Honey" amount={0} timestamp="" {...p} />
    ),
    broken: () => <MziziTransactionRow type={odd} description="Honey" amount={0} timestamp="" />,
  },
  "payment-method-card": {
    name: "This way to pay",
    inline: true,
    failed: (p) => <PaymentMethodCard brand="Visa" lastFour="" expiry="" {...p} />,
    broken: () => <PaymentMethodCard brand={{} as never} lastFour="" expiry="" />,
  },
  "payment-page": {
    name: "Your payment",
    failed: (p) => <PaymentPage step="complete" amount={4} {...p} />,
    broken: () => (
      <PaymentPage>
        <Broken />
      </PaymentPage>
    ),
    breaks: "This step",
  },
  "pricing-card": {
    name: "Pro",
    failed: (p) => <PricingCard name="Pro" price="" features={[]} {...p} />,
    broken: () => <PricingCard name="Pro" price="" features={none} />,
  },
  "subscription-card": {
    name: "Pro",
    failed: (p) => <SubscriptionCard name="Pro" price="" period="" features={[]} {...p} />,
    broken: () => <SubscriptionCard name="Pro" price="" period="" features={[{} as never]} />,
  },
  "token-balance-card": {
    name: "Your wallet",
    failed: (p) => <TokenBalanceCard tokens={[]} totalFiatValue={120} {...p} />,
    empty: {
      title: "Nothing in this wallet yet",
      draw: () => <TokenBalanceCard tokens={[]} />,
    },
  },
  "transaction-history-page": {
    name: "Your transactions",
    failed: (p) => <TransactionHistoryPage {...p} />,
    broken: () => (
      <TransactionHistoryPage filters={<p>This month</p>}>
        <Broken />
      </TransactionHistoryPage>
    ),
    keeps: "This month",
  },
  "wallet-page": page(WalletPage, "Your wallet"),

  // Events
  "booking-calendar": {
    name: "The days",
    failed: (p) => <BookingCalendar days={[]} {...p} />,
    empty: {
      title: "No days to book yet",
      draw: () => <BookingCalendar days={[]} />,
    },
  },
  "booking-page": {
    name: "Your booking",
    failed: (p) => <BookingPage step="booked" {...p} />,
    broken: () => (
      <BookingPage serviceName="A haircut">
        <Broken />
      </BookingPage>
    ),
    breaks: "This step",
    keeps: "A haircut",
  },
  "mzizi-programme-item": {
    name: "The opening",
    inline: true,
    failed: (p) => <MziziProgrammeItem title="The opening" time="" {...p} />,
    broken: () => <MziziProgrammeItem title="The opening" time={{} as never} />,
  },
  "mzizi-registration-card": {
    name: "Tickets",
    failed: (p) => <MziziRegistrationCard tiers={[]} {...p} />,
    empty: {
      title: "No tickets yet",
      draw: () => <MziziRegistrationCard tiers={[]} />,
    },
  },
  "mzizi-rsvp-button": {
    name: "Tickets",
    inline: true,
    failed: (p) => <MziziRSVPButton {...p} />,
    broken: () => <MziziRSVPButton status={odd} />,
  },
  "mzizi-ticket-card": {
    name: "Your ticket",
    failed: (p) => <MziziTicketCard eventTitle="The bee fair" eventDate="" {...p} />,
    broken: () => <MziziTicketCard eventTitle="The bee fair" eventDate="" status={odd} />,
  },
  "time-slot-picker": {
    name: "The times",
    failed: (p) => <TimeSlotPicker slots={[]} onSelect={noop} {...p} />,
    empty: {
      title: "No times left",
      draw: () => <TimeSlotPicker slots={[]} onSelect={noop} />,
    },
  },

  // Places
  "fare-calculator": {
    name: "The fare",
    failed: (p) => <FareCalculator segments={[]} {...p} />,
    empty: {
      title: "No fare yet",
      draw: () => <FareCalculator segments={[]} />,
    },
  },
  "itinerary-timeline": {
    name: "The journey",
    failed: (p) => <ItineraryTimeline legs={[]} {...p} />,
    empty: {
      title: "No journey yet",
      draw: () => <ItineraryTimeline legs={[]} />,
    },
  },
  "map-page": {
    name: "The map",
    failed: (p) => <MapPage {...p} />,
    broken: () => <MapPage mapContent={<Broken />} searchBar={<p>The search box</p>} />,
    keeps: "The search box",
  },
  "mzizi-commute-card": {
    name: "To work",
    inline: true,
    failed: (p) => <MziziCommuteCard label="To work" origin="" destination="" {...p} />,
    broken: () => <MziziCommuteCard label="To work" origin="" destination="" mode={odd} />,
  },
  "mzizi-forecast-card": {
    name: "The weather in Mutare",
    failed: (p) => <MziziForecastCard location="Mutare" temperature={0} condition="" {...p} />,
    broken: () => (
      <MziziForecastCard location="Mutare" temperature={0} condition="" forecast={[none]} />
    ),
  },
  "mzizi-place-card": {
    name: "Mbare Musika",
    inline: true,
    failed: (p) => <MziziPlaceCard name="Mbare Musika" {...p} />,
    broken: () => <MziziPlaceCard name="Mbare Musika" rating={"4.5" as never} />,
  },
  "mzizi-route-planner": {
    name: "This route",
    failed: (p) => <MziziRoutePlanner origin="" destination="" {...p} />,
    broken: () => <MziziRoutePlanner origin="" destination="" stops={[none]} />,
  },
  "mzizi-suitability-card": {
    name: "Braai",
    inline: true,
    failed: (p) => <MziziSuitabilityCard title="Braai" level="good" {...p} />,
    broken: () => <MziziSuitabilityCard title="Braai" level={odd} />,
  },
}
