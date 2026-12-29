import { object } from "./harness-graph-values";

interface MoonTask {
  deps: string[];
  leaf: string | undefined;
  options: Record<string, unknown>;
  command: string[];
}

export const RUNTIME_UNUSED_REGRESSION_TESTS = [
  "scripts/runtime-bundles/runtime-fragment-loader_test.ts",
  "scripts/runtime-bundles/runtime-bundle-definitions_test.ts",
  "scripts/runtime-bundles/runtime-unused-check_test.ts",
  "scripts/runtime-bundles/runtime-bundle-tool-fingerprint_test.ts",
  "scripts/runtime-bundles/runtime-unused-mathjax_test.ts",
  "scripts/runtime-bundles/runtime-unused-native-width-hash_test.ts",
  "scripts/runtime-bundles/runtime-unused-rust-classic_test.ts",
] as const;
export const RUNTIME_UNUSED_LEAF_IDS = [
  "runtime-unused-fragment-loader",
  "runtime-unused-bundle-definitions",
  "runtime-unused-check",
  "runtime-unused-tool-fingerprint",
  "runtime-unused-mathjax",
  "runtime-unused-native-width",
  "runtime-unused-rust-classic",
] as const;
export const RUNTIME_QUALITY_LEAVES = [
  ["runtime-quality-owned-source-inventory", "scripts/quality/owned-source-inventory_test.ts"],
  [
    "runtime-quality-owned-validation-contract",
    "scripts/quality/owned-validation-contract_test.ts",
  ],
] as const;
export const RUNTIME_UNUSED_VERIFY_RUN_RECIPE = "runtime-unused-script-verify-run";
export const RUNTIME_UNUSED_PRODUCER_RUN_RECIPE = "runtime-unused-script-producer-run";

export function runtimeUnusedLeafRunRecipe(id: string): string {
  if (
    !(RUNTIME_UNUSED_LEAF_IDS as readonly string[]).includes(id) &&
    !RUNTIME_QUALITY_LEAVES.some(([quality]) => quality === id)
  )
    throw new Error(`unknown runtime unused producer profile ${id}`);
  return RUNTIME_UNUSED_VERIFY_RUN_RECIPE;
}

export const RUNTIME_UNUSED_FINAL_VERIFY_COMMAND =
  "python3 scripts/release/runtime_script_cache_cli.py ensure-all --repo {{ quote(REPO_ROOT) }}";

export interface MoonSchedulerTask {
  deps: string[];
  leaf: string | null;
  options: Record<string, unknown>;
}

function moonDependencies(value: unknown, name: string, project: string): string[] {
  const deps = value ?? [];
  if (!Array.isArray(deps) || !deps.every((dep) => typeof dep === "string"))
    throw new Error(`non-required moon dependency ${name}`);
  const normalized = deps.map((dep: string) => dep.replace(new RegExp(`^(?:${project}|~):`), ""));
  if (normalized.some((dep) => dep.includes(":")))
    throw new Error(`external moon dependency ${name}`);
  return normalized;
}

function yamlRecord(source: string | undefined): Record<string, unknown> {
  const value = object(Bun.YAML.parse(source ?? ""));
  if (!value) throw new Error("missing/invalid moon YAML object");
  return value;
}

function moonTaskLeaf(task: Record<string, unknown>, name: string): string | undefined {
  if (task.command === "noop") return undefined;
  if (task.args !== undefined && (!Array.isArray(task.args) || task.args.length !== 0))
    throw new Error(`unsupported moon task arguments ${name}`);
  const command = task.command;
  if (
    !Array.isArray(command) ||
    (command.length !== 2 && command.length !== 3) ||
    command[0] !== "just" ||
    typeof command[1] !== "string" ||
    (command.length === 3 && typeof command[2] !== "string")
  )
    throw new Error(`unsupported moon task command ${name}`);
  return command[1];
}

export { type MoonTask, moonDependencies, moonTaskLeaf, yamlRecord };
