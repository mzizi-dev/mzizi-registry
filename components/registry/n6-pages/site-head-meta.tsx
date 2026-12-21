/**
 * HeadMeta — the <head> tags every marketing page needs: the canonical
 * link, the title and description, robots, Open Graph, the Twitter card,
 * article metadata, feed links, and the site's Organization and WebSite
 * JSON-LD plus any per-page JSON-LD blocks.
 *
 * The React build of contract `site/head-meta`, beside
 * `site-head-meta.astro`: the same tags in the same order. JSON-LD is
 * serialised with `<` escaped, so no string in it can close the script.
 */

export interface BrandMeta {
  /** og:site_name. */
  siteName: string
  /** twitter:site, with the leading @. */
  twitterHandle: string
  /** og:locale; "en_US" when omitted. */
  ogLocale?: string
  /** Title of the RSS feed at /rss.xml; no link when omitted. */
  rssTitle?: string
  /** Title of the JSON Feed at /feed.json; no link when omitted. */
  jsonFeedTitle?: string
  /** Site-wide Organization JSON-LD, emitted on every page. */
  organizationLd: Record<string, unknown>
  /** Site-wide WebSite JSON-LD, emitted on every page. */
  webSiteLd: Record<string, unknown>
}

export interface HeadMetaProps {
  brand: BrandMeta
  canonicalURL: URL | string
  fullTitle: string
  description: string
  /** Absolute or root-relative OG image URL; the caller chooses it. */
  ogImage: URL | string
  ogImageAlt?: string
  ogType?: "website" | "article"
  noIndex?: boolean
  articlePublishedTime?: string
  articleModifiedTime?: string
  articleAuthor?: string
  articleSection?: string
  articleTags?: string[]
  /** Per-page schema.org blocks, after the site-wide two. */
  extraLdBlocks?: Record<string, unknown>[]
}

const ld = (value: unknown) => ({
  __html: JSON.stringify(value).replace(/</g, "\\u003c"),
})

export function HeadMeta({
  brand,
  canonicalURL,
  fullTitle,
  description,
  ogImage,
  ogImageAlt,
  ogType = "website",
  noIndex = false,
  articlePublishedTime,
  articleModifiedTime,
  articleAuthor,
  articleSection,
  articleTags = [],
  extraLdBlocks = [],
}: HeadMetaProps) {
  const canonical = canonicalURL.toString()
  const image = ogImage.toString()
  const isArticle = ogType === "article"
  return (
    <>
      <link rel="canonical" href={canonical} />
      {brand.rssTitle && <link rel="alternate" type="application/rss+xml" title={brand.rssTitle} href="/rss.xml" />}
      {brand.jsonFeedTitle && (
        <link rel="alternate" type="application/feed+json" title={brand.jsonFeedTitle} href="/feed.json" />
      )}
      <title data-slot="head-meta">{fullTitle}</title>
      <meta name="description" content={description} />
      <meta name="robots" content={noIndex ? "noindex, nofollow" : "index, follow, max-image-preview:large"} />
      <meta property="og:type" content={ogType} />
      <meta property="og:url" content={canonical} />
      <meta property="og:title" content={fullTitle} />
      <meta property="og:description" content={description} />
      <meta property="og:image" content={image} />
      {ogImageAlt && <meta property="og:image:alt" content={ogImageAlt} />}
      <meta property="og:site_name" content={brand.siteName} />
      <meta property="og:locale" content={brand.ogLocale ?? "en_US"} />
      {isArticle && articlePublishedTime && <meta property="article:published_time" content={articlePublishedTime} />}
      {isArticle && articleModifiedTime && <meta property="article:modified_time" content={articleModifiedTime} />}
      {isArticle && articleAuthor && <meta property="article:author" content={articleAuthor} />}
      {isArticle && articleSection && <meta property="article:section" content={articleSection} />}
      {isArticle && articleTags.map((tag) => <meta key={tag} property="article:tag" content={tag} />)}
      <meta name="twitter:card" content="summary_large_image" />
      <meta name="twitter:site" content={brand.twitterHandle} />
      <meta name="twitter:title" content={fullTitle} />
      <meta name="twitter:description" content={description} />
      <meta name="twitter:image" content={image} />
      {ogImageAlt && <meta name="twitter:image:alt" content={ogImageAlt} />}
      <script type="application/ld+json" dangerouslySetInnerHTML={ld(brand.organizationLd)} />
      <script type="application/ld+json" dangerouslySetInnerHTML={ld(brand.webSiteLd)} />
      {extraLdBlocks.map((block, i) => (
        <script key={i} type="application/ld+json" dangerouslySetInnerHTML={ld(block)} />
      ))}
    </>
  )
}
