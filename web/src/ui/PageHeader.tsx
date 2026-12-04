import type { ReactNode } from "react";

export function PageHeader({ kicker, title, art }: { kicker: string; title: string; art?: ReactNode }) {
  return (
    <header className="page-header">
      <div>
        <div className="label">{kicker}</div>
        <h1 className="page-title">{title}</h1>
      </div>
      {art}
    </header>
  );
}
