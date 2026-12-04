import type { Invitation } from "../api/household.types";
import { Button } from "../ui/Button";

export function KeyHandover({ invitation }: { invitation: Invitation }) {
  const name = invitation.member.name;
  return (
    <section aria-label={`${name}'s key`} className="card">
      <strong>{name}'s key</strong>
      <pre className="code">{invitation.key}</pre>
      <p className="muted">Give this to {name} privately. It shows only once. {name} pastes it when opening Coordinate, and into their AI agent.</p>
      <Button onClick={() => navigator.clipboard?.writeText(invitation.key)}>Copy</Button>
    </section>
  );
}
