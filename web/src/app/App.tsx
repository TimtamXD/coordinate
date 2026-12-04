import { useState } from "react";
import { household } from "../api/household";
import { useResource } from "../api/useResource";
import { savedKey } from "../session/keyStore";
import { SetupPage } from "../setup/SetupPage";
import { ToastProvider } from "../ui/Toast";
import { Shell } from "./Shell";

export function App() {
  const [hasKey, setHasKey] = useState(savedKey() !== null);
  const status = useResource(household.status, String(hasKey));
  if (status.isLoading) return null;
  const isReady = status.value?.is_set_up && hasKey;
  return (
    <ToastProvider>
      {isReady ? (
        <Shell homeName={status.value?.home_name ?? "Home"} />
      ) : (
        <SetupPage isHomeSetUp={status.value?.is_set_up ?? false} onReady={() => setHasKey(true)} />
      )}
    </ToastProvider>
  );
}
