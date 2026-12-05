import { savedKey } from "../session/keyStore";
import { Button } from "../ui/Button";
import { Panel } from "../ui/Panel";
import { addressOnlyConnector } from "./agentSetup";

const CONNECTORS_PAGE = "https://grok.com/connectors";

function GrokSteps({ connectorAddress }: { connectorAddress: string }) {
  return (
    <>
      <pre className="code">{connectorAddress}</pre>
      <div className="toolbar">
        <Button onClick={() => navigator.clipboard?.writeText(connectorAddress)}>Copy Grok address</Button>
        <a className="button" href={CONNECTORS_PAGE} target="_blank" rel="noreferrer">Open Grok connectors</a>
      </div>
      <p className="muted">In Grok: New Connector, then Custom, then paste the address. The address changes each time Coordinate restarts, so add it again after a restart.</p>
    </>
  );
}

export function ConnectGrok({ publicAddress }: { publicAddress: string | null }) {
  return (
    <Panel title="Connect Grok" tone="plain">
      <p>Grok runs on the internet, so it needs a public address for Coordinate. Then you can send it a photo of your fridge and ask it to add what it sees, with the best-before dates.</p>
      {publicAddress ? (
        <GrokSteps connectorAddress={addressOnlyConnector(publicAddress, savedKey() ?? "")} />
      ) : (
        <p>
          Stop Coordinate and start it again with <span className="mono">coordinate --tunnel</span>. It needs the free cloudflared tool first: on Windows run{" "}
          <span className="mono">winget install --id Cloudflare.cloudflared</span>. Then come back here for your Grok address.
        </p>
      )}
    </Panel>
  );
}
