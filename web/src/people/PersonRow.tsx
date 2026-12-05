import { useState } from "react";
import { avatarsApi } from "../api/avatars";
import type { Member } from "../api/household.types";
import { Avatar } from "../avatars/Avatar";
import { personChoices } from "../avatars/avatarChoices";
import { personLook } from "../avatars/avatarLooks";
import { AvatarPicker } from "../avatars/AvatarPicker";
import { Button } from "../ui/Button";
import { Row } from "../ui/Row";

interface PersonRowProps {
  person: Member;
  isMe: boolean;
  canManage: boolean;
  onRemove: (person: Member) => void;
  onMakeOwner: (person: Member) => void;
  onPing: (person: Member) => void;
  onAvatarChanged: () => void;
  getsBanners?: boolean;
}

export function PersonRow({ person, isMe, canManage, onRemove, onMakeOwner, onPing, onAvatarChanged, getsBanners }: PersonRowProps) {
  const [isPickingAvatar, setIsPickingAvatar] = useState(false);
  const isManageable = canManage && !isMe && person.role !== "owner";
  const pingButton = isMe
    ? <Button aria-label="Remind yourself" onClick={() => onPing(person)}>Remind me</Button>
    : <Button aria-label={`Ping ${person.name}`} onClick={() => onPing(person)}>Ping</Button>;
  const actions = (
    <>
      {isMe && <Button aria-label="Change your avatar" onClick={() => setIsPickingAvatar(true)}>Change avatar</Button>}
      {pingButton}
      {isManageable && <Button onClick={() => onMakeOwner(person)}>Make owner</Button>}
      {isManageable && <Button onClick={() => onRemove(person)}>Remove {person.name}…</Button>}
    </>
  );
  const banners = getsBanners === undefined ? "" : ` · notifications ${getsBanners ? "on" : "off"}`;
  const pickMine = async (avatar: string) => {
    await avatarsApi.pickMine(avatar);
    onAvatarChanged();
  };
  return (
    <>
      <Row end={actions}>
        <span className="row-who">
          <Avatar look={personLook(person)} label={`${person.name}'s avatar, ${person.avatar}`} />
          <span>{person.name}{isMe ? " (you)" : ""} <span className="muted">{person.role}{banners}</span></span>
        </span>
      </Row>
      {isPickingAvatar && <AvatarPicker title="Pick your avatar" choices={personChoices(person.colour)} current={person.avatar} onSave={pickMine} onClose={() => setIsPickingAvatar(false)} />}
    </>
  );
}
