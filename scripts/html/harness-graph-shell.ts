import { commandCode } from "./harness-graph-commands";
import { externalCommand } from "./harness-graph-external-command";
import { playwrightTestRunnerFiles, SHELL_WORD_PATTERN, shellWords } from "./harness-graph-tokens";

function externalShellControls(command: string): boolean {
  // 既存tokenizerが引用dataとして読む部分だけ除き、外部tool後の未追跡実行を拒否する。
  const unquoted = command.replace(SHELL_WORD_PATTERN, (word) => {
    if (word.startsWith("'")) return "";
    if (word.startsWith('"') && !/[$`]/.test(word)) return "";
    return word;
  });
  return /[;|&<>\r\n$`]/.test(unquoted);
}

function shellChildCode(command: string | undefined): string[] {
  if (command === undefined) return ["!unresolved-executable"];
  const words = shellWords(command);
  if (externalCommand(words))
    return externalShellControls(command) ? ["!unresolved-executable"] : [];
  if (!["bun", "node", "python", "python3", "bash", "sh"].includes(words[0] ?? ""))
    return ["!unresolved-executable"];
  return commandCode(words, {}).map((name) => `!execute:${name}`);
}

function playwrightTestRunnerInputs(words: string[]): string[] | undefined {
  return playwrightTestRunnerFiles(words)?.map((file) => `!execute-local:${file}`);
}

function macosBrowserRecipeInput(justfile: string, body: string): string | undefined {
  const declaration =
    'MACOS_BROWSER_CONTRACT_RUN := if os() == "macos" { "node node_modules/playwright/cli.js test --config scripts/html/playwright.macos.config.ts" } else { "true" }';
  const assignments = justfile
    .split("\n")
    .filter((line) => /^\s*(?:export\s+)?MACOS_BROWSER_CONTRACT_RUN\s*:?=/.test(line));
  if (
    assignments.length !== 1 ||
    assignments[0] !== declaration ||
    body.trim() !== "{{MACOS_BROWSER_CONTRACT_RUN}}"
  ) {
    return undefined;
  }
  return "scripts/html/playwright.macos.config.ts";
}

export { macosBrowserRecipeInput, playwrightTestRunnerInputs, shellChildCode };
