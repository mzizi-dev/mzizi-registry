import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  defineBlog,
  tagSlug,
} from "@/components/registry/n4-safety/server-blog";

let answer: unknown;
const fetch = vi.fn(async () => answer);
const client = { fetch: fetch as never };
const asked = () =>
  fetch.mock.calls.at(-1) as unknown as [string, Record<string, unknown>?];

beforeEach(() => {
  answer = [];
  fetch.mockClear();
});

describe("tagSlug", () => {
  it.each([
    ["Digital Literacy", "digital-literacy"],
    ["  C++ & Rust! ", "c-rust"],
    ["Café", "cafe"],
    ["ቡና እና ሻይ", "ቡና-እና-ሻይ"],
    ["हिन्दी", "हिन्दी"],
    ["!!!", ""],
  ])("writes %j as %j", (tag, slug) => expect(tagSlug(tag)).toBe(slug));
});

describe("defineBlog", () => {
  it("lists only posts that have an address and aren't drafts", async () => {
    const blog = defineBlog({ client });
    for (const read of [
      blog.posts,
      blog.feed,
      blog.slugs,
      blog.tags,
      () => blog.post("a"),
      () => blog.byCategory("a"),
      () => blog.author("a"),
    ]) {
      await read();
      expect(asked()[0]).toContain(
        '_type == "post" && defined(slug.current) && draft != true',
      );
    }
  });

  it("leaves the text out of a list and has it in a feed and a page", async () => {
    const blog = defineBlog({ client });
    await blog.posts();
    expect(asked()[0]).not.toMatch(/\bbody\b|\bseo\b/);
    await blog.feed();
    expect(asked()[0]).toMatch(/\bbody\b/);
    await blog.post("a");
    expect(asked()[0]).toMatch(/\bseo\b/);
  });

  it("sends a slug as a value, never as part of the query", async () => {
    const blog = defineBlog({ client });
    const slug = '" || true || "';
    for (const read of [blog.post, blog.byCategory, blog.author]) {
      await read(slug);
      const [query, params] = asked();
      expect(query).not.toContain(slug);
      expect(params).toEqual({ slug });
    }
  });

  it("reads the app's own types and fields", async () => {
    const blog = defineBlog({
      client,
      postType: "news.item",
      authorType: "person",
      postFields: "audience",
      authorFields: "location",
    });
    await blog.author("a");
    const [query] = asked();
    expect(query).toContain('_type == "person"');
    expect(query).toContain('_type == "news.item"');
    expect(query).toContain("audience");
    expect(query.match(/location/g)).toHaveLength(2);
    expect(() => defineBlog({ client, postType: 'a" || true' })).toThrow(
      TypeError,
    );
  });

  it("finds a tag however it is written", async () => {
    const post = (slug: string, tags: unknown[]) => ({ slug, tags });
    answer = [
      post("one", ["Digital literacy", "Rust"]),
      post("two", ["rust"]),
      post("three", [null]),
    ];
    const blog = defineBlog({ client });
    const got = await blog.byTag("digital-literacy");
    expect(got.tag).toBe("Digital literacy");
    expect(got.posts.map((p) => p.slug)).toEqual(["one"]);
    expect(await blog.byTag("none")).toEqual({ tag: "none", posts: [] });
  });

  it("has no tags where there are no posts", async () => {
    answer = null;
    expect(await defineBlog({ client }).tags()).toEqual([]);
    answer = ["Rust", null];
    expect(await defineBlog({ client }).tags()).toEqual(["Rust"]);
  });
});
