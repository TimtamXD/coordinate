import { Button } from "../ui/Button";
import { BackIcon } from "../ui/Icons";
import { goTo } from "./useCurrentPath";

const FIRST_PAGE_OF_VISIT = 1;

function goBack(): void {
  if (window.history.length > FIRST_PAGE_OF_VISIT) window.history.back();
  else goTo("/");
}

export function BackButton() {
  return (
    <Button aria-label="Back" className="round-button only-phone" onClick={goBack}>
      <BackIcon />
    </Button>
  );
}
