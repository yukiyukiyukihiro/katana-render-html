import { justRecipes } from "./harness-graph-dependencies";
import { shellWords } from "./harness-graph-tokens";

export const CLASSIC_FACTS_TEST = "scripts/runtime-bundles/runtime-unused-rust-classic_test.ts";

export function normalizeClassicFactsTestCommands(lines: string[]): string[] | undefined {
  const testPath = `./${CLASSIC_FACTS_TEST}`;
  const matches = lines.flatMap((line, index) =>
    shellWords(line).includes(testPath) ? [index] : [],
  );
  if (matches.length === 0) return [...lines];
  if (matches.length !== 1) return undefined;
  const index = matches[0];
  if (index === undefined) return undefined;
  const line = lines[index];
  if (!line) return undefined;
  const words = shellWords(line);
  if (
    words[0] !== "bun" ||
    words[1] !== "test" ||
    words[2] !== "--path-ignore-patterns" ||
    words[3] !== "tmp/**" ||
    words[4] !== "./scripts/runtime-bundles/runtime-fragment-loader_test.ts" ||
    words.at(-1) !== testPath ||
    words.at(-2) !== "./scripts/runtime-bundles/runtime-unused-native-width-hash_test.ts" ||
    words.filter((word) => word === testPath).length !== 1 ||
    line.split(testPath).length !== 2
  )
    return undefined;
  const normalized = [...lines];
  normalized[index] = line.replace(` ${testPath}`, "");
  return normalized[index] === line ? undefined : normalized;
}

export const FACTS_CARGO_GUARD_SOURCE = "scripts/build/cargo_capacity_guard.py";
const FACTS_JUST_DEFINITIONS = [
  'set shell := ["bash", "-uc"]',
  "REPO_ROOT := justfile_directory()",
  'RTK := env_var_or_default("RTK", `command -v rtk 2> /dev/null || true`)',
  'RTK_PROXY_CMD := if RTK == "" { "" } else { RTK + " proxy " }',
  'export CARGO := env_var_or_default("CARGO", RTK_PROXY_CMD + "cargo")',
  'CARGO_BUILD := "python3 " + quote(REPO_ROOT + "/scripts/build/cargo_capacity_guard.py") + " --retain-build-profile debug -- " + CARGO',
] as const;
const FACTS_BUILD_COMMAND =
  '@CARGO_TARGET_DIR={{quote(root + "/target")}} {{CARGO_BUILD}} build --locked -p kdr-linter --bin mathjax_consumer_facts';
const FACTS_RECIPE_MODES = {
  "native-width-hash-facts": "native-width",
  "native-width-classic-facts": "native-width-classic",
  "mermaid-classic-script-facts": "classic",
  "mathjax-consumer-facts": "mathjax",
} as const;

export function guardedFactsRecipeVerified(
  source: string,
  recipe: keyof typeof FACTS_RECIPE_MODES,
): boolean {
  const lines = source.split(/\r?\n/u);
  const settings = lines.filter((line) => /^\s*set\s+shell(?:\s|:|=)/u.test(line));
  if (settings.length !== 1 || settings[0] !== FACTS_JUST_DEFINITIONS[0]) return false;
  const names = ["REPO_ROOT", "RTK", "RTK_PROXY_CMD", "CARGO", "CARGO_BUILD"] as const;
  for (const [index, name] of names.entries()) {
    const definitions = lines.filter((line) =>
      new RegExp(`^(?:export\\s+)?${name}\\b`, "u").test(line),
    );
    if (definitions.length !== 1 || definitions[0] !== FACTS_JUST_DEFINITIONS[index + 1])
      return false;
  }
  const headers = lines.filter(
    (line) => line.startsWith(`${recipe} `) || line.startsWith(`${recipe}:`),
  );
  const commands = (justRecipes(source).get(recipe) ?? "")
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean);
  const mode = FACTS_RECIPE_MODES[recipe];
  const host = justRecipes(source);
  const hostCommands = (host.get("rust-facts-host-build") ?? "")
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean);
  const metadataCommands = (host.get("rust-facts-host-metadata") ?? "")
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean);
  const hostHeaders = lines.filter((line) =>
    /^rust-facts-host-(?:build|metadata)(?: |:)/u.test(line),
  );
  return (
    headers.length === 1 &&
    headers[0] ===
      `${recipe} root=REPO_ROOT${recipe === "mathjax-consumer-facts" ? "" : " source_root=REPO_ROOT"}:` &&
    hostHeaders.length === 2 &&
    hostHeaders.includes("rust-facts-host-build root=REPO_ROOT:") &&
    hostHeaders.includes("rust-facts-host-metadata root=REPO_ROOT:") &&
    hostCommands.length === 1 &&
    hostCommands[0] === FACTS_BUILD_COMMAND &&
    metadataCommands.length === 1 &&
    metadataCommands[0] ===
      '@CARGO_TARGET_DIR={{quote(root + "/target")}} {{CARGO}} metadata --locked --format-version 1' &&
    commands.length === 1 &&
    commands[0] ===
      `@CARGO_TARGET_DIR={{quote(root + "/target")}} bun {{quote(root + "/scripts/runtime-bundles/runtime-rust-facts-host.ts")}} run {{quote(root)}} ${mode} ${recipe === "mathjax-consumer-facts" ? "{{quote(root)}}" : "{{quote(source_root)}}"} {{quote(root + "/tmp/quality/rust-facts-host/current/receipt.json")}}`
  );
}
