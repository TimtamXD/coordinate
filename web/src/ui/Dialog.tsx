import type { ReactNode } from "react";

interface DialogProps {
  title: string;
  children: ReactNode;
}

export function Dialog({ title, children }: DialogProps) {
  return (
    <section role="dialog" aria-label={title} className="card dialog">
      <strong>{title}</strong>
      {children}
    </section>
  );
}
