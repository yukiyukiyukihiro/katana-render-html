import fs from "node:fs";
import path from "node:path";
import { sourceCode } from "./harness-contract-graph";

function actualBiomeContext(): string {
  return fs.readFileSync(
    path.join(import.meta.dir, "../runtime-bundles/runtime-unused-check.ts"),
    "utf8",
  );
}

function biomeReferences(
  source: string,
  caller = "scripts/runtime-bundles/runtime-unused-check.ts",
): string[] {
  return sourceCode(source, {
    name: caller,
    read: (name) =>
      name === "package.json"
        ? fs.readFileSync(path.join(import.meta.dir, "../../package.json"), "utf8")
        : undefined,
  });
}

export { actualBiomeContext, biomeReferences };
