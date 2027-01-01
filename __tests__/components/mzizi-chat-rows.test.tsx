import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";

import { ChatBubble } from "@/components/registry/n3-brand/chat-bubble";
import { MziziConversationRow } from "@/components/registry/n3-brand/mzizi-conversation-row";
import { MziziMessageBubble } from "@/components/registry/n3-brand/mzizi-message-bubble";

const draw = (ui: React.ReactElement) => {
  const box = document.createElement("div");
  box.innerHTML = renderToStaticMarkup(ui);
  return box;
};

describe("MziziMessageBubble", () => {
  it("shows how far a message got only when the app says so", () => {
    const marks = (status?: "sent" | "read") =>
      draw(
        <MziziMessageBubble
          content="Hi"
          variant="sent"
          deliveryStatus={status}
        />,
      ).querySelectorAll("svg");
    expect(marks()).toHaveLength(0);
    expect(marks("sent")).toHaveLength(1);
    expect(marks("read")).toHaveLength(1);
  });
});

// Bundu floor: what people read is body size, and a time under it is still readable.
describe("the words of a message", () => {
  it.each([
    ["MziziMessageBubble", <MziziMessageBubble key="a" content="Hi" timestamp="09:12" />],
    [
      "ChatBubble",
      <ChatBubble key="b" content="Hi" sender={{ name: "Ada" }} timestamp="09:12" />,
    ],
  ])("%s draws them at body size and the time in full strength", (_, ui) => {
    const box = draw(ui);
    const classOf = (text: string) => {
      const el = [...box.querySelectorAll("*")].find(
        (e) => e.textContent === text && !e.children.length,
      )!;
      return `${el.className} ${el.parentElement!.className}`;
    };
    expect(classOf("Hi")).toMatch(/\btext-body\b/);
    expect(classOf("09:12")).toMatch(/\btext-muted-foreground(?!\/)/);
  });
});

describe("MziziConversationRow", () => {
  it("shows the unread count with a preview or without one", () => {
    const text = (lastMessage?: string, unreadCount = 3) =>
      draw(
        <MziziConversationRow
          name="Ada"
          lastMessage={lastMessage}
          unreadCount={unreadCount}
        />,
      ).textContent;
    expect(text("Hello")).toBe("AAdaHello3");
    expect(text()).toBe("AAda3");
    expect(text(undefined, 0)).toBe("AAda");
  });
});
