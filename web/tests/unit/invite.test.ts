import { inviteMessage } from "../../src/households/invite/inviteMessage";
import { forgetInvite, pendingInvite, rememberInviteFromAddress } from "../../src/households/invite/pendingInvite";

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
