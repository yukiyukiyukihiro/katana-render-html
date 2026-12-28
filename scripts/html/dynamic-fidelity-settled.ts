import { readExpectedAsyncState } from "./dynamic-fidelity-expected-state";
import {
  assertDeliveredTransition,
  requireJsonArray,
  requireJsonRecord,
} from "./dynamic-fidelity-pointer";
import { assertOnlyKeys, stableJson } from "./dynamic-fidelity-values";
import type { JsonValue } from "./dynamic-state";

export function assertMutationDeliveryEvidence(
  evidence: Record<string, JsonValue>,
  state: Record<string, JsonValue>,
  expectedObserverLog: JsonValue | undefined,
  reportState: JsonValue | undefined,
): void {
  if (evidence.delivery === "mutation-observer") {
    assertDeliveredTransition(evidence, state, "mutation-observer");
    return;
  }
  assertSettledOperationEvidence(
    evidence,
    state,
    expectedObserverLog,
    reportState,
    "session-load-settled-observer-state",
    "Mutation",
  );
}

export function assertSettledOperationEvidence(
  evidence: Record<string, JsonValue>,
  state: Record<string, JsonValue>,
  expectedState: JsonValue | undefined,
  reportState: JsonValue | undefined,
  stepKind: string,
  operationName: string,
): void {
  if (evidence.delivery !== "session-load-settled")
    throw new Error(`${operationName} delivery lacks an observed fresh-load settlement`);
  if (expectedState === undefined || reportState === undefined)
    throw new Error(`${operationName} delivery is missing its fixture and report state bindings`);
  assertOnlyKeys(
    evidence,
    [
      "schema",
      "kind",
      "status",
      "sourceSha256Before",
      "sourceSha256After",
      "preFrame",
      "postFrame",
      "target",
      "state",
      "steps",
      "delivery",
      "status",
    ],
    "settled operation evidence",
  );
  if (evidence.status !== "observed")
    throw new Error(`${operationName} settled operation evidence is not observed`);
  assertOnlyKeys(state, ["before", "after"], "settled operation state");
  const steps = requireJsonArray(evidence.steps, "settled operation steps");
  if (steps.length !== 1) throw new Error("Fresh-load settled evidence needs one producer step");
  const step = requireJsonRecord(steps[0], "settled operation step");
  assertOnlyKeys(step, ["kind", "stateBefore", "stateAfter"], "settled producer step");
  if (step.kind !== stepKind)
    throw new Error(`${operationName} evidence has the wrong fresh-load producer step`);
  const expected = stableJson(expectedState);
  for (const [name, value] of [
    ["operation state before", state.before],
    ["operation state after", state.after],
    ["producer state before", step.stateBefore],
    ["producer state after", step.stateAfter],
    ["raw report state", reportState],
  ] as const) {
    if (value === undefined || stableJson(value) !== expected)
      throw new Error(`Settled ${operationName.toLowerCase()} ${name} differs from fixture state`);
  }
}

export function assertAsyncTimerEvidence(
  evidence: Record<string, JsonValue>,
  state: Record<string, JsonValue>,
  reportState: JsonValue | undefined,
  sourceSha256: string | undefined,
): void {
  if (evidence.delivery === "timer-and-microtask") {
    assertDeliveredTransition(evidence, state, "timer-and-microtask");
    return;
  }
  if (evidence.delivery !== "session-load-settled") {
    throw new Error("Timer operation lacks an observed delivery or startup settlement");
  }
  assertOnlyKeys(
    evidence,
    [
      "schema",
      "kind",
      "status",
      "sourceSha256Before",
      "sourceSha256After",
      "preFrame",
      "postFrame",
      "target",
      "state",
      "steps",
      "delivery",
    ],
    "async settled operation evidence",
  );
  if (evidence.status !== "observed")
    throw new Error("Async startup settlement evidence is not observed");
  assertOnlyKeys(state, ["before", "after"], "async settled operation state");
  const steps = requireJsonArray(evidence.steps, "async settled operation steps");
  if (steps.length !== 1) throw new Error("Async startup settlement needs one host advance step");
  const step = requireJsonRecord(steps[0], "async host advance step");
  assertOnlyKeys(
    step,
    [
      "kind",
      "elapsedMs",
      "timerRan",
      "microtaskCheckpoint",
      "stateBefore",
      "stateAfter",
      "fixtureStateVerified",
    ],
    "async host advance step",
  );
  if (
    step.kind !== "host-time-advance" ||
    step.elapsedMs !== 0 ||
    step.timerRan !== false ||
    step.microtaskCheckpoint !== "runtime-advance-timers" ||
    step.fixtureStateVerified !== true
  )
    throw new Error("Async startup settlement lacks the exact verified host advance");
  const expected = stableJson(readExpectedAsyncState(sourceSha256));
  for (const [name, value] of [
    ["operation state before", state.before],
    ["operation state after", state.after],
    ["host state before", step.stateBefore],
    ["host state after", step.stateAfter],
    ["report state", reportState],
  ] as const) {
    if (value === undefined || stableJson(value) !== expected)
      throw new Error(`Async startup settlement ${name} differs from fixture state`);
  }
}
