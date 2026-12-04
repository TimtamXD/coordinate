import { useState, type FormEvent } from "react";
import { household } from "../api/household";
import type { Invitation, Member } from "../api/household.types";
import { Button } from "../ui/Button";
import { Chip } from "../ui/Chip";
import { Field } from "../ui/Field";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";
import { KeyHandover } from "./KeyHandover";

export function PeoplePanel({ members, onInvited }: { members: Member[]; onInvited: () => void }) {
  const [invitation, setInvitation] = useState<Invitation | null>(null);
  const invite = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = event.currentTarget;
    setInvitation(await household.invite(String(new FormData(form).get("name"))));
    form.reset();
    onInvited();
  };
  return (
    <Panel title="People in this home" tone="blue" count={members.length}>
      {members.map((member) => (
        <Row key={member.id}><Chip text={member.name.slice(0, 1)} tone={member.colour} /> {member.name}</Row>
      ))}
      <form className="toolbar" onSubmit={invite}>
        <Field label="Their name" name="name" placeholder="Sam" />
        <Button type="submit">Invite</Button>
      </form>
      {invitation && <KeyHandover invitation={invitation} />}
    </Panel>
  );
}
