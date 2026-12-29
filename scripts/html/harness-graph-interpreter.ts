import { commandCode } from "./harness-graph-commands";
import {
  evalChildCode,
  externalCommand,
  externalDataCommand,
  gitFilesDataSpread,
  literalChildSource,
  ownRuntime,
  relativeChildCode,
  runtimeBundleMetadataProbe,
} from "./harness-graph-external-command";
import { playwrightTestRunnerInputs, shellChildCode } from "./harness-graph-shell";
import { literal, object, type ResolvedStaticBindings, staticString } from "./harness-graph-values";

function interpreterArrayChildCode(
  elements: unknown[],
  words: string[],
  bindings: Set<string>,
  staticBindings: ResolvedStaticBindings,
): string[] {
  if (ownRuntime(object(elements[0])?.expression)) words[0] = "bun";
  if (!words[0] || object(elements[0])?.spread) return ["!unresolved-executable"];
  if (runtimeBundleMetadataProbe(words, elements)) return [];
  if (words[0] === "node" && /^node_modules\/.+\/moon\.js$/u.test(words[1] ?? ""))
    return ["!unresolved-executable"];
  const relative = relativeChildCode(elements, words, bindings, staticBindings);
  if (relative) return [`!execute-local:${relative}`];
  const child = literalChildSource(elements, words);
  if (child) return [`!execute:${child}`];
  if (gitFilesDataSpread(elements) || externalDataCommand(words, elements)) return [];
  if (elements.some((element) => object(element)?.spread)) return ["!unresolved-executable"];
  if (externalCommand(words, elements)) return [];
  return interpreterChildCode(elements, words);
}

function interpreterChildCode(elements: unknown[], words: string[]): string[] {
  if (!["bun", "node", "python", "python3", "bash", "sh"].includes(words[0] ?? ""))
    return ["!unresolved-executable"];
  if (words.length === 2 && words[0] === "node" && words[1] === "--version") return [];
  if (words[1] === "-e") return evalChildCode(elements, words);
  if (!words[1]) return ["!unresolved-executable"];
  const playwrightInputs = playwrightTestRunnerInputs(words);
  if (playwrightInputs) return playwrightInputs;
  if (words[1] === "node_modules/playwright/cli.js") return ["!unresolved-executable"];
  if (["run", "test"].includes(words[1]) && !words[2]) return ["!unresolved-executable"];
  if (words[1].startsWith("-")) return ["!unresolved-executable"];
  if (!["run", "test"].includes(words[1])) return [`!execute:${words[1]}`];
  const childNames = commandCode(words, {});
  return childNames.map((name) => `!execute:${name}`);
}

function execFileCode(
  args: unknown[],
  bindings: Set<string>,
  staticBindings: ResolvedStaticBindings,
): string[] {
  const first = object(args[0])?.expression;
  const executable = ownRuntime(first) ? { type: "StringLiteral", value: "bun" } : first;
  if (literal(executable) === undefined) return ["!unresolved-executable"];
  const argumentsArray = object(object(args[1])?.expression);
  if (argumentsArray?.type !== "ArrayExpression") {
    return ["bun", "node", "python", "python3", "bash", "sh"].includes(literal(executable) ?? "")
      ? ["!unresolved-executable"]
      : ["git", "magick", "uvx"].includes(literal(executable) ?? "")
        ? []
        : ["!unresolved-executable"];
  }
  const elements = Array.isArray(argumentsArray.elements) ? argumentsArray.elements : [];
  return childCode(
    { type: "ArrayExpression", elements: [{ expression: executable }, ...elements] },
    bindings,
    staticBindings,
  );
}

function justCommandChildCode(
  elements: unknown[],
  words: string[],
  bindings: Set<string>,
  staticBindings: ResolvedStaticBindings,
): string[] | undefined {
  if (words[0] !== "just" || words[1] !== "--command") return undefined;
  if (
    elements.some((element) => object(element)?.spread) ||
    literal(object(elements[0])?.expression) !== "just" ||
    literal(object(elements[1])?.expression) !== "--command"
  )
    return ["!unresolved-executable"];
  // Justの環境適用後も、実行されるinterpreterとsourceを通常の規則で追う。
  return childCode(
    { type: "ArrayExpression", elements: elements.slice(2) },
    bindings,
    staticBindings,
  );
}

function childCode(
  first: unknown,
  bindings: Set<string>,
  staticBindings: ResolvedStaticBindings,
): string[] {
  const array = object(first);
  if (array?.type !== "ArrayExpression") {
    return shellChildCode(literal(first));
  }
  const elements = Array.isArray(array.elements) ? array.elements : [];
  const words = elements.map(
    (element) => staticString(object(element)?.expression, staticBindings.strings) ?? "",
  );
  const justCommand = justCommandChildCode(elements, words, bindings, staticBindings);
  if (justCommand) return justCommand;
  return interpreterArrayChildCode(elements, words, bindings, staticBindings);
}

export { childCode, execFileCode };
