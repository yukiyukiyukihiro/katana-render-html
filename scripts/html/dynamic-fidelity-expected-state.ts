import path from "node:path";
import type { JsonValue } from "./dynamic-state";
import { loadFeatureCatalog, readExpectedState } from "./feature-catalog";
import { sha256File } from "./reference-capture";

function readExpectedObserverLog(expected: {
  caseId: string;
  state: string;
  sourceSha256: string;
}): JsonValue {
  if (expected.caseId !== "observers")
    throw new Error("Mutation delivery is only defined for the observers catalog case");
  const entry = loadFeatureCatalog().scriptCases.find((candidate) => candidate.id === "observers");
  if (
    entry === undefined ||
    entry.fixture !== "aspects/script-observers.html" ||
    entry.expectedStateId !== expected.state
  )
    throw new Error("Mutation delivery does not match the observers fixture contract");
  const fixture = path.resolve("tests/fixtures/html", entry.fixture);
  if (sha256File(fixture) !== expected.sourceSha256)
    throw new Error("Observers fixture changed before its expected callback log was read");
  return readExpectedState(fixture, entry.expectedStateId);
}

export function expectedObserverLogForOperation(expected: {
  caseId: string;
  state: string;
  operationKind: string;
  sourceSha256: string;
}): JsonValue | undefined {
  return expected.operationKind === "script-await-mutation-delivery"
    ? readExpectedObserverLog(expected)
    : undefined;
}

function readExpectedEventState(expected: {
  caseId: string;
  state: string;
  sourceSha256: string;
}): JsonValue {
  if (expected.caseId !== "events")
    throw new Error("Real event delivery is only defined for the events catalog case");
  const entry = loadFeatureCatalog().scriptCases.find((candidate) => candidate.id === "events");
  if (
    entry === undefined ||
    entry.fixture !== "aspects/script-events.html" ||
    entry.expectedStateId !== expected.state
  )
    throw new Error("Real event trace does not match the events fixture contract");
  const fixture = path.resolve("tests/fixtures/html", entry.fixture);
  if (sha256File(fixture) !== expected.sourceSha256)
    throw new Error("Events fixture changed before its expected state was read");
  return readExpectedState(fixture, entry.expectedStateId);
}

export function readExpectedAsyncState(sourceSha256: string | undefined): JsonValue {
  const entry = loadFeatureCatalog().scriptCases.find((candidate) => candidate.id === "async");
  if (
    entry === undefined ||
    entry.fixture !== "aspects/script-async.html" ||
    entry.expectedStateId !== "expected-state"
  )
    throw new Error("Timer settlement does not match the async fixture contract");
  const fixture = path.resolve("tests/fixtures/html", entry.fixture);
  if (sourceSha256 === undefined || sha256File(fixture) !== sourceSha256)
    throw new Error("Async fixture changed before its expected state was read");
  return readExpectedState(fixture, entry.expectedStateId);
}

export function expectedEventStateForOperation(expected: {
  caseId: string;
  state: string;
  operationKind: string;
  sourceSha256: string;
}): JsonValue | undefined {
  return expected.operationKind === "script-real-events"
    ? readExpectedEventState(expected)
    : undefined;
}

function readExpectedResourceState(expected: {
  caseId: string;
  state: string;
  sourceSha256: string;
}): JsonValue {
  if (expected.caseId !== "resources")
    throw new Error("Resource settlement is only defined for the resources catalog case");
  const entry = loadFeatureCatalog().scriptCases.find((candidate) => candidate.id === "resources");
  if (
    entry === undefined ||
    entry.fixture !== "aspects/script-resources.html" ||
    entry.expectedStateId !== expected.state
  )
    throw new Error("Resource settlement does not match the resources fixture contract");
  const fixture = path.resolve("tests/fixtures/html", entry.fixture);
  if (sha256File(fixture) !== expected.sourceSha256)
    throw new Error("Resources fixture changed before its expected settled state was read");
  return readExpectedState(fixture, entry.expectedStateId);
}

export function expectedResourceStateForOperation(expected: {
  caseId: string;
  state: string;
  operationKind: string;
  sourceSha256: string;
}): JsonValue | undefined {
  return expected.operationKind === "script-await-resource-font"
    ? readExpectedResourceState(expected)
    : undefined;
}
