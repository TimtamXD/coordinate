import { household } from "../api/household";
import { useResource } from "../api/useResource";
import { Button } from "../ui/Button";
import { EmptyNote, StatusNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";
import { Panel } from "../ui/Panel";
import { InboxList } from "./InboxList";
import { PingSheet } from "./PingSheet";
import { useInbox } from "./useInbox";
import { usePeoplePings } from "./usePeoplePings";

function InboxBody() {
  const { load, tryAgain } = useInbox();
  const me = useResource(household.me);
  const people = useResource(household.members);
  const pings = usePeoplePings(me.value?.id);
  if (load.state === "loading") return <StatusNote>Loading your inbox…</StatusNote>;
  if (load.state === "failed") {
    return (
      <Panel title="Couldn’t load your inbox" tone="pink">
        <EmptyNote>Check your connection and try again.</EmptyNote>
        <div><Button isStrong onClick={tryAgain}>Try again</Button></div>
      </Panel>
    );
  }
  if (load.inbox.items.length === 0) {
    return (
      <Panel title="Nothing here yet" tone="plain">
        <EmptyNote>When someone pings you, a reminder goes off or a chore is coming up, it shows here too. Set reminders from People › Remind me.</EmptyNote>
      </Panel>
    );
  }
  return (
    <>
      <InboxList items={load.inbox.items} myId={me.value?.id ?? ""} people={people.value ?? []} onPingBack={pings.open} />
      <p className="muted">Pings, reminders and chore reminders for you, kept 30 days. New stays marked until you leave this page.</p>
      {pings.target && <PingSheet target={pings.target} onClose={pings.close} />}
    </>
  );
}

export function InboxPage() {
  return (
    <>
      <PageHeader kicker="Last 30 days" title="Inbox" />
      <InboxBody />
    </>
  );
}
