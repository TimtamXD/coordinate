import type { ReactNode } from "react";
import type { PanelTone } from "./ui.types";

interface PanelProps {
  title: string;
  tone: PanelTone;
  count?: number;
  action?: ReactNode;
  id?: string;
  children: ReactNode;
}

export function Panel({ title, tone, count, action, id, children }: PanelProps) {
  return (
    <section id={id} aria-label={title} className={`panel panel-${tone}`}>
      <div className="panel-head">
        <h2 className="panel-title">
          {title} {count !== undefined && <span className="mono muted">{count}</span>}
        </h2>
        {action}
      </div>
      {children}
    </section>
  );
}
