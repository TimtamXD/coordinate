import type { ChildrenProps } from "./ui.types";

export function TextLink({ onOpen, children }: ChildrenProps & { onOpen: () => void }) {
  return (
    <a
      href="#"
      onClick={(event) => {
        event.preventDefault();
        onOpen();
      }}
    >
      {children}
    </a>
  );
}
