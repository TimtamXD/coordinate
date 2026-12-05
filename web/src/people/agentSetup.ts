const SERVER_NAME = "coordinate";

export function mcpAddress(origin: string): string {
  return `${origin}/mcp`;
}

export function claudeCodeCommand(origin: string, key: string): string {
  return `claude mcp add --transport http ${SERVER_NAME} ${mcpAddress(origin)} --header "Authorization: Bearer ${key}"`;
}

export function desktopAppConfig(key: string): string {
  const config = { mcpServers: { [SERVER_NAME]: { command: SERVER_NAME, args: ["mcp", "--key", key] } } };
  return JSON.stringify(config, null, 2);
}

export function addressOnlyConnector(publicAddress: string, key: string): string {
  return `${mcpAddress(publicAddress)}/${key}`;
}

const HIDDEN = "••••";
const KEY_LETTERS_SHOWN = 4;

export function hiddenConnector(publicAddress: string, key: string): string {
  const address = new URL(publicAddress);
  const domainAfterTunnelName = address.host.split(".").slice(1).join(".");
  return `${address.protocol}//${HIDDEN}.${domainAfterTunnelName}/mcp/${HIDDEN}${key.slice(-KEY_LETTERS_SHOWN)}`;
}
