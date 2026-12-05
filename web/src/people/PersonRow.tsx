import type { Member } from "../api/household.types";
import { Button } from "../ui/Button";
import { Chip } from "../ui/Chip";
import { Row } from "../ui/Row";

interface PersonRowProps {
  person: Member;
  isMe: boolean;
  canManage: boolean;
  onRemove: (person: Member) => void;
  onMakeOwner: (person: Member) => void;
  onPing: (person: Member) => void;
  getsBanners?: boolean;
}

export function PersonRow({ person, isMe, canManage, onRemove, onMakeOwner, onPing, getsBanners }: PersonRowProps) {
  const isManageable = canManage && !isMe && person.role !== "owner";
  const pingButton = isMe
    ? <Button aria-label="Remind yourself" onClick={() => onPing(person)}>Remind me</Button>
    : <Button aria-label={`Ping ${person.name}`} onClick={() => onPing(person)}>Ping</Button>;
  const actions = (
    <>
      {pingButton}
      {isManageable && <Button onClick={() => onMakeOwner(person)}>Make owner</Button>}
      {isManageable && <Button onClick={() => onRemove(person)}>Remove {person.name}…</Button>}
    </>
  );
  const banners = getsBanners === undefined ? "" : ` · notifications ${getsBanners ? "on" : "off"}`;
  return (
    <Row end={actions}>
      <Chip text={person.name.slice(0, 1)} tone={person.colour} /> {person.name}{isMe ? " (you)" : ""} <span className="muted">{person.role}{banners}</span>
    </Row>
  );
}
