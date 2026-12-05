import { notificationsApi } from "../api/notifications";
import type { NotificationSettings } from "../api/notifications.types";
import { useResource } from "../api/useResource";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { Switch } from "../ui/Switch";

const CHORE_MINUTES = [
  { minutes: 0, label: "At the time" },
  { minutes: 15, label: "15 min before" },
  { minutes: 30, label: "30 min before" },
  { minutes: 60, label: "1 hour before" },
];

const SWITCHES: { setting: "pings" | "reminders" | "quiet_overnight"; title: string; detail: string }[] = [
  { setting: "pings", title: "Pings", detail: "When someone at home needs you now" },
  { setting: "reminders", title: "Reminders", detail: "Ones people or agents set for you, and your chores" },
  { setting: "quiet_overnight", title: "Quiet overnight", detail: "10 pm to 7 am: banners wait until morning" },
];

export function WhatReachesYou() {
  const settings = useResource(notificationsApi.settings);
  const change = async (update: Partial<NotificationSettings>) => {
    await notificationsApi.change(update);
    settings.reload();
  };
  const current = settings.value;
  return (
    <Panel title="What reaches you" tone="blue">
      {!current && <EmptyNote>Loading…</EmptyNote>}
      {current && SWITCHES.map((row) => (
        <div key={row.setting} className="setting-row">
          <span><strong>{row.title}</strong><span className="muted">{row.detail}</span></span>
          <Switch label={row.title} isOn={current[row.setting]} onChange={(isOn) => change({ [row.setting]: isOn })} />
        </div>
      ))}
      {current && (
        <label className="setting-row">
          <span><strong>Before my chores</strong><span className="muted">Chores with a time, given to you</span></span>
          <select className="input" value={current.minutes_before_chores} onChange={(event) => change({ minutes_before_chores: Number(event.target.value) })}>
            {CHORE_MINUTES.map((choice) => <option key={choice.minutes} value={choice.minutes}>{choice.label}</option>)}
          </select>
        </label>
      )}
    </Panel>
  );
}
