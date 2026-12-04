const KEY_NAME = "coordinate.key";

export function savedKey(): string | null {
  return localStorage.getItem(KEY_NAME);
}

export function saveKey(key: string): void {
  localStorage.setItem(KEY_NAME, key);
}

export function forgetKey(): void {
  localStorage.removeItem(KEY_NAME);
}
