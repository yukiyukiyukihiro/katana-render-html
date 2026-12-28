import fs from "node:fs";
import path from "node:path";
import { sourceCode } from "./harness-contract-graph";

const root = path.resolve(import.meta.dir, "../..");

const gate = "scripts/runtime-bundles/runtime-unused-check.ts";

const adapterTest = "scripts/runtime-bundles/runtime-unused-semantic-adapter_test.ts";

const read = (name: string) => fs.readFileSync(path.join(root, name), "utf8");

const references = (
  name: string,
  source = read(name),
  changedRead: (name: string) => string | undefined = read,
) => sourceCode(source, { name, read: changedRead });

export { adapterTest, gate, read, references, root };
