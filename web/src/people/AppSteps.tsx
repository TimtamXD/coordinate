import { isReachableByOthers } from "../households/invite/inviteMessage";
import { CopyButton } from "../ui/CopyButton";
import { mcpAddress } from "./agentSetup";

const APP_STEPS = [
  { app: "Claude", steps: "Settings › Connectors › Add custom connector › paste › Connect" },
  { app: "Grok", steps: "grok.com › Connectors › New connector › Custom › paste › sign in" },
  { app: "ChatGPT", steps: "Settings › Apps › Advanced › Developer mode › Create app › paste" },
  { app: "Something else", steps: "Any app that takes an MCP server address works the same way." },
];

export function AppSteps({ origin }: { origin: string }) {
  const address = mcpAddress(origin);
  return (
    <>
      <p>Paste one address into your AI app, then sign in when it asks. No keys to copy.</p>
      <div className="toolbar">
        <span className="code mono">{address}</span>
        <CopyButton label="Copy address" text={address} />
      </div>
      {!isReachableByOthers(origin) && <p className="note">Coordinate only runs on this computer right now, so AI apps on the internet can't reach it. Start it with <span className="mono">coordinate --tunnel</span> to get a public address.</p>}
      <ul className="rows" aria-label="Where to paste it">
        {APP_STEPS.map(({ app, steps }) => (
          <li key={app} className="row"><span><strong>{app}</strong> <span className="muted">{steps}</span></span></li>
        ))}
      </ul>
    </>
  );
}
