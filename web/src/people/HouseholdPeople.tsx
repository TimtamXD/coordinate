import { households } from "../api/account";
import type { Member, MemberProfile } from "../api/household.types";
import { useHousehold } from "../app/householdContext";
import { useAvatarBook } from "../avatars/avatarBook";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { PingSheet } from "../notifications/PingSheet";
import { usePeoplePings } from "../notifications/usePeoplePings";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { InviteSomeone } from "../households/invite/InviteSomeone";
import { JoinCodeRow } from "./JoinCodeRow";
import { LeaveHousehold } from "./LeaveHousehold";
import { PersonRow } from "./PersonRow";
import { RenameHousehold } from "./RenameHousehold";
import { useConfirm } from "./useConfirm";

interface HouseholdPeopleProps {
  people: Member[];
  me: MemberProfile | null;
  onPeopleChanged: () => void;
}

export function HouseholdPeople({ people, me, onPeopleChanged }: HouseholdPeopleProps) {
  const { current, onChanged } = useHousehold();
  const removal = useConfirm<Member>();
  const pings = usePeoplePings(me?.id);
  const book = useAvatarBook();
  const avatarChanged = () => {
    onPeopleChanged();
    book.reload();
  };
  const isOwner = current.role === "owner";
  const remove = async (person: Member) => {
    await households.removePerson(person.id);
    removal.cancel();
    onPeopleChanged();
  };
  const makeOwner = async (person: Member) => {
    await households.makeOwner(person.id);
    onPeopleChanged();
  };
  const myself = people.find((person) => person.id === me?.id);
  return (
    <Panel title={`People in ${current.name}`} tone="blue" count={people.length}>
      {people.map((person) => (
        <PersonRow key={person.id} person={person} isMe={person.id === me?.id} canManage={isOwner} onRemove={removal.ask} onMakeOwner={makeOwner} onPing={pings.open} onAvatarChanged={avatarChanged} getsBanners={pings.getsBanners(person)} />
      ))}
      {people.length === 1 && <EmptyNote>Nobody else to ping yet. Invite the people you live with and you can ping each other.</EmptyNote>}
      {pings.target && <PingSheet target={pings.target} onClose={pings.close} />}
      {removal.question && (
        <Dialog title={`Remove ${removal.question.name} from ${current.name}?`}>
          <p>{removal.question.name} loses access straight away, and their agent keys and calendar link stop working. Chores and changes they made stay, under their name.</p>
          <div className="toolbar">
            <Button isStrong onClick={() => remove(removal.question as Member)}>Remove {removal.question.name}</Button>
            <Button onClick={removal.cancel}>Cancel</Button>
          </div>
        </Dialog>
      )}
      {isOwner && <InviteSomeone householdName={current.name} />}
      {isOwner && <JoinCodeRow householdName={current.name} />}
      <div className="toolbar">
        {isOwner && <RenameHousehold currentName={current.name} onRenamed={onChanged} />}
        <LeaveHousehold householdName={current.name} me={myself} people={people} onGone={onChanged} onMakeOwner={makeOwner} />
      </div>
    </Panel>
  );
}
