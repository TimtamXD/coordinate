import { claudeCodeCommand, desktopAppConfig, mcpAddress } from "../../src/people/agentSetup";

describe("connecting an AI agent", () => {
  it("points agents at the mcp address on this computer", () => {
    expect(mcpAddress("http://localhost:7420")).toBe("http://localhost:7420/mcp");
  });

  it("gives a one-line Claude Code command that carries the person's key", () => {
    expect(claudeCodeCommand("http://localhost:7420", "secret-key")).toBe(
      'claude mcp add --transport http coordinate http://localhost:7420/mcp --header "Authorization: Bearer secret-key"',
    );
  });

  it("gives desktop apps a config that runs coordinate with the key", () => {
    const config = JSON.parse(desktopAppConfig("secret-key"));

    expect(config.mcpServers.coordinate).toEqual({ command: "coordinate", args: ["mcp", "--key", "secret-key"] });
  });
});
