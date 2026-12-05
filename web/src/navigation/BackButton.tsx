import { Button } from "../ui/Button";
import { BackIcon } from "../ui/Icons";
import { cameFromInsideTheApp, goTo } from "./useCurrentPath";

function goBack(): void {
  if (cameFromInsideTheApp()) window.history.back();
  else goTo("/");
}

export function BackButton() {
  return (
    <Button aria-label="Back" className="round-button only-phone" onClick={goBack}>
      <BackIcon />
    </Button>
  );
}
