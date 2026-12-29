import { expect, test } from "bun:test";
import { nativeHtmlSourceFixture } from "./harness-suite-fixture-native";

test("dynamic native consumer rejects a missing named spawn", () => {
  const actual = nativeHtmlSourceFixture("scripts/html/dynamic-fidelity.ts");
  const call = "Bun.spawnSync";
  const offset = actual.source.lastIndexOf(call);
  expect(offset).toBeGreaterThan(0);
  const changed = [
    actual.source.slice(0, offset),
    "JSON.stringify",
    actual.source.slice(offset + call.length),
  ].join("");
  expect(actual.inspect(changed)).toContain("!unresolved-executable");
  expect(actual.records).toEqual([]);
});

test("dynamic native consumer rejects a wrong catalog selector", () => {
  const actual = nativeHtmlSourceFixture("scripts/html/dynamic-fidelity.ts");
  const selector = "writes_fixture_feature_state_interactive";
  const offset = actual.source.lastIndexOf(selector);
  expect(offset).toBeGreaterThan(0);
  const changed =
    actual.source.slice(0, offset) +
    "unverified_catalog_test" +
    actual.source.slice(offset + selector.length);
  expect(actual.inspect(changed)).toContain("!unresolved-executable");
  expect(actual.records).toEqual([]);
});

test.each([
  ["options head", "options.binary,", "options.other,"],
  ["unknown flag", '"--width",', '"--hidden",'],
  ["unbound viewport", "String(viewport.width)", "String(other.width)"],
  [
    "unknown tail",
    '...scrolls.flatMap(({ requested }) => ["--scroll-y", String(requested)])',
    "...unbound",
  ],
  ["wrong scroll flag", '"--scroll-y", String(requested)', '"--hidden", String(requested)'],
  ["unknown scroll data", "String(requested)", "String(unbound)"],
])("native fidelity argv rejects %s", (_name, needle, replacement) => {
  const actual = nativeHtmlSourceFixture("scripts/html/fidelity-suite.ts");
  expect(actual.source).toContain(needle);
  expect(actual.inspect(actual.source.replace(needle, replacement))).toContain(
    "!unresolved-executable",
  );
  expect(actual.records).toEqual([]);
});

test.each([
  ["member missing", "Cargo.toml", ""],
  ["unknown package", "crates/katana-render-runtime/Cargo.toml", '[package]\nname="other"'],
  [
    "wrong lib",
    "crates/katana-render-runtime/Cargo.toml",
    '[package]\nname="katana-render-runtime"\n[lib]\npath="src/other.rs"',
  ],
  ["entrypoint missing", "crates/katana-render-runtime/src/lib.rs", undefined],
  [
    "producer missing",
    "crates/katana-render-runtime/src/renderer/backends/html_interactive/tests/feature_diagnostic.rs",
    undefined,
  ],
])("native Cargo registration rejects %s", (_name, path, text) => {
  const actual = nativeHtmlSourceFixture("scripts/html/dynamic-fidelity.ts");
  if (text === undefined) actual.files.delete(path);
  else actual.files.set(path, text);
  expect(actual.inspect()).toContain("!unresolved-executable");
  expect(actual.records).toEqual([]);
});

test("native example target override cannot silently choose a different source", () => {
  const actual = nativeHtmlSourceFixture("scripts/html/fidelity-suite.ts");
  actual.files.set(
    "crates/katana-render-runtime/Cargo.toml",
    '[package]\nname="katana-render-runtime"\n[[example]]\nname="html_fidelity_probe"\npath="examples/other.rs"',
  );
  expect(actual.inspect()).toContain("!unresolved-executable");
  expect(actual.records).toEqual([]);
});

test("native classification does not certify nonce or hash guards", () => {
  const actual = nativeHtmlSourceFixture("scripts/html/dynamic-fidelity.ts");
  const changed = actual.source.replace("value.executionNonce !== nonce", "false");
  expect(changed).not.toBe(actual.source);
  expect(actual.inspect(changed)).not.toContain("!unresolved-executable");
  expect(actual.records[0]?.executionVerified).toBe(false);
});
