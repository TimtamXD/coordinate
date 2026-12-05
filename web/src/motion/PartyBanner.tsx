import type { Member } from "../api/household.types";
import { Avatar } from "../avatars/Avatar";
import { personLook } from "../avatars/avatarLooks";

export function PartyBanner({ people }: { people: Member[] }) {
  return (
    <div className="party-banner" aria-hidden="true">
      <div className="party-title">All done today!</div>
      <div className="party-people">
        {people.map((person) => <span key={person.id} className="party-person"><Avatar look={personLook(person)} size="large" /></span>)}
      </div>
    </div>
  );
}
