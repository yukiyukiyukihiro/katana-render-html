import fs from "node:fs";
import path from "node:path";
import { z } from "zod";
import type { HarnessSnapshot } from "./harness-contract";
import { moonRunContract, resolveRepositoryCode } from "./harness-contract-cli";
import { RUNTIME_QUALITY_LEAVES } from "./harness-contract-graph";
import { coverageFixtureJustfile } from "./harness-suite-fixture-coverage-recipes";
import { loadCoverageSources } from "./harness-suite-fixture-coverage-sources";
import { editedMoonSource, moonFixture, type TestMoonTask } from "./harness-suite-fixture-moon";
import { currentMoonConfig } from "./harness-suite-fixture-moon-config";
import { coverageFixtureContexts, replaceSources } from "./harness-suite-fixture-snapshot";
import { MOON_QUALITY_INPUTS } from "./moon-quality-inputs";

function localCoverageMoonFixture(): HarnessSnapshot {
  const snapshot = moonFixture();
  const root = path.resolve(import.meta.dir, "../..");
  const { pinnedSourcePaths, canonicalRecipeSourcePaths, fixtureCrateScriptPaths } =
    loadCoverageSources(root, snapshot);
  const packageJson = z
    .record(z.string(), z.unknown())
    .parse(JSON.parse(fs.readFileSync(path.join(root, "package.json"), "utf8")));
  const packageDependencies = new Set<string>([
    ...Object.keys(z.record(z.string(), z.unknown()).parse(packageJson.dependencies ?? {})),
    ...Object.keys(z.record(z.string(), z.unknown()).parse(packageJson.devDependencies ?? {})),
  ]);
  coverageFixtureContexts.set(snapshot, {
    dependencies: packageDependencies,
    resolveCode: (reference, importer) =>
      resolveRepositoryCode(root, snapshot.policy.codeRoots, reference, importer),
  });
  const fixtureSourcePaths = new Set([
    ...Object.keys(moonRunContract(root).inputSha256),
    ...MOON_QUALITY_INPUTS,
    "scripts/build/cargo_capacity_guard.py",
    "scripts/hooks/local_review_lock.py",
    "scripts/hooks/run_locked_command.py",
    "scripts/html/helper.ts",
    "scripts/html/main.ts",
    "scripts/quality/duplication-check.ts",
    "scripts/quality/owned-validation-contract.ts",
    "scripts/release/native_coverage_local_aggregate.py",
    "scripts/release/native_coverage_result_cli.py",
    "scripts/release/native_nextest_root_coverage.py",
  ]);
  const fixtureRead = snapshot.read;
  snapshot.read = (name) => {
    const fixtureSource = fixtureRead(name);
    if (fixtureSource !== undefined) return fixtureSource;
    if (pinnedSourcePaths.has(name)) {
      const absolute = path.join(root, name);
      return fs.existsSync(absolute) && fs.statSync(absolute).isFile()
        ? fs.readFileSync(absolute, "utf8")
        : undefined;
    }
    if (canonicalRecipeSourcePaths.has(name))
      return 'import { test } from "bun:test"; test("coverage unit fixture", () => {});\n';
    if (!fixtureSourcePaths.has(name)) return undefined;
    const absolute = path.join(root, name);
    return fs.existsSync(absolute) && fs.statSync(absolute).isFile()
      ? fs.readFileSync(absolute, "utf8")
      : undefined;
  };
  if (!snapshot.policy.moon) throw new Error("fixture moon policy missing");
  snapshot.biomeIncludes.push(...fixtureCrateScriptPaths);
  snapshot.typeIncludes.push(...fixtureCrateScriptPaths);
  snapshot.javaScriptTyped = (name) =>
    name ===
    "crates/katana-render-runtime/src/renderer/backends/html_runtime/dom_bootstrap_test.js";
  snapshot.biomeIncludes.push(
    "crates/katana-render-runtime/src/renderer/backends/html_runtime/dom_bootstrap_test.js",
  );
  snapshot.typeIncludes.push(
    "crates/katana-render-runtime/src/renderer/backends/html_runtime/dom_bootstrap_test.js",
  );
  snapshot.policy.moon.entry = "coverage";
  snapshot.policy.moon.requiredHeavy.push("coverage", "unit-test", "runtime-asset-script-test");
  const actualTasks = z.record(z.string(), z.unknown()).parse(currentMoonConfig().tasks);
  const currentRuntimeTaskNames = [
    "automation-contract-test",
    "automation-hooks-test",
    "automation-performance-bootstrap-test",
    "automation-quality-test",
    "automation-mermaid-test",
    "automation-validation-timing-test",
    "unit-test",
    "runtime-asset-script-test",
    "runtime-classic-generation-evidence",
    "runtime-asset-script-preflight",
    "runtime-asset-script-other",
    "runtime-unused-script-regression",
    "runtime-unused-fragment-loader-producer",
    "runtime-unused-bundle-definitions-producer",
    "runtime-unused-check-producer",
    "runtime-unused-tool-fingerprint-producer",
    "runtime-unused-mathjax-producer",
    "runtime-unused-native-width-producer",
    "runtime-unused-rust-classic-producer",
    ...RUNTIME_QUALITY_LEAVES.map(([id]) => `${id}-producer`),
    "performance-coverage",
    "coverage",
  ];
  const moonSource = editedMoonSource(snapshot, (tasks) => {
    const format = actualTasks["fmt-check"];
    if (!format || typeof format !== "object") throw new Error("current Moon fmt-check missing");
    const qualityInputs = z.object({ inputs: z.array(z.string()) }).parse(format).inputs;
    tasks["fmt-check"] = JSON.parse(JSON.stringify(format)) as TestMoonTask;
    tasks["heavy-native"] = {
      command: "noop",
      deps: ["runtime-asset-script-test"],
      inputs: [...qualityInputs],
    };
    tasks["html-test"] = {
      command: ["just", "html-test"],
      deps: ["static"],
      inputs: [...qualityInputs],
    };
    tasks.check = {
      command: "noop",
      deps: ["heavy-native", "html-test"],
      inputs: [...qualityInputs],
    };
    tasks["source-static-foundation"] = {
      command: "noop",
      deps: [
        "lint",
        "python-lint",
        "python-typecheck",
        "biome",
        "typecheck",
        "duplication-check",
        "owned-validation-contract-check",
      ],
      inputs: [...qualityInputs],
    };
    tasks["capacity-admission"] = {
      command: ["just", "capacity-admission"],
      deps: ["source-static-foundation"],
      inputs: [...qualityInputs],
    };
    tasks["rust-facts-host-prebuild"] = {
      command: ["just", "rust-facts-host-prebuild"],
      deps: ["capacity-admission"],
      inputs: [...qualityInputs],
    };
    tasks["mathjax-owned-evidence"] = {
      command: ["just", "mathjax-owned-evidence"],
      deps: ["static", "rust-facts-host-prebuild"],
      inputs: [...qualityInputs],
    };
    for (const name of currentRuntimeTaskNames) {
      const task = actualTasks[name];
      if (!task || typeof task !== "object") throw new Error(`current Moon task missing: ${name}`);
      tasks[name] = JSON.parse(JSON.stringify(task)) as TestMoonTask;
    }
  });
  replaceSources(snapshot, {
    "moon.yml": moonSource,
    [snapshot.policy.localBridge.source]: fs.readFileSync(
      path.join(import.meta.dir, "../hooks/run_parallel_checks.py"),
      "utf8",
    ),
    "scripts/html/harness-contract-cli.ts": fs.readFileSync(
      path.join(import.meta.dir, "harness-contract-cli.ts"),
      "utf8",
    ),
    [snapshot.policy.ciWorkflow]:
      "jobs:\n  test:\n    steps:\n      - run: bun run moon --concurrency 3 exec krr:coverage --on-failure continue --no-actions\n",
    Justfile: coverageFixtureJustfile(snapshot.read("Justfile") ?? ""),
    "scripts/build/cargo_capacity_guard.py": fs.readFileSync(
      path.join(root, "scripts/build/cargo_capacity_guard.py"),
      "utf8",
    ),
  });
  snapshot.tracked.add("scripts/build/cargo_capacity_guard.py");
  snapshot.tracked.add("scripts/release/native_coverage_result_cli.py");
  snapshot.tracked.add("scripts/release/native_coverage_local_aggregate.py");
  snapshot.tracked.add("scripts/release/native_coverage_local_anchor.py");
  snapshot.tracked.add("scripts/release/native_coverage_local_result.py");
  snapshot.tracked.add("scripts/release/native_nextest_root_coverage.py");
  for (const name of [...snapshot.graph.local, ...snapshot.graph.ci]) snapshot.tracked.add(name);
  return snapshot;
}

export { localCoverageMoonFixture };
