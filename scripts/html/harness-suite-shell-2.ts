import { describe, expect, test } from "bun:test";
import { checkHarnessContract, declaredValidationCode } from "./harness-contract";
import { moonFixture } from "./harness-suite-fixture-moon";
import { fixture } from "./harness-suite-fixture-snapshot";

describe("fixed moon quality graph and managed language scopes", () => {
  test("accepts a selected Cargo workspace target and rejects external/orphan Rust sources", () => {
    const snapshot = moonFixture();
    snapshot.declaredCode = ["crates/renderer/src/lib.rs"];
    snapshot.tracked.add("crates/renderer/src/lib.rs");
    expect(checkHarnessContract(snapshot)).toEqual([]);
    snapshot.declaredCode = ["crates/not-member/src/lib.rs", "crates/renderer/src/orphan.rs"];
    expect(checkHarnessContract(snapshot)).toContain(
      "Rust workspace/Clippy registration unavailable: crates/not-member/src/lib.rs",
    );
    expect(checkHarnessContract(snapshot)).toContain(
      "Rust workspace/Clippy registration unavailable: crates/renderer/src/orphan.rs",
    );
  });

  test("binary/outputs fields do not declare generated Rust executables as source", () => {
    expect(
      declaredValidationCode({
        nativeBinary: { path: "target/debug/runtime" },
        workerPath: "target/debug/runtime",
        outputPath: "tmp/report.rs",
      }),
    ).toEqual([]);
  });

  test("Q10 rejects a positive obsolete-crate include with zero metadata matches", () => {
    const snapshot = fixture();
    snapshot.scopeMatches = {
      biome: { "scripts/**/*.ts": 2, "crates/old/source/**/*.ts": 0 },
      types: { "scripts/**/*.ts": 2 },
    };
    expect(checkHarnessContract(snapshot)).toContain(
      "empty managed biome include: crates/old/source/**/*.ts",
    );
    snapshot.scopeMatches.biome = { "scripts/**/*.ts": 2 };
    snapshot.typeExcludes.push("tmp/not-generated-yet/**");
    expect(checkHarnessContract(snapshot)).toEqual([]);
  });
});
