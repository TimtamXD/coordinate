import type { Page } from "@playwright/test";

const GROK_RETURN = "https://grok.com/oauth/callback";
const CHALLENGE = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
const VERIFIER = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";

export async function grokRegisters(page: Page, returnAddress = GROK_RETURN): Promise<string> {
  return page.evaluate(async (redirectUri) => {
    const reply = await fetch("/oauth/register", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ client_name: "Grok", redirect_uris: [redirectUri] }) });
    return (await reply.json()).client_id as string;
  }, returnAddress);
}

export function signInLink(clientId: string, returnAddress = GROK_RETURN, resource?: string): string {
  const query = new URLSearchParams({ response_type: "code", client_id: clientId, redirect_uri: returnAddress, code_challenge: CHALLENGE, code_challenge_method: "S256", state: "grok-1", ...(resource ? { resource } : {}) });
  return `/oauth/authorize?${query}`;
}

export async function catchReturnToGrok(page: Page): Promise<() => URL> {
  let returned = "";
  await page.route("https://grok.com/**", async (route) => {
    returned = route.request().url();
    await route.fulfill({ body: "Back in Grok" });
  });
  return () => new URL(returned);
}

export async function grokFinishesSignIn(page: Page, clientId: string, returnedTo: () => URL): Promise<string> {
  const code = returnedTo().searchParams.get("code") ?? "";
  const tokens = await page.request.post("/oauth/token", { form: { grant_type: "authorization_code", code, code_verifier: VERIFIER, client_id: clientId, redirect_uri: GROK_RETURN } });
  return (await tokens.json()).access_token;
}
