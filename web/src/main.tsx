import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./app/App";
import { rememberInviteFromAddress } from "./households/invite/pendingInvite";
import { registerServiceWorker } from "./notifications/browserBanners";
import "@fontsource/instrument-serif/latin-400.css";
import "@fontsource/dm-sans/latin-400.css";
import "@fontsource/dm-sans/latin-600.css";
import "@fontsource/dm-mono/latin-400.css";
import "./theme/tokens.css";
import "./theme/components.css";
import "./theme/navigation.css";
import "./theme/phone.css";
import "./theme/notifications.css";
import "./theme/loading.css";
import "./theme/avatars.css";
import "./theme/motion.css";
import "./theme/games.css";
import "./theme/billing.css";
import "./theme/quickAdd.css";

rememberInviteFromAddress();
registerServiceWorker();

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
