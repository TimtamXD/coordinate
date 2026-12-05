import { YOUR_ACCOUNT_SECTION } from "../navigation/places";
import { useState } from "react";
import { account } from "../api/account";
import { useHousehold } from "../app/householdContext";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote, StatusNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";
import { useSubmit } from "../ui/useSubmit";

type Opened = "nothing" | "password" | "delete";

function ChangePassword({ onDone }: { onDone: () => void }) {
  const { submit, problem } = useSubmit(async (form) => {
    await account.changePassword(String(form.get("current")), String(form.get("new")));
    onDone();
  });
  return (
    <form className="form" onSubmit={submit}>
      <Field label="Current password" name="current" type="password" autoComplete="current-password" required />
      <Field label="New password" name="new" type="password" autoComplete="new-password" required />
      <Button type="submit" isStrong>Save new password</Button>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}

function DeleteAccount({ onDeleted }: { onDeleted: () => void }) {
  const { submit, problem } = useSubmit(async (form) => {
    await account.deleteAccount(String(form.get("password")));
    onDeleted();
  });
  return (
    <form className="form" onSubmit={submit}>
      <p className="muted">You leave every household. If you're the only owner of a household with other people, hand it over first.</p>
      <Field label="Your password" name="password" type="password" autoComplete="current-password" required />
      <Button type="submit" isStrong>Delete my account for good</Button>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}

export function YourAccount() {
  const { overview, onSignOut } = useHousehold();
  const [opened, setOpened] = useState<Opened>("nothing");
  const [saved, setSaved] = useState(false);
  const signOutEverywhere = async () => {
    await account.signOutEverywhere();
    onSignOut();
  };
  return (
    <Panel id={YOUR_ACCOUNT_SECTION} title="Your account" tone="plain">
      <Row end={<Button onClick={onSignOut}>Sign out</Button>}>{overview.name} · {overview.email}</Row>
      <Row end={<Button onClick={() => setOpened("password")}>Change password</Button>}>Password</Row>
      {opened === "password" && <ChangePassword onDone={() => { setOpened("nothing"); setSaved(true); }} />}
      {saved && <StatusNote>Password changed.</StatusNote>}
      <Row end={<Button onClick={signOutEverywhere}>Sign out everywhere</Button>}>Signed in on {overview.signed_in_devices} {overview.signed_in_devices === 1 ? "device" : "devices"}</Row>
      <Row end={<Button onClick={() => setOpened("delete")}>Delete…</Button>}>Delete my account</Row>
      {opened === "delete" && <DeleteAccount onDeleted={onSignOut} />}
    </Panel>
  );
}
