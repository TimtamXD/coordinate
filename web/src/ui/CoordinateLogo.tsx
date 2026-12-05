export function CoordinateLogo({ isLarge = false }: { isLarge?: boolean }) {
  return <img className={isLarge ? "coordinate-logo coordinate-logo-large" : "coordinate-logo"} src="/logo.svg" alt="Coordinate" />;
}
