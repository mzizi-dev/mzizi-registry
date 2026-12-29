import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";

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
