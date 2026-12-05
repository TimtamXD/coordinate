import { useState } from "react";
import { household } from "../api/household";
import type { Hosting, TunnelStatus } from "../api/household.types";
import { Button } from "../ui/Button";
import { CopyButton } from "../ui/CopyButton";
import { Panel } from "../ui/Panel";
import { AppSteps } from "./AppSteps";
import { ConnectedApps } from "./ConnectedApps";
import { ConnectGrok } from "./ConnectGrok";
import { claudeCodeCommand, desktopAppConfig } from "./agentSetup";

const KEY_PLACEHOLDER = "YOUR-KEY";

function MakeKey({ hasKey, onMade }: { hasKey: boolean; onMade: (key: string) => void }) {
  const [isAsking, setIsAsking] = useState(false);
  const make = async () => {
    onMade((await household.newKey()).key);
    setIsAsking(false);
  };
  if (!isAsking) return <Button isStrong={!hasKey} onClick={() => setIsAsking(true)}>{hasKey ? "New key…" : "Make a key…"}</Button>;
  return (
    <div className="toolbar">
      <span>Any key you made before for this household stops working. The new one shows only once.</span>
      <Button isStrong onClick={make}>Make the key</Button>
      <Button onClick={() => setIsAsking(false)}>Cancel</Button>
    </div>
  );
}

export function ConnectAgent({ tunnel, hosting }: { tunnel: TunnelStatus; hosting: Hosting }) {
  const [madeKey, setMadeKey] = useState<string | null>(null);
  const key = madeKey ?? KEY_PLACEHOLDER;
  const origin = window.location.origin;
  const grokAddress: TunnelStatus = hosting === "cloud" ? { state: "ready", address: origin } : tunnel;
  return (
    <Panel title="Connect your AI agent" tone="pink">
      <AppSteps origin={origin} />
      <div className="label">Connected apps</div>
      <ConnectedApps />
      <div className="label">Or use a key (Claude Code, desktop apps)</div>
      <p className="muted">A key belongs to you in this household only, so an agent can only ever see this household.</p>
      <div className="toolbar">
        <MakeKey hasKey={madeKey !== null} onMade={setMadeKey} />
        {madeKey && <CopyButton label="Copy my key" text={madeKey} />}
      </div>
      {madeKey && <p className="muted">This key shows only now. Paste it into your agent, then you can leave this page.</p>}
      <div className="label">Claude Code</div>
      <pre className="code">{claudeCodeCommand(origin, key)}</pre>
      <div className="label">Claude Desktop and other desktop apps</div>
      <pre className="code">{desktopAppConfig(key)}</pre>
      <ConnectGrok tunnel={grokAddress} memberKey={key} />
    </Panel>
  );
}
