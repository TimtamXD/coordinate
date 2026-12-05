import fs from "node:fs";
import path from "node:path";
import { temporaryFolder } from "../local-processes";
import { REPOSITORY_ROOT } from "../vercel/vercel-routing";
import { docker, IMAGE } from "./docker";

const RELEASE_BINARY = process.env.COORDINATE_BINARY ?? path.join(REPOSITORY_ROOT, "server/target/release/coordinate");

export default function buildImage(): void {
  const context = temporaryFolder("image");
  fs.copyFileSync(RELEASE_BINARY, path.join(context, "coordinate"));
  fs.copyFileSync(path.join(import.meta.dirname, "self-hosted.Dockerfile"), path.join(context, "Dockerfile"));
  docker("build", "--quiet", "--tag", IMAGE, context);
  fs.rmSync(context, { recursive: true, force: true });
}
