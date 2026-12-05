export interface AgentCanDoIt {
  tools: string[];
  test: string;
}

export interface OnlyAPersonCanDoIt {
  humanOnly: string;
}

export type AgentPath = AgentCanDoIt | OnlyAPersonCanDoIt;

export interface UserFlow {
  id: string;
  name: string;
  isBuilt: boolean;
  steps: string[];
  agent: AgentPath;
}
