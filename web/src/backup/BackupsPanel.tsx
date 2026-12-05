import { useState, type ChangeEvent } from "react";
import { backups } from "../api/backup";
import type { BackupStatus } from "../api/backup.types";
import type { Hosting } from "../api/household.types";
import { useResource } from "../api/useResource";
import { localToday } from "../time/formatting";
import { Button } from "../ui/Button";
import { Panel } from "../ui/Panel";
import { ProblemNote } from "../ui/Note";
import { Row } from "../ui/Row";
import { lastBackupLine, shortDate, thingsCount, totalOf } from "./backupWording";
import type { RestoreState } from "./restoring.types";
import { NothingToAdd, RestorePreview } from "./RestoreDialogs";
import { SpreadsheetsDialog } from "./SpreadsheetsDialog";
import { useRestore } from "./useRestore";

const WHATS_IN_IT = "Chores, the fridge and house, shopping, notes and the list of changes. Never passwords, keys, emails, pings or reminders. Keep it private: it holds everyone's things.";
const EXTRA_COPIES: Record<Hosting, string> = {
  home: "This computer also saves a copy every night and keeps 14 of them.",
  cloud: "On the cloud, Coordinate also keeps 24 hours of history for you.",
};

interface BackupsPanelProps {
  isOwner: boolean;
  hosting: Hosting;
}

function StatusLine({ state, status }: { state: RestoreState; status: BackupStatus }) {
  if (state.stage === "checking") return <Row><strong>Checking {state.fileName}…</strong> · Nothing changes yet</Row>;
  if (state.stage === "restored") {
    return <Row><strong>Restored {thingsCount(totalOf(state.summary.adds))} from the {shortDate(state.summary.made_at)} backup</strong> · Find them on Chores, Fridge &amp; house and Shopping. Undo any one in Recent changes.</Row>;
  }
  if (state.stage === "problem") return <ProblemNote><strong>{state.title}</strong> · {state.detail}</ProblemNote>;
  const line = lastBackupLine(status, localToday());
  return <Row><strong>{line.title}</strong> · {line.detail}</Row>;
}

function OwnerButtons({ onDownloaded, onSpreadsheets, onFileChosen }: { onDownloaded: () => void; onSpreadsheets: () => void; onFileChosen: (file: File) => void }) {
  const chosen = (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (file) onFileChosen(file);
  };
  return (
    <div className="toolbar">
      <Button isStrong onClick={() => backups.downloadBackup().then(onDownloaded).catch(() => undefined)}>Download backup</Button>
      <Button onClick={onSpreadsheets}>Spreadsheets…</Button>
      <label className="button">
        Restore from a file…
        <input type="file" accept=".json,application/json" className="visually-hidden" onChange={chosen} />
      </label>
    </div>
  );
}

export function BackupsPanel({ isOwner, hosting }: BackupsPanelProps) {
  const status = useResource(backups.status);
  const [isChoosingSpreadsheet, setIsChoosingSpreadsheet] = useState(false);
  const restore = useRestore(status.reload);
  const current = status.value ?? { last_backup_at: null, downloaded_by: null };
  const isOverdue = lastBackupLine(current, localToday()).isOverdue;
  const isTroubled = isOverdue || restore.state.stage === "problem";
  return (
    <Panel id="backups" title="Backups" tone={isTroubled ? "pink" : "cream"}>
      <StatusLine state={restore.state} status={current} />
      <p className="muted">{WHATS_IN_IT}</p>
      {isOwner ? (
        <>
          <OwnerButtons onDownloaded={status.reload} onSpreadsheets={() => setIsChoosingSpreadsheet(true)} onFileChosen={restore.check} />
          <p className="muted">{EXTRA_COPIES[hosting]}</p>
        </>
      ) : (
        <p>Only owners can download or restore backups. Ask an owner if you need one.</p>
      )}
      {isChoosingSpreadsheet && <SpreadsheetsDialog onDone={() => setIsChoosingSpreadsheet(false)} />}
      {restore.state.stage === "preview" && <RestorePreview summary={restore.state.summary} onConfirm={() => restore.state.stage === "preview" && restore.confirm(restore.state.fileText)} onCancel={restore.cancel} />}
      {restore.state.stage === "nothing-new" && <NothingToAdd summary={restore.state.summary} onDone={restore.cancel} />}
    </Panel>
  );
}
