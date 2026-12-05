export interface RunningCopy {
  address: string;
  stop: () => void;
}

export type Deployment = "home" | "vercel" | "aws";
