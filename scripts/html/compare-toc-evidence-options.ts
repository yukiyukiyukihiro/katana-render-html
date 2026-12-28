import fs from "node:fs";
import path from "node:path";
import type { JsonValue } from "./dynamic-state";

export interface Options {
  krrRoot: string;
  chromeRoot: string;
  binarySha256: string;
  binaryPath: string;
  manifestPath: string;
  output: string;
  krrPrefix: string;
  chromePrefix: string;
}

export function options(argv: string[]): Options {
  const value = (name: string): string => {
    const index = argv.indexOf(name);
    const result = argv.at(index + 1);
    if (index < 0 || result === undefined || result.startsWith("--"))
      throw new Error(`missing ${name}`);
    return result;
  };
  return {
    krrRoot: path.resolve(value("--krr-root")),
    chromeRoot: path.resolve(value("--chrome-root")),
    binarySha256: value("--binary-sha256"),
    binaryPath: path.resolve(value("--binary-path")),
    manifestPath: path.resolve(value("--manifest")),
    output: path.resolve(value("--output")),
    krrPrefix: argv.includes("--krr-prefix") ? value("--krr-prefix") : "current-toc",
    chromePrefix: argv.includes("--chrome-prefix") ? value("--chrome-prefix") : "full-png-current",
  };
}

export function read(file: string): { [key: string]: JsonValue } {
  const value = JSON.parse(fs.readFileSync(file, "utf8")) as JsonValue;
  if (typeof value !== "object" || value === null || Array.isArray(value))
    throw new Error(`invalid report: ${file}`);
  return value as { [key: string]: JsonValue };
}

export const REQUIRED_DESTINATIONS = new Set([
  "ch1",
  "s11",
  "s12",
  "s13",
  "s14",
  "s15",
  "ch2",
  "s21",
  "s22",
  "s23",
  "s24",
  "s25",
  "s26",
  "s27",
  "s28",
  "changelog",
]);
