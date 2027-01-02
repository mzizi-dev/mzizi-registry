/**
 * Reads a blog from Sanity: posts, authors, categories and tags. The app gives
 * its own client, so no project, dataset or key is named here, and adds the
 * fields that only it has.
 *
 * ```ts
 * const blog = defineBlog<{ audience?: string }>({ client, postFields: "audience" });
 * const posts = await blog.posts();
 * ```
 *
 * The schema it reads: a `post` with `title`, `slug`, `description`, `author`,
 * `category`, `tags`, `heroImage`, `body`, `pubDate`, `draft` and `seo`, and an
 * `author` with `name`, `slug`, `role`, `bio`, `image` and `sameAs`. `author`
 * and `category` may be a reference or plain text.
 */

/** The one method this needs of a Sanity client. */
export interface BlogClient {
  fetch<R = unknown>(
    query: string,
    params?: Record<string, unknown>,
  ): Promise<R>;
}

export interface BlogAuthor {
  name: string;
  slug?: string | null;
  role?: string | null;
  bio?: string | null;
  image?: string | null;
  imageAlt?: string | null;
  /** The author's own pages elsewhere, for `Person.sameAs` in JSON-LD. */
  sameAs?: string[] | null;
}

export interface BlogCategory {
  title: string;
  slug: string;
  description?: string | null;
  /** A color name, where the app's categories have one. */
  color?: string | null;
}

export interface BlogSeo {
  metaTitle?: string | null;
  metaDescription?: string | null;
  ogImage?: string | null;
  ogImageAlt?: string | null;
  articleType?: "Article" | "NewsArticle" | "BlogPosting" | null;
  /** Keeps a post that has an address out of search engines. */
  noindex?: boolean | null;
}

/** A post in a list: everything but its text. */
export interface BlogCard {
  _id: string;
  title: string;
  slug: string;
  description?: string | null;
  /** None, where the author it names is gone. */
  author: BlogAuthor | null;
  /** When it was published, or made where nobody gave a date. */
  pubDate: string;
  updatedDate?: string | null;
  category?: BlogCategory | null;
  tags: string[];
  featured: boolean;
  heroImage?: string | null;
  heroImageAlt?: string | null;
}

/** A whole post. `body` is what the schema stores: Markdown or Portable Text. */
export interface BlogPost<Body = string> extends BlogCard {
  body: Body;
  seo?: BlogSeo | null;
}

export interface BlogSettings {
  client: BlogClient;
  /** The name of the document type (default "post"). */
  postType?: string;
  /** The name of the document type (default "author"). */
  authorType?: string;
  /** More fields of a post, in GROQ. Write it in the code: it is not checked. */
  postFields?: string;
  /** More fields of an author, in GROQ. Write it in the code: it is not checked. */
  authorFields?: string;
}

const TYPE = /^[A-Za-z_][\w.]*$/;

/** When a post was published, or made where nobody gave a date, so that it is never 1970. */
const DATE = "coalesce(pubDate, _createdAt)";

/**
 * A tag as part of an address: "Digital literacy" is `digital-literacy`, and
 * "Café" is `cafe`. Letters of every script stay.
 */
export function tagSlug(tag: string): string {
  return tag
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .normalize("NFC")
    .toLowerCase()
    .split(/[^\p{L}\p{M}\p{N}]+/u)
    .filter(Boolean)
    .join("-");
}

export interface Blog<Post extends object, Author extends object, Body> {
  /** Every post that can be listed, newest first, without its text. */
  posts(): Promise<(BlogCard & Post)[]>;
  /** The same posts with their text, for a feed. */
  feed(): Promise<(BlogPost<Body> & Post)[]>;
  /** One post, or null for a page that isn't there. */
  post(slug: string): Promise<(BlogPost<Body> & Post) | null>;
  slugs(): Promise<string[]>;
  tags(): Promise<string[]>;
  /** The posts with a tag, and the tag as an editor wrote it. */
  byTag(slug: string): Promise<{ tag: string; posts: (BlogCard & Post)[] }>;
  byCategory(slug: string): Promise<(BlogCard & Post)[]>;
  author(
    slug: string,
  ): Promise<{
    author: BlogAuthor & Author;
    posts: (BlogCard & Post)[];
  } | null>;
  authorSlugs(): Promise<string[]>;
}

/** Binds the queries to the app's client. An app with two datasets calls it twice. */
export function defineBlog<
  Post extends object = object,
  Author extends object = object,
  Body = string,
>(settings: BlogSettings): Blog<Post, Author, Body> {
  const { client, postType = "post", authorType = "author" } = settings;
  for (const type of [postType, authorType])
    if (!TYPE.test(type))
      throw new TypeError(`server-blog: ${JSON.stringify(type)} is no type`);

  const more = (fields?: string) => (fields?.trim() ? `,\n  ${fields}` : "");
  // A post needs a slug to have an address, and an editor can hide one with `draft`.
  const listed = `_type == "${postType}" && defined(slug.current) && draft != true`;
  const author = `
  name,
  "slug": slug.current,
  role,
  bio,
  "image": image.asset->url,
  "imageAlt": image.alt,
  sameAs${more(settings.authorFields)}`;
  const card = `
  _id,
  title,
  "slug": slug.current,
  description,
  "author": coalesce(
    author->{${author} },
    select(!defined(author._ref) && defined(author) => { "name": author })
  ),
  "pubDate": ${DATE},
  updatedDate,
  "category": coalesce(
    category->{ title, "slug": slug.current, description, color },
    select(!defined(category._ref) && defined(category) => { "title": category, "slug": category })
  ),
  "tags": coalesce(tags, []),
  "featured": coalesce(featured, false),
  "heroImage": heroImage.asset->url,
  "heroImageAlt": heroImage.alt${more(settings.postFields)}`;
  const whole = `${card},
  body,
  "seo": seo{
    metaTitle,
    metaDescription,
    "ogImage": ogImage.asset->url,
    "ogImageAlt": ogImage.alt,
    articleType,
    noindex
  }`;
  const newest = `order(${DATE} desc)`;

  const posts = () =>
    client.fetch<(BlogCard & Post)[]>(`*[${listed}] | ${newest} {${card} }`);

  return {
    posts,
    feed: () => client.fetch(`*[${listed}] | ${newest} {${whole} }`),
    post: (slug) =>
      client.fetch(`*[${listed} && slug.current == $slug][0] {${whole} }`, {
        slug,
      }),
    slugs: () => client.fetch(`*[${listed}].slug.current`),
    async tags() {
      const all = await client.fetch<unknown[] | null>(
        `array::unique(*[${listed}].tags[])`,
      );
      return (all ?? []).filter((t): t is string => typeof t === "string");
    },
    // GROQ has nothing that makes a slug, so the tags are compared here.
    async byTag(slug) {
      const same = (t: unknown) => typeof t === "string" && tagSlug(t) === slug;
      const matches = (await posts()).filter((p) => p.tags.some(same));
      const tag = matches.flatMap((p) => p.tags).find(same);
      return { tag: tag ?? slug, posts: matches };
    },
    byCategory: (slug) =>
      client.fetch(
        `*[${listed} && (category->slug.current == $slug || category == $slug)] | ${newest} {${card} }`,
        { slug },
      ),
    author: (slug) =>
      client.fetch(
        `*[_type == "${authorType}" && slug.current == $slug][0]{
  "author": {${author} },
  "posts": *[${listed} && author._ref == ^._id] | ${newest} {${card} }
}`,
        { slug },
      ),
    authorSlugs: () =>
      client.fetch(
        `*[_type == "${authorType}" && defined(slug.current)].slug.current`,
      ),
  };
}
