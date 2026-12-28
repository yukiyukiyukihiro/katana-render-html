import { z } from "zod";
import {
  validateNativeCachedProducers,
  validateReportDependencyOrder,
  validateReportTargetSet,
  validateRuntimeBundleCacheManifest,
} from "./harness-cli-cached-artifacts";
import { nativeCoverageProducerForTarget } from "./harness-cli-native-coverage";
import {
  completedReport,
  type MoonRunContract,
  type MoonTaskAction,
} from "./harness-cli-report-shape";
import { timestampNs } from "./harness-cli-repository";
import { runtimeBundleCacheActionAuthorized } from "./harness-cli-run-contract";
import type { moonTask } from "./harness-cli-schema";

function validateTaskAction(
  action: MoonTaskAction,
  task: z.infer<typeof moonTask>,
  targetHash: string,
  allowCached: boolean,
  startedNs: bigint,
  finishedNs: bigint,
): void {
  const started = timestampNs(action.startedAt);
  const finished = timestampNs(action.finishedAt);
  if (started < startedNs || finished < started || finished > finishedNs)
    throw new Error(`Moon task time is outside its invocation: ${action.node.params.target}`);
  const processKinds = [
    "no-operation",
    "output-hydration",
    "process-execution",
    "sync-operation",
    "task-execution",
  ];
  const final = [...action.operations].reverse().find((op) => processKinds.includes(op.meta.type));
  if (action.status === "cached") {
    validateCachedTaskAction(action, task, targetHash, allowCached, final);
    return;
  }
  if (final?.status !== "passed") throw new Error("Moon final task operation did not pass");
  const terminalMeta =
    task.leaf === null
      ? z.looseObject({ type: z.literal("no-operation") })
      : z.looseObject({ type: z.literal("task-execution"), exitCode: z.literal(0) });
  terminalMeta.parse(final.meta);
}

function validateCachedTaskAction(
  action: MoonTaskAction,
  task: z.infer<typeof moonTask>,
  targetHash: string,
  allowCached: boolean,
  final: MoonTaskAction["operations"][number] | undefined,
): void {
  if (
    !allowCached ||
    (task.options.cache !== true && task.options.cache !== "local") ||
    final?.status !== "cached"
  )
    throw new Error("cached Moon action is not authorized by the selected leaf contract");
  if (
    action.operations.some(
      (operation) => operation.status !== "passed" && operation.status !== "cached",
    )
  )
    throw new Error("cached Moon action contains a failed or skipped operation");
  if (final.meta.type !== "output-hydration" && final.meta.type !== "task-execution")
    throw new Error("unknown cached Moon terminal operation");
  const hashes = action.operations
    .filter((operation) => operation.meta.type === "hash-generation")
    .map((operation) => operation.meta.hash);
  if (hashes.length !== 1 || hashes[0] !== targetHash)
    throw new Error("cached Moon action hash differs from the current target state");
}

function validateCompletedReport(
  raw: unknown,
  contract: MoonRunContract,
  root: string,
  startedNs: bigint,
  finishedNs: bigint,
): void {
  const report = completedReport.parse(raw);
  const targets = Object.keys(contract.tasks)
    .map((name) => `krr:${name}`)
    .sort();
  const selected = `krr:${contract.entry}`;
  validateReportTargetSet(report, targets, selected);
  const actions = validateReportActions(report, contract, root, targets, startedNs, finishedNs);
  validateReportDependencyOrder(contract.tasks, actions);
}

function validateReportActions(
  report: z.infer<typeof completedReport>,
  contract: MoonRunContract,
  root: string,
  targets: string[],
  startedNs: bigint,
  finishedNs: bigint,
): Map<string, MoonTaskAction> {
  const actions = new Map<string, MoonTaskAction>();
  const indices = new Set<number>();
  const nativeCachedProducers = new Set<"root" | "performance">();
  for (const action of report.actions) {
    const target = action.node.params.target;
    const task = contract.tasks[target.replace(/^krr:/, "")];
    if (!targets.includes(target) || !task || actions.has(target) || indices.has(action.nodeIndex))
      throw new Error(`unknown or duplicate Moon task action: ${target}`);
    const targetState = report.context.targetStates[target];
    if (targetState?.state !== "passed") throw new Error(`Moon target did not pass: ${target}`);
    const nativeProducer = validateOneReportAction(
      action,
      task,
      target,
      contract,
      root,
      targetState.hash,
      startedNs,
      finishedNs,
    );
    if (action.status === "cached" && nativeProducer) nativeCachedProducers.add(nativeProducer);
    actions.set(target, action);
    indices.add(action.nodeIndex);
  }
  if ([...actions.keys()].sort().join("\0") !== targets.join("\0"))
    throw new Error("Moon task actions differ from the coverage closure");
  validateNativeCachedProducers(root, actions, nativeCachedProducers);
  return actions;
}

function validateOneReportAction(
  action: MoonTaskAction,
  task: MoonRunContract["tasks"][string],
  target: string,
  contract: MoonRunContract,
  root: string,
  targetHash: string,
  startedNs: bigint,
  finishedNs: bigint,
): "root" | "performance" | undefined {
  const nativeProducer = nativeCoverageProducerForTarget(contract, target);
  const allowCached =
    runtimeBundleCacheActionAuthorized(contract, target) || nativeProducer !== undefined;
  validateTaskAction(action, task, targetHash, allowCached, startedNs, finishedNs);
  if (action.status === "cached" && runtimeBundleCacheActionAuthorized(contract, target))
    validateRuntimeBundleCacheManifest(root, targetHash);
  return action.status === "cached" ? nativeProducer : undefined;
}

export { validateCompletedReport };
