import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

function readPart(name) {
  const text = readFileSync(new URL(`./bootstrap/${name}`, import.meta.url), "utf8");
  if (name === "07-element-properties.js") return text.replace(/};\n$/, "");
  if (name === "08-element-methods.js")
    return text.replace(/^const __krrElementPrototype = \{\n/, "");
  return text;
}

export function bootstrapSource() {
  const source = readPart("sources.list").trimEnd().split("\n").map(readPart).join("");
  const expected = "2027154175f59e7619495b1451876abce774d758d4e57aef0c6e2c1d93c2f82b";
  if (createHash("sha256").update(source).digest("hex") !== expected) {
    throw new Error("DOM bootstrap differs from the bundled V8 cache source");
  }
  return source;
}

if (import.meta.main) process.stdout.write(bootstrapSource());
