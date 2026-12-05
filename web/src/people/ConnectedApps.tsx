import { apps } from "../api/apps";
import { useResource } from "../api/useResource";
import { Button } from "../ui/Button";
import { shortDate } from "./connectedAppText";

export function ConnectedApps() {
  const connected = useResource(apps.connected);
  const disconnect = async (connectionId: string) => {
    await apps.disconnect(connectionId);
    connected.reload();
  };
  if (!connected.value?.length) return <p className="muted">No AI apps connected yet.</p>;
  return (
    <ul className="rows" aria-label="Connected apps">
      {connected.value.map((app) => (
        <li key={app.id} className="row">
          <span><strong>{app.name}</strong> · {app.returns_to} · connected {shortDate(app.connected_at)}</span>
          <Button onClick={() => disconnect(app.id)} aria-label={`Disconnect ${app.name}`}>Disconnect</Button>
        </li>
      ))}
    </ul>
  );
}
