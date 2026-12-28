import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import {
  nativeConsumerMutations,
  nativeHtmlCallers,
  nativeHtmlSourceFixture,
} from "./harness-suite-fixture-native";

test.each(nativeHtmlCallers)(
  "native consumer %s registers only source ownership",
  (caller, entrypoint, argvClass) => {
    const actual = nativeHtmlSourceFixture(caller);
    const references = actual.inspect();
    expect(references).not.toContain("!unresolved-executable");
    expect(references).toContain(`crates/katana-render-runtime/${entrypoint}`);
    expect(actual.records).toHaveLength(1);
    expect(actual.records[0]).toMatchObject({
      caller,
      argvClass,
      proofKind: "source-ownership-classification",
      artifactVerified: false,
      executionVerified: false,
    });
    expect(actual.records[0]?.callerSourceSha256).toBe(
      createHash("sha256").update(actual.source).digest("hex"),
    );
    expect(actual.records[0]?.expectedProducerSources).toHaveLength(1);
    expect(actual.files.has("binary")).toBe(false);
  },
);

test.each(nativeConsumerMutations)("native consumer rejects %j", (mutation) => {
  const actual = nativeHtmlSourceFixture("scripts/html/dynamic-fidelity.ts");
  if (mutation.needle) expect(actual.source).toContain(mutation.needle);
  const changed = mutation.needle
    ? actual.source.replace(mutation.needle, mutation.replacement)
    : actual.source + mutation.replacement;
  expect(actual.inspect(changed, mutation.caller)).toContain("!unresolved-executable");
  expect(actual.records).toEqual([]);
});

test.each([
  [
    "binary argv",
    '[binary, "writes_fixture_feature_state_interactive"',
    '[fixture, "writes_fixture_feature_state_interactive"',
  ],
  ["environment source", "...process.env", "...process.argv"],
  ["nonce binding", "KRR_HTML_FEATURE_NONCE: nonce", "KRR_HTML_FEATURE_NONCE: binarySha256"],
  [
    "binary hash binding",
    "KRR_HTML_FEATURE_BINARY_SHA256: binarySha256",
    "KRR_HTML_FEATURE_BINARY_SHA256: sourceSha256",
  ],
  [
    "catalog operation JSON binding",
    "KRR_HTML_FEATURE_OPERATION_JSON: JSON.stringify(operation)",
    "KRR_HTML_FEATURE_OPERATION_JSON: JSON.stringify(request)",
  ],
  ["function moved", "function captureKrrCatalogCondition(", "function movedCatalogCondition("],
])("dynamic native consumer rejects changed %s binding", (_name, needle, replacement) => {
  const actual = nativeHtmlSourceFixture("scripts/html/dynamic-fidelity.ts");
  expect(actual.source).toContain(needle);
  expect(actual.inspect(actual.source.replace(needle, replacement))).toContain(
    "!unresolved-executable",
  );
  expect(actual.records).toEqual([]);
});
