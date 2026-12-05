import { useState } from "react";
import type { TunnelStatus } from "../api/household.types";
import { Button } from "../ui/Button";
import { CopyButton } from "../ui/CopyButton";
import { ProblemNote, StatusNote } from "../ui/Note";
import { addressOnlyConnector, hiddenConnector } from "./agentSetup";

const CONNECTORS_PAGE = "https://grok.com/connectors";
const RESTART_WITH_TUNNEL = "coordinate --tunnel";

function StartTunnelSteps() {
  return (
    <ol className="steps">
      <li>Open PowerShell (Windows) or Terminal (Mac) and install the free tunnel tool once: <span className="mono">winget install --id Cloudflare.cloudflared</span></li>
      <li>Close Coordinate, then start it with <span className="mono">{RESTART_WITH_TUNNEL}</span></li>
      <li>Come back here. Your Grok address appears by itself.</li>
    </ol>
  );
}

function GrokAddress({ publicAddress, memberKey }: { publicAddress: string; memberKey: string }) {
  const [isShown, setIsShown] = useState(false);
  const fullAddress = addressOnlyConnector(publicAddress, memberKey);
  return (
    <>
      <div className="toolbar">
        <span className="code">{isShown ? fullAddress : hiddenConnector(publicAddress, memberKey)}</span>
        <Button onClick={() => setIsShown(!isShown)}>{isShown ? "Hide" : "Show"}</Button>
        <CopyButton label="Copy Grok address" text={fullAddress} />
      </div>
      <ol className="steps">
        <li><a href={CONNECTORS_PAGE} target="_blank" rel="noreferrer">Open Grok connectors</a>, then New Connector, then Custom.</li>
        <li>Paste the address and save.</li>
        <li>Check it: ask Grok “What’s in my fridge?”</li>
        <li>Send a photo: “Add what you see to my fridge, with best-before dates.”</li>
      </ol>
      <p className="muted">This address holds your key: anyone who has it can change your fridge and chores. Don’t share it. If it leaks, use New key… above. It changes each time Coordinate restarts, so paste the new one into Grok then.</p>
    </>
  );
}

function GrokState({ tunnel, memberKey }: { tunnel: TunnelStatus; memberKey: string }) {
  switch (tunnel.state) {
    case "off":
      return <StartTunnelSteps />;
    case "opening":
      return <StatusNote>Opening a public address. This usually takes about 10 seconds.</StatusNote>;
    case "ready":
      return <GrokAddress publicAddress={tunnel.address} memberKey={memberKey} />;
    case "stopped":
      return (
        <ProblemNote>
          The public address stopped, so Grok can’t reach Coordinate. Close Coordinate and start it again with <span className="mono">{RESTART_WITH_TUNNEL}</span>, then paste the new address into Grok.
        </ProblemNote>
      );
  }
}

export function ConnectGrok({ tunnel, memberKey }: { tunnel: TunnelStatus; memberKey: string }) {
  return (
    <section aria-label="Grok" className="subsection">
      <div className="label">Grok</div>
      <p>Send Grok a photo of your fridge and it adds what it sees, with best-before dates. Grok runs on the internet, so Coordinate needs a public address first.</p>
      <GrokState tunnel={tunnel} memberKey={memberKey} />
    </section>
  );
}
