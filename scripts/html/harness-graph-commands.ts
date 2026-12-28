import path from "node:path";
import { sourceCode } from "./harness-graph-source";
import { playwrightTestRunnerFiles, shellWords } from "./harness-graph-tokens";
import { isCode } from "./harness-graph-values";

function commandAt(words: string[], index: number, scripts: Record<string, string>): string[] {
  const next = words[index + 1] ?? "";
  const argument = words[index + 2] ?? "";
  if (next === "-e") return sourceCode(argument).map((name) => `!child-import:${name}`);
  if (next === "run")
    return scripts[argument] ? commandCode(shellWords(scripts[argument]), {}) : [argument];
  if (next === "test")
    return words.slice(index + 2).filter((name) => isCode(name) || name.startsWith("scripts/html"));
  return next && !next.startsWith("-") ? [next] : [];
}

function commandCode(words: string[], scripts: Record<string, string>): string[] {
  // WHY: recipe抽出時のjust接頭辞は、検証済みPlaywright引数が続く場合だけ認識する。
  if (words[0] === "just") {
    const prefixedInputs = playwrightTestRunnerFiles(words.slice(1));
    if (prefixedInputs) return prefixedInputs;
  }
  const playwrightInputs = playwrightTestRunnerFiles(words);
  if (playwrightInputs) return playwrightInputs;
  return words
    .flatMap((word, index) =>
      ["bun", "node", "python", "python3", "bash", "sh"].includes(word)
        ? commandAt(words, index, scripts)
        : [],
    )
    .filter(
      (name) =>
        name.startsWith("!child-import:") ||
        isCode(name) ||
        name.startsWith("scripts/html") ||
        name.startsWith("tmp/") ||
        name.startsWith("./tmp/") ||
        path.isAbsolute(name),
    );
}

export { commandCode };
