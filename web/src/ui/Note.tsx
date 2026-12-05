import type { ChildrenProps } from "./ui.types";

export function EmptyNote({ children }: ChildrenProps) {
  return <div className="note note-empty">{children}</div>;
}

export function ProblemNote({ children }: ChildrenProps) {
  return (
    <div role="alert" className="note note-problem">
      {children}
    </div>
  );
}

export function StatusNote({ children }: ChildrenProps) {
  return (
    <div role="status" className="note">
      {children}
    </div>
  );
}
