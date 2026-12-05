import { useState } from "react";
import { Button } from "./Button";

export function CopyButton({ label, text }: { label: string; text: string }) {
  const [isCopied, setIsCopied] = useState(false);
  const copy = async () => {
    await navigator.clipboard?.writeText(text);
    setIsCopied(true);
  };
  return <Button onClick={copy}>{isCopied ? "Copied" : label}</Button>;
}
