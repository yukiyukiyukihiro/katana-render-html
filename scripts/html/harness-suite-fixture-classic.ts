import fs from "node:fs";
import path from "node:path";
import { sourceCode } from "./harness-contract-graph";

const classicFactsCaller = "scripts/runtime-bundles/runtime-unused-rust-classic.ts";

const classicFactsSource = fs.readFileSync(
  path.join(import.meta.dir, "../runtime-bundles/runtime-unused-rust-classic.ts"),
  "utf8",
);

const classicJustfile = fs.readFileSync(path.join(import.meta.dir, "../../Justfile"), "utf8");

const factsGuardSource = fs.readFileSync(
  path.join(import.meta.dir, "../build/cargo_capacity_guard.py"),
  "utf8",
);

const classicFactsReferences = (
  source = classicFactsSource,
  justfile = classicJustfile,
  guard = true,
) =>
  sourceCode(source, {
    name: classicFactsCaller,
    read: (name) =>
      name === "Justfile"
        ? justfile
        : name === "scripts/build/cargo_capacity_guard.py" && guard
          ? factsGuardSource
          : undefined,
  });

export {
  classicFactsCaller,
  classicFactsReferences,
  classicFactsSource,
  classicJustfile,
  factsGuardSource,
};
