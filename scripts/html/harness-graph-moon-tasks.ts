import {
  type MoonTask,
  moonDependencies,
  moonTaskLeaf,
  RUNTIME_QUALITY_LEAVES,
  RUNTIME_UNUSED_LEAF_IDS,
  runtimeUnusedLeafRunRecipe,
} from "./harness-graph-moon-types";
import {
  validateRuntimeBundleCacheTask,
  validateRuntimeBundleTaskKeys,
} from "./harness-graph-runtime-tasks";
import { object } from "./harness-graph-values";
import {
  nativeCoverageCacheTask,
  validateNativeCoverageCacheTask,
} from "./native-coverage-cache-contract";

function validateRuntimeUnusedScriptProducerTask(
  config: Record<string, unknown>,
  name: string,
  task: Record<string, unknown>,
): void {
  validateRuntimeBundleTaskKeys(task);
  const options = object(task.options);
  if (options?.cache !== "local") throw new Error("runtime unused producer cache differs");
  const id = name.endsWith("-producer") ? name.slice(0, -"-producer".length) : "";
  if (
    !(RUNTIME_UNUSED_LEAF_IDS as readonly string[]).includes(id) &&
    !RUNTIME_QUALITY_LEAVES.some(([quality]) => quality === id)
  )
    throw new Error(`unknown runtime unused producer profile ${name}`);
  if (
    !Array.isArray(task.command) ||
    task.command.length !== 3 ||
    task.command[0] !== "just" ||
    task.command[1] !== runtimeUnusedLeafRunRecipe(id) ||
    task.command[2] !== id
  )
    throw new Error(`runtime unused producer command differs: ${id}`);
  const qualityInputs = object(config.tasks)?.["fmt-check"];
  const expectedInputs = object(qualityInputs)?.inputs;
  if (JSON.stringify(task.inputs) !== JSON.stringify(expectedInputs))
    throw new Error("runtime unused producer inputs differ");
  if (
    JSON.stringify(task.outputs) !==
    JSON.stringify([
      `tmp/quality/runtime-script-results/${id}.json`,
      `tmp/quality/runtime-script-results/${id}-current-group-001.xml`,
    ])
  )
    throw new Error("runtime unused producer outputs differ");
  if (
    JSON.stringify(task.checks) !==
    JSON.stringify([
      {
        check: "fingerprint",
        script: `just runtime-unused-script-cache-key ${id}`,
        hash: "stdout",
      },
    ])
  )
    throw new Error("runtime unused producer fingerprint differs");
}

function moonTaskOptionsValid(
  name: string,
  options: Record<string, unknown>,
  nativeCache: boolean,
): boolean {
  return (
    options.allowFailure === false &&
    options.expectFailure === false &&
    options.runInCI === "always" &&
    options.shell === false &&
    (options.cache === false ||
      nativeCache ||
      (name === "runtime-bundle-check" && options.cache === true) ||
      ([...RUNTIME_UNUSED_LEAF_IDS, ...RUNTIME_QUALITY_LEAVES.map(([id]) => id)].some(
        (id) => name === `${id}-producer`,
      ) &&
        options.cache === "local"))
  );
}

function moonTasks(config: Record<string, unknown>, project: string): Map<string, MoonTask> {
  const tasks = object(config.tasks);
  const defaults = object(config.taskOptions) ?? {};
  if (!tasks) throw new Error("moon tasks missing");
  return new Map(
    Object.entries(tasks).map(([name, value]) => {
      const task = object(value);
      if (!task) throw new Error(`invalid moon task ${name}`);
      if (task.options !== undefined && !object(task.options))
        throw new Error(`invalid moon task options ${name}`);
      const options: Record<string, unknown> = {
        allowFailure: false,
        expectFailure: false,
        ...defaults,
        ...object(task.options),
      };
      const nativeCache = nativeCoverageCacheTask(name, task);
      if (nativeCache) validateNativeCoverageCacheTask(config, name, task);
      if (name.endsWith("-producer")) validateRuntimeUnusedScriptProducerTask(config, name, task);
      if (!moonTaskOptionsValid(name, options, nativeCache))
        throw new Error(`unsafe moon task options ${name}`);
      if (name === "runtime-bundle-check") validateRuntimeBundleCacheTask(config, task);
      const normalized = moonDependencies(task.deps, name, project);
      const command = Array.isArray(task.command)
        ? task.command.filter((value): value is string => typeof value === "string")
        : [];
      return [name, { deps: normalized, leaf: moonTaskLeaf(task, name), options, command }];
    }),
  );
}

export { moonTasks };
