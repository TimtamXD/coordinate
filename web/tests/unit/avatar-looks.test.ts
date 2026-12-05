import { actorLooks, agentLookNamed, personLookWithId } from "../../src/avatars/avatarLooks";
import { drawingFor } from "../../src/avatars/avatarChoices";
import { member } from "./builders";

const alex = member("Alex", { id: "alex", colour: "sky", avatar: "cloudy" });
const grok = { name: "Grok", avatar: "bolt" };

describe("which avatar shows for someone", () => {
  it("shows a person's chosen avatar in their own colour", () => {
    expect(personLookWithId([alex], "alex")).toEqual({ kind: "person", avatar: "cloudy", tone: "sky" });
  });

  it("shows a plain sunny face for someone who has left the home", () => {
    expect(personLookWithId([alex], "someone-gone")).toEqual({ kind: "person", avatar: "sunny", tone: "stone" });
  });

  it("shows an agent's chosen robot", () => {
    expect(agentLookNamed([grok], "Grok")).toEqual({ kind: "agent", avatar: "bolt" });
  });

  it("finds an agent however its name is written", () => {
    expect(agentLookNamed([grok], "grok")).toEqual({ kind: "agent", avatar: "bolt" });
  });

  it.each([["Gemini", "beep"], ["Grok", "beep"], ["Claude", "orbit"]])("starts %s with the same robot the server picks, before it is listed", (agentName, robot) => {
    expect(agentLookNamed([], agentName)).toEqual({ kind: "agent", avatar: robot });
  });

  it("pairs the agent with the person it acted for", () => {
    expect(actorLooks({ people: [alex], agents: [grok] }, { member_id: "alex", agent: "Grok" })).toEqual({
      main: { kind: "agent", avatar: "bolt" },
      badge: { kind: "person", avatar: "cloudy", tone: "sky" },
    });
  });

  it("shows just the person when they made the change themselves", () => {
    expect(actorLooks({ people: [alex], agents: [grok] }, { member_id: "alex", agent: null })).toEqual({
      main: { kind: "person", avatar: "cloudy", tone: "sky" },
    });
  });
});

describe("drawing an avatar", () => {
  it("draws an agent in its own robot colour", () => {
    expect(drawingFor({ kind: "agent", avatar: "sprout" }).tone).toBe("mint");
  });

  it("falls back to the first face for an avatar this version doesn't know", () => {
    expect(drawingFor({ kind: "person", avatar: "dragon", tone: "pink" })).toEqual(drawingFor({ kind: "person", avatar: "sunny", tone: "pink" }));
  });
});
