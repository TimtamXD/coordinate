import { useState } from "react";
import { household } from "../api/household";
import type { TunnelStatus } from "../api/household.types";
import { saveKey, savedKey } from "../session/keyStore";
import { Button } from "../ui/Button";
import { Panel } from "../ui/Panel";
import { ConnectGrok } from "./ConnectGrok";
import { claudeCodeCommand, desktopAppConfig, mcpAddress } from "./agentSetup";

function NewKeyButton({ onReplaced }: { onReplaced: () => void }) {
  const [isAsking, setIsAsking] = useState(false);
  const replace = async () => {
    saveKey((await household.newKey()).key);
    setIsAsking(false);
    onReplaced();
  };
  if (!isAsking) return <Button onClick={() => setIsAsking(true)}>New key…</Button>;
  return (
    <div className="toolbar">
      <span>Your agents stop working until you give them the new key.</span>
      <Button isStrong onClick={replace}>Yes, make a new key</Button>
      <Button onClick={() => setIsAsking(false)}>Keep my key</Button>
    </div>
  );
}

export function ConnectAgent({ tunnel }: { tunnel: TunnelStatus }) {
  const [key, setKey] = useState(savedKey() ?? "");
  const origin = window.location.origin;
  return (
    <Panel title="Connect your AI agent" tone="pink">
      <p>Each person has their own key, so Coordinate knows who asked. Works with Claude, ChatGPT, Grok or any agent that speaks MCP. Address: <span className="mono">{mcpAddress(origin)}</span></p>
      <div className="label">Claude Code</div>
      <pre className="code">{claudeCodeCommand(origin, key)}</pre>
      <div className="label">Claude Desktop and other desktop apps</div>
      <pre className="code">{desktopAppConfig(key)}</pre>
      <div className="toolbar">
        <Button onClick={() => navigator.clipboard?.writeText(key)}>Copy my key</Button>
        <NewKeyButton onReplaced={() => setKey(savedKey() ?? "")} />
      </div>
      <ConnectGrok tunnel={tunnel} memberKey={key} />
    </Panel>
  );
}
