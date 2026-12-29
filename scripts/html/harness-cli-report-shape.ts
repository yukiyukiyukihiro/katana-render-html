import { z } from "zod";
import { type runContract, sha256 } from "./harness-cli-schema";

const moonTimestamp = z.iso
  .datetime({ local: true })
  .regex(/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{1,9})?Z?$/);
const operation = z.looseObject({
  status: z.enum([
    "cached",
    "cached-from-remote",
    "failed",
    "invalid",
    "passed",
    "running",
    "skipped",
    "timed-out",
    "aborted",
  ]),
  meta: z.looseObject({ type: z.string(), hash: sha256.optional() }),
});
const taskAction = z.looseObject({
  status: z.enum(["passed", "cached"]),
  allowFailure: z.literal(false),
  expectFailure: z.literal(false),
  error: z.never().optional(),
  nodeIndex: z.number().int().nonnegative(),
  node: z.looseObject({
    action: z.literal("run-task"),
    params: z.looseObject({
      target: z.string(),
      args: z.array(z.string()).length(0),
      env: z.record(z.string(), z.string()).refine((env) => Object.keys(env).length === 0),
      interactive: z.literal(false),
      persistent: z.literal(false),
    }),
  }),
  startedAt: moonTimestamp,
  finishedAt: moonTimestamp,
  operations: z.array(operation).min(1),
});
const completedReport = z.looseObject({
  status: z.literal("completed"),
  context: z.looseObject({
    initialTargets: z.array(z.string()).length(1),
    primaryTargets: z.array(z.string()).length(1),
    affected: z.null(),
    passthroughArgs: z.array(z.string()).length(0),
    ignoredDependencies: z
      .record(z.string(), z.array(z.string()))
      .refine((deps) => Object.keys(deps).length === 0)
      .optional(),
    targetStates: z.record(
      z.string(),
      z.discriminatedUnion("state", [
        z.strictObject({ state: z.literal("passed"), hash: sha256 }),
        z.strictObject({ state: z.literal("passthrough") }),
      ]),
    ),
  }),
  actions: z.array(taskAction).min(1),
});
type MoonRunContract = z.infer<typeof runContract>;
type MoonTaskAction = z.infer<typeof taskAction>;

export { completedReport, type MoonRunContract, type MoonTaskAction, moonTimestamp };
