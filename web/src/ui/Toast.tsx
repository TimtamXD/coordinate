import { createContext, useCallback, useContext, useEffect, useState } from "react";
import { Button } from "./Button";
import type { ChildrenProps, ToastControls, ToastMessage } from "./ui.types";

const TOAST_SECONDS = 8;
const ToastContext = createContext<ToastControls>({ show: () => undefined });

export function useToast(): ToastControls {
  return useContext(ToastContext);
}

export function ToastProvider({ children }: ChildrenProps) {
  const [message, setMessage] = useState<ToastMessage | null>(null);
  const show = useCallback((next: ToastMessage) => setMessage(next), []);
  useEffect(() => {
    if (!message) return;
    const timer = setTimeout(() => setMessage(null), TOAST_SECONDS * 1000);
    return () => clearTimeout(timer);
  }, [message]);
  const undo = async () => {
    await message?.undo?.();
    setMessage(null);
  };
  return (
    <ToastContext.Provider value={{ show }}>
      {children}
      {message && (
        <div role="status" className="toast">
          {message.text}
          {message.undo && <Button onClick={undo}>Undo</Button>}
        </div>
      )}
    </ToastContext.Provider>
  );
}
