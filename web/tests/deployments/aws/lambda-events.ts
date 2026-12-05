import type { FunctionUrlAnswer, FunctionUrlEvent, VisitToHandOver } from "./lambda-events.types";

export const FUNCTION_ADDRESS = "abc123.lambda-url.ap-southeast-2.on.aws";
const COOKIE_HEADER = "cookie";

function singleValuedHeaders(headers: VisitToHandOver["headers"]): Record<string, string> {
  return Object.fromEntries(
    Object.entries(headers)
      .filter(([name, value]) => value !== undefined && name !== COOKIE_HEADER)
      .map(([name, value]) => [name.toLowerCase(), Array.isArray(value) ? value.join(",") : String(value)]),
  );
}

function cookiesFrom(headers: VisitToHandOver["headers"]): string[] | undefined {
  const cookie = headers[COOKIE_HEADER];
  if (cookie === undefined) return undefined;
  return String(cookie).split(";").map((piece) => piece.trim()).filter(Boolean);
}

export function asFunctionUrlEvent(visit: VisitToHandOver, requestId: string): FunctionUrlEvent {
  const address = new URL(visit.url, `https://${FUNCTION_ADDRESS}`);
  const headers: Record<string, string> = { ...singleValuedHeaders(visit.headers), host: FUNCTION_ADDRESS, "x-forwarded-proto": "https" };
  const now = new Date();
  return {
    version: "2.0",
    routeKey: "$default",
    rawPath: address.pathname,
    rawQueryString: address.search.replace(/^\?/, ""),
    cookies: cookiesFrom(visit.headers),
    headers,
    requestContext: {
      accountId: "anonymous",
      apiId: "abc123",
      domainName: FUNCTION_ADDRESS,
      domainPrefix: "abc123",
      requestId,
      routeKey: "$default",
      stage: "$default",
      time: now.toUTCString(),
      timeEpoch: now.getTime(),
      http: { method: visit.method, path: address.pathname, protocol: "HTTP/1.1", sourceIp: visit.visitor, userAgent: headers["user-agent"] ?? "" },
    },
    body: visit.body.toString("base64"),
    isBase64Encoded: true,
  };
}

export function answerHeaders(answer: FunctionUrlAnswer): Record<string, string | string[]> {
  const repeated = Object.entries(answer.multiValueHeaders ?? {}).map(([name, values]) => [name, values.join(",")]);
  const cookies = answer.cookies?.length ? { "set-cookie": answer.cookies } : {};
  return { ...Object.fromEntries(repeated), ...answer.headers, ...cookies };
}

export function answerBody(answer: FunctionUrlAnswer): Buffer {
  return Buffer.from(answer.body ?? "", answer.isBase64Encoded ? "base64" : "utf8");
}
