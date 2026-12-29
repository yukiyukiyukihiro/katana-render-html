import path from "node:path";
import { root } from "./performance-history_test-fixtures";

function runHistoryCli(args: string[]): ReturnType<typeof Bun.spawnSync> {
  return Bun.spawnSync(["bun", path.join(import.meta.dir, "performance-history-cli.ts"), ...args], {
    cwd: root,
    stdout: "pipe",
    stderr: "pipe",
  });
}

function outputText(
  output: ReturnType<typeof Bun.spawnSync>["stdout"] | ReturnType<typeof Bun.spawnSync>["stderr"],
  stream: string,
): string {
  if (output === undefined) throw new Error(`${stream} was not captured`);
  return output.toString();
}

export { outputText, runHistoryCli };
