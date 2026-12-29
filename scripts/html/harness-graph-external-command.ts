import { identifierKey } from "./harness-graph-ast";
import { commandCode } from "./harness-graph-commands";
import { importDirectoryJoin } from "./harness-graph-proxy";
import { isCode, literal, object, type ResolvedStaticBindings } from "./harness-graph-values";

function evalChildCode(elements: unknown[], words: string[]): string[] {
  if (elements.length !== 3 || elements.some((element) => object(element)?.spread) || !words[2])
    return ["!unresolved-executable"];
  return commandCode(words, {});
}

function externalCommand(words: string[], elements?: unknown[]): boolean {
  const wrapped = words[0] === "rtk";
  if (wrapped && (!elements || words[1] !== "proxy")) return false;
  if (
    wrapped &&
    elements &&
    (literal(object(elements[0])?.expression) !== "rtk" ||
      literal(object(elements[1])?.expression) !== "proxy")
  )
    return false;
  const command = wrapped ? words.slice(2) : words;
  if (["git", "magick", "uvx"].includes(command[0] ?? "")) return true;
  return (
    command[0] === "bunx" &&
    command[1] === "--no-install" &&
    ["biome", "tsc"].includes(command[2] ?? "")
  );
}

function runtimeBundleMetadataProbe(words: string[], elements: unknown[]): boolean {
  const approved = [
    ["just", "--version"],
    ["bash", "--version"],
    ["node", "--version"],
    ["node", "node_modules/@moonrepo/cli/moon.js", "--version"],
  ];
  return (
    !elements.some((element) => object(element)?.spread) &&
    approved.some(
      (argv) =>
        argv.length === words.length &&
        argv.every(
          (word, index) =>
            words[index] === word && literal(object(elements[index])?.expression) === word,
        ),
    )
  );
}

function ownRuntime(value: unknown): boolean {
  const node = object(value);
  return (
    node?.type === "MemberExpression" &&
    identifierKey(node.object) === "process:1" &&
    object(node.property)?.type === "Identifier" &&
    object(node.property)?.value === "execPath"
  );
}

function relativeChildCode(
  elements: unknown[],
  words: string[],
  bindings: Set<string>,
  staticBindings: ResolvedStaticBindings,
): string | undefined {
  if (!["bun", "node", "python", "python3", "bash", "sh"].includes(words[0] ?? ""))
    return undefined;
  const scriptIndex = words[0] === "node" && words[1] === "--experimental-strip-types" ? 2 : 1;
  const expression = object(elements[scriptIndex]);
  if (expression?.spread) return undefined;
  return (
    importDirectoryJoin(expression?.expression, bindings) ??
    staticBindings.importPaths.get(identifierKey(expression?.expression) ?? "")
  );
}

function externalDataCommand(words: string[], elements: unknown[]): boolean {
  const exact = (index: number, value: string): boolean =>
    literal(object(elements[index])?.expression) === value;
  if (elements.some((element) => object(element)?.spread)) return false;
  if (words.length === 4 && exact(0, "unzip") && exact(1, "-p")) return true;
  if (words.length === 4 && exact(0, "zip") && exact(1, "-q")) return true;
  return (
    words.length === 5 &&
    ["gh", "auth", "token", "--hostname", "github.com"].every((word, index) => exact(index, word))
  );
}

function gitFilesDataSpread(elements: unknown[]): boolean {
  return (
    elements.length === 4 &&
    literal(object(elements[0])?.expression) === "git" &&
    literal(object(elements[1])?.expression) === "ls-files" &&
    Boolean(object(elements[2])?.spread) &&
    literal(object(elements[3])?.expression) === "-z" &&
    [0, 1, 3].every((index) => !object(elements[index])?.spread)
  );
}

function literalChildSource(elements: unknown[], words: string[]): string | undefined {
  if (!["bun", "node", "python", "python3", "bash", "sh"].includes(words[0] ?? ""))
    return undefined;
  if (words[1] === "node_modules/playwright/cli.js") return undefined;
  const index = words[0] === "bun" && words[1] === "run" ? 2 : 1;
  if (elements.slice(0, index + 1).some((element) => object(element)?.spread)) return undefined;
  const child = words[index];
  return child && !child.startsWith("-") && isCode(child) ? child : undefined;
}

export {
  evalChildCode,
  externalCommand,
  externalDataCommand,
  gitFilesDataSpread,
  literalChildSource,
  ownRuntime,
  relativeChildCode,
  runtimeBundleMetadataProbe,
};
