import { bellBadge, bellLabel, inboxDays, inboxLine, inboxTitle } from "../../src/notifications/inboxWording";
import type { InboxItem } from "../../src/api/notifications.types";

const at = (day: number, hour: number, minute = 0) => new Date(2026, 11, day, hour, minute).toISOString();

function anItem(changes: Partial<InboxItem>): InboxItem {
  return { kind: "ping", id: "ping-1", title: "Take the bins out", from_member_id: "sam", from_name: "Sam", starts_at: null, at: at(5, 18, 12), is_new: false, ...changes };
}

describe("the bell", () => {
  it.each([
    [0, "Inbox", ""],
    [2, "Inbox, 2 new", "2"],
    [14, "Inbox, 14 new", "9+"],
  ])("with %i new says “%s” and shows “%s”", (count, label, badge) => {
    expect([bellLabel(count), bellBadge(count)]).toEqual([label, badge]);
  });
});

describe("each line in the inbox", () => {
  it("says who pinged you and when", () => {
    expect(inboxLine(anItem({}), "alex")).toBe("Sam · 6:12pm");
  });

  it("says who set a reminder", () => {
    expect(inboxLine(anItem({ kind: "reminder", from_member_id: "claude-agent", from_name: "Claude", at: at(5, 10) }), "alex")).toBe("Set by Claude · 10:00am");
  });

  it("says when you set a reminder yourself", () => {
    expect(inboxLine(anItem({ kind: "reminder", from_member_id: "alex", from_name: "Alex", at: at(5, 9) }), "alex")).toBe("Set by you · 9:00am");
  });

  it("calls a chore reminder your chore and gives the chore its start time", () => {
    const chore = anItem({ kind: "chore", title: "Dishes", from_member_id: null, from_name: null, starts_at: "2026-12-05T19:00:00", at: at(5, 18, 45) });
    expect([inboxTitle(chore), inboxLine(chore, "alex")]).toEqual(["Dishes at 7:00pm", "Your chore · 6:45pm"]);
  });
});

describe("days in the inbox", () => {
  it("groups newest first under Today, Yesterday, then the date", () => {
    const now = new Date(2026, 11, 5, 20, 0);
    const items = [anItem({ id: "today", at: at(5, 18) }), anItem({ id: "yesterday", at: at(4, 8) }), anItem({ id: "thursday", at: at(3, 18) })];

    const days = inboxDays(items, now).map((day) => [day.title, day.items.map((item) => item.id)]);

    expect(days).toEqual([["Today", ["today"]], ["Yesterday", ["yesterday"]], ["Thursday 3 December", ["thursday"]]]);
  });
});
