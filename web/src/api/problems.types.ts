import type { ApiProblem } from "./problems";

export type ProblemKind = "stopped" | "signed_out" | "not_in_household" | "refused";
export type ProblemListener = (problem: ApiProblem) => void;
