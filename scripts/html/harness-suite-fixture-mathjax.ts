import fs from "node:fs";
import path from "node:path";
import { sourceCode } from "./harness-contract-graph";
import { classicJustfile, factsGuardSource } from "./harness-suite-fixture-classic";

const mathjaxFactsCaller = "scripts/runtime-bundles/runtime-unused-mathjax.ts";

const mathjaxFactsSource = fs.readFileSync(
  path.join(import.meta.dir, "../runtime-bundles/runtime-unused-mathjax.ts"),
  "utf8",
);

const mathjaxFactsReferences = (source = mathjaxFactsSource, justfile = classicJustfile) =>
  sourceCode(source, {
    name: mathjaxFactsCaller,
    read: (name) =>
      name === "Justfile"
        ? justfile
        : name === "scripts/build/cargo_capacity_guard.py"
          ? factsGuardSource
          : undefined,
  });

export { mathjaxFactsReferences, mathjaxFactsSource };
