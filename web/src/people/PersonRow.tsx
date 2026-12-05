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
}

export function PersonRow({ person, isMe, canManage, onRemove, onMakeOwner }: PersonRowProps) {
  const isManageable = canManage && !isMe && person.role !== "owner";
  const actions = isManageable && (
    <>
      <Button onClick={() => onMakeOwner(person)}>Make owner</Button>
      <Button onClick={() => onRemove(person)}>Remove {person.name}…</Button>
    </>
  );
  return (
    <Row end={actions}>
      <Chip text={person.name.slice(0, 1)} tone={person.colour} /> {person.name}{isMe ? " (you)" : ""} <span className="muted">{person.role}</span>
    </Row>
  );
}
