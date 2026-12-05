import { pingsApi } from "../api/notifications";
import type { Ping } from "../api/notifications.types";
import { clockTime } from "../time/formatting";
import { Button } from "../ui/Button";
import { ActorAvatar } from "../avatars/ActorAvatar";
import { Panel } from "../ui/Panel";

interface PingsForYouProps {
  pings: Ping[];
  onChange: () => void;
}

export function PingsForYou({ pings, onChange }: PingsForYouProps) {
  if (pings.length === 0) return null;
  const gotIt = async (ping: Ping) => {
    await pingsApi.gotIt(ping.id);
    onChange();
  };
  return (
    <Panel title="Pings for you" tone="pink" count={pings.length}>
      {pings.map((ping) => (
        <div key={ping.id} className="card ping-card">
          <span className="muted row-who"><ActorAvatar actor={{ member_id: ping.from_member_id, agent: null }} /> {ping.from_name} pinged you · {clockTime(ping.sent_at)}</span>
          <p className="quote">{ping.message}</p>
          <div className="toolbar">
            <Button aria-label={`Got it, ${ping.from_name}`} onClick={() => gotIt(ping)}>Got it</Button>
          </div>
        </div>
      ))}
    </Panel>
  );
}
