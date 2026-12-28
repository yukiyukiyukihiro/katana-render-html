import { moonHeavyLeaf, moonHostEvidenceOrder, moonStaticLeaf } from "./harness-graph-moon-order";
import {
  type MoonTask,
  RUNTIME_QUALITY_LEAVES,
  RUNTIME_UNUSED_LEAF_IDS,
  RUNTIME_UNUSED_REGRESSION_TESTS,
  RUNTIME_UNUSED_VERIFY_RUN_RECIPE,
  runtimeUnusedLeafRunRecipe,
} from "./harness-graph-moon-types";
import type { ContractPolicy } from "./harness-graph-policy";
import { moonClosure } from "./harness-graph-runtime-tasks";

function moonRuntimeQualityProfilesVerified(
  tasks: Map<string, MoonTask>,
  recipes: Map<string, string>,
  errors: string[],
): void {
  for (const [id, test] of RUNTIME_QUALITY_LEAVES) {
    const task = tasks.get(`${id}-producer`);
    if (
      task?.deps.join("\0") !== "runtime-classic-generation-evidence" ||
      task.command.join("\0") !== `just\0${RUNTIME_UNUSED_VERIFY_RUN_RECIPE}\0${id}` ||
      recipes.get(`${id}-run`)?.trim() !== `bun test --path-ignore-patterns 'tmp/**' ./${test}`
    )
      errors.push(`runtime quality profile differs: ${id}`);
  }
  const expected = [
    ...RUNTIME_QUALITY_LEAVES.map(([id]) => `just ${RUNTIME_UNUSED_VERIFY_RUN_RECIPE} ${id}`),
    "bun scripts/runtime-bundles/runtime-unused-check.ts --gate",
  ].join("\n");
  const aggregate = recipes
    .get("runtime-asset-script-aggregate-run")
    ?.trim()
    .split("\n")
    .map((line) => line.trim())
    .join("\n");
  if (aggregate !== expected) errors.push("runtime quality aggregate verification differs");
}

function moonRuntimeUnusedProfileVerified(
  id: string,
  index: number,
  tasks: Map<string, MoonTask>,
  recipes: Map<string, string>,
  errors: string[],
): void {
  const test = RUNTIME_UNUSED_REGRESSION_TESTS[index];
  const producer = tasks.get(`${id}-producer`);
  const previous =
    index === 0
      ? "runtime-classic-generation-evidence"
      : `${RUNTIME_UNUSED_LEAF_IDS[index - 1]}-producer`;
  if (!producer || !test || !previous) {
    errors.push(`runtime unused profile missing: ${id}`);
    return;
  }
  if (producer.deps.join("\0") !== previous)
    errors.push(`runtime unused producer dependency differs: ${id}`);
  if (producer.command.join("\0") !== `just\0${runtimeUnusedLeafRunRecipe(id)}\0${id}`)
    errors.push(`runtime unused producer command differs: ${id}`);
  if (recipes.get(`${id}-run`)?.trim() !== `bun test --path-ignore-patterns 'tmp/**' ./${test}`)
    errors.push(`runtime unused leaf recipe differs: ${id}`);
}

export function biomeBootstrapDispatchVerified(recipes: ReadonlyMap<string, string>): boolean {
  return (
    recipes.get("biome")?.trim() === "bun run moon exec krr:biome" &&
    recipes
      .get("biome-run")
      ?.trim()
      .split("\n")
      .map((line) => line.trim())
      .join("\n") ===
      'bun scripts/runtime-bundles/runtime-rust-facts-host.ts verify {{quote(REPO_ROOT)}} {{quote(REPO_ROOT + "/tmp/quality/rust-facts-host/current/receipt.json")}}\nbun scripts/runtime-bundles/runtime-unused-check.ts --gate'
  );
}

function moonBarrier(
  policy: NonNullable<ContractPolicy["moon"]>,
  tasks: Map<string, MoonTask>,
  errors: string[],
  rust: ContractPolicy["rust"],
): Set<string> {
  const reachable = moonClosure(policy.entry, tasks);
  const staticTasks = moonClosure(policy.barrier, tasks);
  for (const name of policy.requiredStatic) {
    if (!staticTasks.has(name) || tasks.get(name)?.leaf !== moonStaticLeaf(name, policy))
      errors.push(`moon static leaf missing: ${name}`);
  }
  for (const name of policy.requiredHeavy) {
    const task = tasks.get(name);
    if (!reachable.has(name) || !moonHeavyTaskIsValid(name, task))
      errors.push(`moon heavy leaf missing: ${name}`);
    else if (!moonClosure(name, tasks).has(policy.barrier))
      errors.push(`moon static barrier bypass: ${name}`);
  }
  moonHostEvidenceOrder(policy, tasks, errors);
  // staticへの合流だけでは、共有Cargo出力を使うlintの先行開始を防げない。
  if (
    rust &&
    policy.ciEntry &&
    (policy.ciEntry === rust.lintRecipe || !moonClosure(rust.lintRecipe, tasks).has(policy.ciEntry))
  )
    errors.push(`moon cheap static barrier bypass: ${rust.lintRecipe}`);
  return reachable;
}

function moonHeavyTaskIsValid(name: string, task: MoonTask | undefined): boolean {
  return name === "runtime-asset-script-test"
    ? task?.leaf === "runtime-asset-script-aggregate-run"
    : task?.leaf === moonHeavyLeaf(name);
}

function moonCommand(words: string[], target: string): boolean {
  const start = words[0] === "moon" ? 1 : words.slice(0, 3).join(" ") === "bun run moon" ? 3 : -1;
  if (start < 0) return false;
  const args = words.slice(start);
  if (args[0] === "--concurrency") args.splice(0, 2);
  return (
    args.join("\0") === ["exec", target, "--on-failure", "continue", "--no-actions"].join("\0")
  );
}

export {
  moonBarrier,
  moonCommand,
  moonRuntimeQualityProfilesVerified,
  moonRuntimeUnusedProfileVerified,
};
