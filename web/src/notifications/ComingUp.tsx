import { remindersApi } from "../api/notifications";
import type { Reminder } from "../api/notifications.types";
import { useResource } from "../api/useResource";
import { Button } from "../ui/Button";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";
import { useToast } from "../ui/Toast";
import { reminderTime } from "./pingWording";

function whoAndWhen(reminder: Reminder, myId: string): string {
  const forWhom = reminder.for_member_id === myId ? "For you" : `For ${reminder.for_name}`;
  const setBy = reminder.set_by_member_id === myId ? "set by you" : `set by ${reminder.set_by_name}`;
  return `${forWhom} · ${reminderTime(reminder.due_at, new Date())} · ${setBy}`;
}

export function ComingUp({ myId }: { myId: string }) {
  const { show } = useToast();
  const reminders = useResource(remindersApi.upcoming);
  const cancel = async (reminder: Reminder) => {
    await remindersApi.cancel(reminder.id);
    reminders.reload();
    show({
      text: `Cancelled ${reminder.message}.`,
      undo: async () => {
        await remindersApi.restore(reminder.id);
        reminders.reload();
      },
    });
  };
  const upcoming = reminders.value ?? [];
  return (
    <Panel title="Coming up" tone="plain" count={upcoming.length || undefined}>
      {reminders.value && upcoming.length === 0 && <EmptyNote>Nothing coming up. Use Ping › Later on People to set a reminder.</EmptyNote>}
      {upcoming.map((reminder) => (
        <Row key={reminder.id} end={<Button aria-label={`Cancel ${reminder.message}`} onClick={() => cancel(reminder)}>Cancel</Button>}>
          <strong>{reminder.message}</strong> <span className="muted">{whoAndWhen(reminder, myId)}</span>
        </Row>
      ))}
    </Panel>
  );
}
