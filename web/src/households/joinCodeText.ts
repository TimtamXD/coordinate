const HALF = 4;

export function spacedJoinCode(code: string): string {
  return `${code.slice(0, HALF)} ${code.slice(HALF)}`;
}
