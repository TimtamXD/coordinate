import type { ReactNode } from "react";

export type Tone = "sky" | "salmon" | "pink" | "butter" | "mint" | "lilac" | "stone";
export type PanelTone = "blue" | "pink" | "cream" | "plain";

export interface ToastMessage {
  text: string;
  undo?: () => Promise<void>;
}

export interface ToastControls {
  show: (message: ToastMessage) => void;
}

export interface ChildrenProps {
  children?: ReactNode;
}

export interface Choice {
  value: string;
  label: string;
}

export interface ChoiceGroupProps {
  label: string;
  choices: Choice[];
  chosen: string | null;
  onChoose: (value: string) => void;
}
