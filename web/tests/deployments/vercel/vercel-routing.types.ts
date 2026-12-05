export interface VercelHeaderCondition {
  type: "header";
  key: string;
  value: string;
}

export interface VercelRewrite {
  source: string;
  destination: string;
  has?: VercelHeaderCondition[];
}

export interface VercelSettings {
  rewrites: VercelRewrite[];
  outputDirectory: string;
}

export interface IncomingVisit {
  path: string;
  headers: Record<string, string | undefined>;
}

export type VercelDestination = { kind: "function" } | { kind: "site-file"; file: string } | { kind: "not-found" };
