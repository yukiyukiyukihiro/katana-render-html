import { moonTasks } from "./harness-graph-moon-tasks";
import { type MoonSchedulerTask, type MoonTask, yamlRecord } from "./harness-graph-moon-types";
import { object } from "./harness-graph-values";
import { MOON_QUALITY_INPUTS } from "./moon-quality-inputs";

function validateRuntimeBundleCacheTask(
  config: Record<string, unknown>,
  task: Record<string, unknown>,
): void {
  validateRuntimeBundleTaskKeys(task);
  validateRuntimeBundleGlobalOptions(config);
  validateRuntimeBundleTaskOptions(task);
  validateRuntimeBundleCommand(task);
  validateRuntimeBundleInputs(task);
  validateRuntimeBundleFingerprint(task);
}

function validateRuntimeBundleTaskKeys(task: Record<string, unknown>): void {
  const allowedTaskKeys = new Set(["command", "deps", "inputs", "outputs", "checks", "options"]);
  if (Object.keys(task).some((key) => !allowedTaskKeys.has(key)))
    throw new Error("runtime bundle cache task contains an unknown setting");
}

function validateRuntimeBundleGlobalOptions(config: Record<string, unknown>): void {
  const defaults = object(config.taskOptions);
  if (defaults?.cache !== false || defaults?.runInCI !== "always" || defaults?.shell !== false)
    throw new Error("runtime bundle cache requires strict global task options");
}

function validateRuntimeBundleTaskOptions(task: Record<string, unknown>): void {
  const options = object(task.options);
  if (!options || Object.keys(options).sort().join("\0") !== "cache" || options.cache !== true)
    throw new Error("runtime bundle cache task options changed");
}

function validateRuntimeBundleCommand(task: Record<string, unknown>): void {
  if (
    !Array.isArray(task.command) ||
    task.command.length !== 2 ||
    task.command[0] !== "just" ||
    task.command[1] !== "runtime-bundle-check" ||
    (task.deps !== undefined && (!Array.isArray(task.deps) || task.deps.length !== 0))
  )
    throw new Error("runtime bundle cache command or dependencies changed");
}

function validateRuntimeBundleInputs(task: Record<string, unknown>): void {
  const expectedInputs = MOON_QUALITY_INPUTS;
  if (!Array.isArray(task.inputs) || task.inputs.join("\0") !== expectedInputs.join("\0"))
    throw new Error("runtime bundle cache inputs changed");
  if (task.outputs !== undefined && (!Array.isArray(task.outputs) || task.outputs.length !== 0))
    throw new Error("runtime bundle cache outputs must remain empty");
}

function validateRuntimeBundleFingerprint(task: Record<string, unknown>): void {
  const checks = task.checks;
  if (
    !Array.isArray(checks) ||
    checks.length !== 1 ||
    !object(checks[0]) ||
    Object.keys(object(checks[0]) ?? {})
      .sort()
      .join("\0") !== "check\0hash\0script" ||
    object(checks[0])?.check !== "fingerprint" ||
    object(checks[0])?.script !==
      "bun scripts/runtime-bundles/runtime-bundle-tool-fingerprint.ts" ||
    object(checks[0])?.hash !== "stdout"
  )
    throw new Error("runtime bundle cache fingerprint check changed");
}

function moonClosureFromDependencies(
  name: string,
  dependencies: (name: string) => string[] | undefined,
  stack: string[] = [],
): Set<string> {
  if (stack.includes(name)) throw new Error(`moon dependency cycle ${name}`);
  const taskDependencies = dependencies(name);
  if (!taskDependencies) throw new Error(`missing moon task ${name}`);
  return new Set([
    name,
    ...taskDependencies.flatMap((dep) => [
      ...moonClosureFromDependencies(dep, dependencies, [...stack, name]),
    ]),
  ]);
}

function moonClosure(
  name: string,
  tasks: Map<string, MoonTask>,
  stack: string[] = [],
): Set<string> {
  return moonClosureFromDependencies(name, (taskName) => tasks.get(taskName)?.deps, stack);
}

export function moonProjectionClosure(
  name: string,
  tasks: Record<string, MoonSchedulerTask>,
): Set<string> {
  return moonClosureFromDependencies(name, (taskName) => tasks[taskName]?.deps);
}

// 実rootとreview済みownerの一致に、既存Moon parserの同じ解釈を使う。
export function moonStaticTaskProjection(
  source: string,
  project: string,
  entry: string,
): Record<string, MoonSchedulerTask> {
  const tasks = moonTasks(yamlRecord(source), project);
  return Object.fromEntries(
    [...moonClosure(entry, tasks)].sort().map((name) => {
      const task = tasks.get(name);
      if (!task) throw new Error(`missing moon task ${name}`);
      return [
        name,
        { deps: [...new Set(task.deps)].sort(), leaf: task.leaf ?? null, options: task.options },
      ];
    }),
  );
}

export { moonClosure, validateRuntimeBundleCacheTask, validateRuntimeBundleTaskKeys };
