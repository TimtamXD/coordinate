import type { RunningCopy } from "../running-copy.types";

export interface HomeServerOptions {
  isSharedOnNetwork: boolean;
}

export interface HomeServer extends RunningCopy {
  restarts: () => Promise<void>;
  losesPower: () => Promise<void>;
  hasStarted: () => Promise<void>;
}
