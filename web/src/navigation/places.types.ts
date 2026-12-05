import type { ReactElement } from "react";

export interface MainPlace {
  path: string;
  label: string;
  shortLabel: string;
  icon: () => ReactElement;
}
