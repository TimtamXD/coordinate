import { inviteMessage, linkInviteMessage } from "../../src/households/invite/inviteMessage";
import { forgetInvite, isInviteLink, pendingInvite, rememberInviteFromAddress } from "../../src/households/invite/pendingInvite";

const TOKEN = "3f9c2a7be1d04c6a8b5e9f0d1c2b3a4e";

const HOSTED = "https://coordinate-home.vercel.app";

function inviteFor(origin: string): string {
  return inviteMessage({ householdName: "Home", joinCode: "48213907", origin });
}

describe("the ready-to-send invite message", () => {
  it("names the household the person is invited to", () => {
    expect(inviteFor(HOSTED)).toContain("Join “Home” on Coordinate");
  });

  it("gives a link that fills in the code, with the code after # so it never reaches the server", () => {
    expect(inviteFor(HOSTED)).toContain("https://coordinate-home.vercel.app/join#48213907");
  });

  it("also gives the code spaced out for reading, and how long it works", () => {
    expect(inviteFor(HOSTED)).toContain("Code, if you need it: 4821 3907 (works for 7 days)");
  });

  it("tells their AI agent what to do once it uses Coordinate", () => {
    expect(inviteFor(HOSTED)).toContain("tell it: “Join the household with code 4821 3907”");
  });

  it("tells them the one address to paste into their AI app", () => {
    expect(inviteFor(HOSTED)).toContain("paste https://coordinate-home.vercel.app/mcp into it and sign in");
  });

  it("leaves the link out when Coordinate only runs on this computer, since nobody else could open it", () => {
    const message = inviteFor("http://localhost:4321");

    expect(message).not.toContain("localhost");
    expect(message).toContain("choose Join and type the code");
  });
});

describe("the one-link invite message", () => {
  const message = () => linkInviteMessage({ householdName: "Home", token: TOKEN, origin: HOSTED });

  it("asks them to join the household with a link they tap", () => {
    expect(message()).toContain(`Join Home on Coordinate, where we share chores, the fridge and the shopping list. Tap to join: ${HOSTED}/i/${TOKEN}`);
  });

  it("tells them the same link works in their AI app", () => {
    expect(message()).toContain("Use Claude, Grok or ChatGPT? Add the same link to it.");
  });
});

describe("remembering an invite from the link someone opened", () => {
  beforeEach(() => {
    forgetInvite();
    window.history.replaceState(null, "", "/");
  });

  it("keeps the code from an invite link and tidies the address bar", () => {
    window.history.replaceState(null, "", "/join#48213907");

    rememberInviteFromAddress();

    expect(pendingInvite()).toBe("48213907");
    expect(window.location.pathname + window.location.hash).toBe("/");
  });

  it("keeps the invite from a one-tap link and tidies the address bar", () => {
    window.history.replaceState(null, "", `/i/${TOKEN}`);

    rememberInviteFromAddress();

    expect([pendingInvite(), isInviteLink(pendingInvite()), window.location.pathname]).toEqual([TOKEN, true, "/"]);
  });

  it("keeps the invite when an AI app was added with the invite link, and leaves its sign-in page in place", () => {
    const signIn = `/oauth/authorize?client_id=grok&resource=${encodeURIComponent(`${HOSTED}/i/${TOKEN}`)}`;
    window.history.replaceState(null, "", signIn);

    rememberInviteFromAddress();

    expect([pendingInvite(), window.location.pathname + window.location.search]).toEqual([TOKEN, signIn]);
  });

  it("treats an 8-digit code as a code, not a link", () => {
    expect(isInviteLink("48213907")).toBe(false);
  });

  it("ignores a link whose code isn't 8 digits", () => {
    window.history.replaceState(null, "", "/join#hello");

    rememberInviteFromAddress();

    expect(pendingInvite()).toBeNull();
  });

  it("keeps nothing when the page wasn't opened from an invite", () => {
    rememberInviteFromAddress();

    expect(pendingInvite()).toBeNull();
  });

  it("forgets the invite once it's been used", () => {
    window.history.replaceState(null, "", "/join#48213907");
    rememberInviteFromAddress();

    forgetInvite();

    expect(pendingInvite()).toBeNull();
  });
});
