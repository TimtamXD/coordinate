import http from "node:http";
import type { FunctionUrlAnswer, FunctionUrlEvent, Invocation } from "./lambda-events.types";

const RUNTIME_PATH = "/2018-06-01/runtime";
const NEXT_INVOCATION = `${RUNTIME_PATH}/invocation/next`;
const INVOCATION_REPLY = new RegExp(`^${RUNTIME_PATH}/invocation/([^/]+)/(response|error)$`);
const FUNCTION_ARN = "arn:aws:lambda:ap-southeast-2:000000000000:function:coordinate";
const INVOCATION_TIME_LIMIT_MILLISECONDS = 30_000;
const FUNCTION_FAILED: FunctionUrlAnswer = { statusCode: 502, body: "The Coordinate function failed" };

function readBody(request: http.IncomingMessage): Promise<string> {
  return new Promise((resolve) => {
    const pieces: Buffer[] = [];
    request.on("data", (piece) => pieces.push(piece));
    request.on("end", () => resolve(Buffer.concat(pieces).toString("utf8")));
  });
}

export class LambdaRuntimeStandIn {
  private waiting: Invocation[] = [];
  private answering = new Map<string, Invocation>();
  private idleFunction: http.ServerResponse | undefined;
  readonly server = http.createServer((request, response) => this.handle(request, response));

  invoke(event: FunctionUrlEvent): Promise<FunctionUrlAnswer> {
    return new Promise((resolve) => {
      this.waiting.push({ id: event.requestContext.requestId, event, answer: resolve });
      this.handOverNext();
    });
  }

  private handOverNext(): void {
    const invocation = this.waiting[0];
    const idleFunction = this.idleFunction;
    if (!invocation || !idleFunction) return;
    this.waiting.shift();
    this.idleFunction = undefined;
    this.answering.set(invocation.id, invocation);
    idleFunction.writeHead(200, {
      "content-type": "application/json",
      "lambda-runtime-aws-request-id": invocation.id,
      "lambda-runtime-deadline-ms": String(Date.now() + INVOCATION_TIME_LIMIT_MILLISECONDS),
      "lambda-runtime-invoked-function-arn": FUNCTION_ARN,
      "lambda-runtime-trace-id": `Root=1-${invocation.id}`,
    });
    idleFunction.end(JSON.stringify(invocation.event));
  }

  private async handle(request: http.IncomingMessage, response: http.ServerResponse): Promise<void> {
    if (request.method === "GET" && request.url === NEXT_INVOCATION) {
      this.idleFunction = response;
      return this.handOverNext();
    }
    const reply = INVOCATION_REPLY.exec(request.url ?? "");
    const body = await readBody(request);
    response.writeHead(202).end();
    const invocation = reply && this.answering.get(reply[1]);
    if (!reply || !invocation) return;
    this.answering.delete(reply[1]);
    invocation.answer(reply[2] === "response" ? JSON.parse(body) : FUNCTION_FAILED);
  }
}
