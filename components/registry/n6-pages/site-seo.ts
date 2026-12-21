/**
 * Schema.org JSON-LD builders for marketing pages: BreadcrumbList, FAQPage
 * and Article / NewsArticle / BlogPosting. Pure functions returning plain
 * objects, ready for `<script type="application/ld+json">`. The publisher
 * is an argument, so each site passes its own name and origin.
 */

export interface Publisher {
  /** Display name of the publishing organisation. */
  name: string;
  /** Fully-qualified origin, no trailing slash. */
  url: string;
}

export interface SeoBreadcrumbItem {
  name: string;
  url: string;
}

export function breadcrumb(items: SeoBreadcrumbItem[]) {
  return {
    "@context": "https://schema.org",
    "@type": "BreadcrumbList",
    itemListElement: items.map((item, index) => ({
      "@type": "ListItem",
      position: index + 1,
      name: item.name,
      item: item.url,
    })),
  };
}

export interface FaqItem {
  question: string;
  answer: string;
}

export function faqPage(items: FaqItem[]) {
  return {
    "@context": "https://schema.org",
    "@type": "FAQPage",
    mainEntity: items.map((item) => ({
      "@type": "Question",
      name: item.question,
      acceptedAnswer: { "@type": "Answer", text: item.answer },
    })),
  };
}

export type ArticleType = "Article" | "NewsArticle" | "BlogPosting";

export interface ArticleInput {
  headline: string;
  description: string;
  url: string;
  datePublished: string;
  dateModified?: string;
  authorName: string;
  authorUrl?: string;
  /** Author social profile URLs for entity disambiguation in Google's
   * knowledge graph. Typically Twitter, LinkedIn, GitHub. */
  authorSameAs?: string[];
  /** Author avatar / headshot URL. Emitted as `image` on the author
   * Person node, which helps Google associate the byline with an
   * author entity. */
  authorImage?: string;
  image?: string;
  section?: string;
  keywords?: string[];
  /** Word count from the article body, when available. Helps Google
   * News distinguish a short note from a long-read. */
  wordCount?: number;
  /** Article schema type. Default "Article". Editorial pieces that
   * cover news beats should be "NewsArticle" for Top Stories
   * eligibility; opinion / explainer / lifestyle reads as
   * "BlogPosting". */
  articleType?: ArticleType;
  /** BCP 47 language code. Default "en". */
  inLanguage?: string;
}

/**
 * Article / NewsArticle / BlogPosting JSON-LD.
 *
 * The publisher is supplied by the caller, so each site keeps its own
 * publisher constant and forwards it here.
 */
export function articleLd(input: ArticleInput, publisher: Publisher) {
  return {
    "@context": "https://schema.org",
    "@type": input.articleType ?? "Article",
    headline: input.headline,
    description: input.description,
    url: input.url,
    datePublished: input.datePublished,
    dateModified: input.dateModified ?? input.datePublished,
    inLanguage: input.inLanguage ?? "en",
    author: {
      "@type": "Person",
      name: input.authorName,
      ...(input.authorUrl && { url: input.authorUrl }),
      ...(input.authorImage && { image: input.authorImage }),
      ...(input.authorSameAs &&
        input.authorSameAs.length > 0 && { sameAs: input.authorSameAs }),
    },
    publisher: {
      "@type": "Organization",
      name: publisher.name,
      url: publisher.url,
      logo: { "@type": "ImageObject", url: `${publisher.url}/logo.png` },
    },
    ...(input.image && { image: input.image }),
    ...(input.section && { articleSection: input.section }),
    ...(input.keywords && { keywords: input.keywords.join(", ") }),
    ...(input.wordCount && { wordCount: input.wordCount }),
    mainEntityOfPage: { "@type": "WebPage", "@id": input.url },
  };
}
