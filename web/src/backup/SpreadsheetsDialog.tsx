import { backups } from "../api/backup";
import type { SpreadsheetList } from "../api/backup.types";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Row } from "../ui/Row";

const LISTS: { list: SpreadsheetList; name: string }[] = [
  { list: "chores", name: "Chores" },
  { list: "fridge-and-house", name: "Fridge & house" },
  { list: "shopping", name: "Shopping" },
];

export function SpreadsheetsDialog({ onDone }: { onDone: () => void }) {
  return (
    <Dialog title="Download a spreadsheet">
      <p className="muted">One file per list, for Excel, Numbers or Google Sheets. To restore later, use Download backup instead.</p>
      {LISTS.map(({ list, name }) => (
        <Row key={list} end={<Button aria-label={`Download ${name}`} onClick={() => backups.downloadSpreadsheet(list).catch(() => undefined)}>Download</Button>}>
          {name}
        </Row>
      ))}
      <div className="toolbar">
        <Button onClick={onDone}>Done</Button>
      </div>
    </Dialog>
  );
}
