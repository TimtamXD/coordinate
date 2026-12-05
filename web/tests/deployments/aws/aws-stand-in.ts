import { spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { freePort, temporaryFolder, waitUntilAnswering } from "../local-processes";
import type { RunningCopy } from "../running-copy.types";
import { REPOSITORY_ROOT } from "../vercel/vercel-routing";
import { answerBody, answerHeaders, asFunctionUrlEvent } from "./lambda-events";
import { LambdaRuntimeStandIn } from "./lambda-runtime-stand-in";

const FUNCTION_BINARY = process.env.COORDINATE_AWS_FUNCTION_BINARY ?? path.join(REPOSITORY_ROOT, "target/aws/function-test/bootstrap");
const LOCAL_ADDRESS = "127.0.0.1";
const VISITOR_ADDRESS = "127.0.0.1";
const CLOUDFRONT_HAND_OFF = randomUUID() + randomUUID();

function lambdaEnvironment(runtimePort: number, databaseFolder: string): NodeJS.ProcessEnv {
  return {
    PATH: process.env.PATH,
    AWS_LAMBDA_RUNTIME_API: `${LOCAL_ADDRESS}:${runtimePort}`,
    AWS_LAMBDA_FUNCTION_NAME: "coordinate",
    AWS_LAMBDA_FUNCTION_VERSION: "$LATEST",
    AWS_LAMBDA_FUNCTION_MEMORY_SIZE: "1024",
    AWS_LAMBDA_LOG_GROUP_NAME: "/aws/lambda/coordinate",
    AWS_LAMBDA_LOG_STREAM_NAME: "stand-in",
    TURSO_DATABASE_URL: `file:${path.join(databaseFolder, "household.db")}`,
    COORDINATE_CLOUDFRONT_HAND_OFF: CLOUDFRONT_HAND_OFF,
  };
}

function asCloudfrontForwardsIt(request: http.IncomingMessage): http.IncomingHttpHeaders {
  return {
    ...request.headers,
    "x-coordinate-cloudfront": CLOUDFRONT_HAND_OFF,
    "x-coordinate-host": request.headers.host,
    "x-coordinate-visitor": VISITOR_ADDRESS,
  };
}

function cloudfrontStandIn(runtime: LambdaRuntimeStandIn): http.Server {
  return http.createServer((request, response) => {
    const pieces: Buffer[] = [];
    request.on("data", (piece) => pieces.push(piece));
    request.on("end", async () => {
      const visit = { method: request.method ?? "GET", url: request.url ?? "/", headers: asCloudfrontForwardsIt(request), body: Buffer.concat(pieces), visitor: VISITOR_ADDRESS };
      const answer = await runtime.invoke(asFunctionUrlEvent(visit, randomUUID()));
      response.writeHead(answer.statusCode, answerHeaders(answer)).end(answerBody(answer));
    });
  });
}

export async function startAwsCopy(): Promise<RunningCopy> {
  const [runtimePort, sitePort] = [await freePort(), await freePort()];
  const databaseFolder = temporaryFolder("aws");
  const runtime = new LambdaRuntimeStandIn();
  runtime.server.listen(runtimePort, LOCAL_ADDRESS);
  const coordinateFunction = spawn(FUNCTION_BINARY, [], { env: lambdaEnvironment(runtimePort, databaseFolder), stdio: "ignore" });
  const site = cloudfrontStandIn(runtime).listen(sitePort, LOCAL_ADDRESS);
  const address = `http://localhost:${sitePort}`;
  await waitUntilAnswering(address);
  return {
    address,
    stop: () => {
      site.close();
      coordinateFunction.kill();
      runtime.server.close();
      fs.rmSync(databaseFolder, { recursive: true, force: true });
    },
  };
}
