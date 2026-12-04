import type { ReactNode } from "react";

export function Row({ children, end }: { children: ReactNode; end?: ReactNode }) {
  return (
    <div className="row">
      <span>{children}</span>
      <span className="row-end">{end}</span>
    </div>
  );
}
