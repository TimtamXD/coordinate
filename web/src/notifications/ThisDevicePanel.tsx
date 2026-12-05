import type { ReactNode } from "react";
import { notificationsApi } from "../api/notifications";
import { Button } from "../ui/Button";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { useToast } from "../ui/Toast";
import type { DeviceBanners, DeviceBannerState } from "./bannerSupport.types";

function Situation({ title, detail, children }: { title: string; detail: string; children?: ReactNode }) {
  return (
    <div className="setting-row">
      <span><strong>{title}</strong><span className="muted">{detail}</span></span>
      {children}
    </div>
  );
}

const EXPLAINED: Partial<Record<DeviceBannerState, { title: string; detail: string }>> = {
  "needs-home-screen": { title: "Add Coordinate to your Home Screen first", detail: "Needs iOS 16.4 or later. In Safari tap Share (the square with an arrow), then Add to Home Screen. Open Coordinate from your Home Screen and come back here." },
  blocked: { title: "Notifications are blocked", detail: "Turn them on in settings whenever you like. iPhone: Settings › Notifications › Coordinate. Chrome or Edge: the icon left of the address › Notifications › Allow." },
  unsupported: { title: "This browser can’t show notifications", detail: "On iPhone, add Coordinate to your Home Screen. On a computer, try Chrome, Edge, Firefox or Safari." },
};

export function ThisDevicePanel({ banners }: { banners: DeviceBanners }) {
  const { show } = useToast();
  const { state, turnOn, turnOff } = banners;
  const explained = EXPLAINED[state];
  const sendTest = async () => {
    const { reached } = await notificationsApi.test();
    show({ text: reached === "banner" ? "Test sent. It should pop up in a moment." : "Couldn’t reach this device. Try turning it off and on again." });
  };
  return (
    <Panel title="This device" tone="cream">
      {state === "checking" && <EmptyNote>Checking this device…</EmptyNote>}
      {state === "off" && <Situation title="Notifications are off here" detail="Turn on to get pings and reminders as banners"><Button isStrong onClick={turnOn}>Turn on</Button></Situation>}
      {state === "asking" && <Situation title="Asking your device…" detail="Choose Allow on the pop-up"><Button isStrong disabled>Turn on</Button></Situation>}
      {state === "failed" && <Situation title="Couldn’t turn on" detail="Check your connection and try again"><Button isStrong onClick={turnOn}>Try again</Button></Situation>}
      {state === "on" && (
        <Situation title="On for this device" detail="Pings and reminders arrive as banners">
          <span className="toolbar"><Button onClick={sendTest}>Send a test</Button><Button onClick={turnOff}>Turn off here</Button></span>
        </Situation>
      )}
      {explained && <Situation {...explained} />}
    </Panel>
  );
}
