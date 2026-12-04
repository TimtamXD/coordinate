import type { ApiProblem } from "./problems";

export type ProblemKind = "stopped" | "signed_out" | "refused";
export type ProblemListener = (problem: ApiProblem) => void;
