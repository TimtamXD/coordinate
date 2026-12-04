import type { MemberProfile } from "../api/household.types";
import { Button } from "../ui/Button";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";

export function CalendarsAndApps({ me }: { me: MemberProfile | null }) {
  const calendarLink = me ? `${window.location.origin}${me.calendar_path}` : "";
  return (
    <Panel title="Calendars and to-do apps" tone="cream">
      <Row end={<Button onClick={() => navigator.clipboard?.writeText(calendarLink)}>Copy calendar link</Button>}>
        Your chores in Apple Calendar or Outlook. Subscribe to this link from a calendar app on this computer or your home network (Google Calendar can't reach it yet).
      </Row>
      <Row>Todoist: your agent can add chores to Todoist with its own Todoist connector. A direct link from Coordinate comes next.</Row>
    </Panel>
  );
}
