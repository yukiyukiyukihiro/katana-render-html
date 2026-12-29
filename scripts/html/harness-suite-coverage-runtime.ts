import { expect, test } from "bun:test";
import { checkHarnessContract } from "./harness-contract";
import { RUNTIME_QUALITY_LEAVES, RUNTIME_UNUSED_LEAF_IDS } from "./harness-contract-graph";
import { localCoverageMoonFixture } from "./harness-suite-fixture-coverage";
import { changeMoon } from "./harness-suite-fixture-moon";
import { replaceSources } from "./harness-suite-fixture-snapshot";

test.each(RUNTIME_UNUSED_LEAF_IDS)(
  "runtime unused leaf rejects incorrect runner selection: %s",
  (id) => {
    const snapshot = localCoverageMoonFixture();
    changeMoon(snapshot, (tasks) => {
      const task = tasks[`${id}-producer`];
      if (!task) throw new Error(`runtime unused task missing: ${id}`);
      task.command = ["just", "runtime-unused-script-producer-run", id];
    });
    expect(checkHarnessContract(snapshot).length).toBeGreaterThan(0);
  },
);

test.each(RUNTIME_QUALITY_LEAVES)(
  "runtime quality leaf preserves fixed verification and source: %s",
  (id, source) => {
    const snapshot = localCoverageMoonFixture();
    expect(checkHarnessContract(snapshot)).toEqual([]);
    expect(snapshot.graph.local.has(source)).toBe(true);
    changeMoon(snapshot, (tasks) => {
      const task = tasks[`${id}-producer`];
      if (!task) throw new Error(`runtime quality task missing: ${id}`);
      task.command = ["just", "runtime-unused-script-verify-run", "unreviewed"];
    });
    expect(checkHarnessContract(snapshot).length).toBeGreaterThan(0);
  },
);

test.each([
  "missing leaf",
  "missing dependency",
  "wrong cache",
  "changed inputs",
  "changed fingerprint",
] as const)("runtime quality aggregate rejects %s", (mutation) => {
  const snapshot = localCoverageMoonFixture();
  const id = RUNTIME_QUALITY_LEAVES[0][0];
  changeMoon(snapshot, (tasks) => {
    const final = tasks["runtime-unused-script-regression"];
    const leaf = tasks[`${id}-producer`];
    if (!final || !leaf) throw new Error("runtime quality fixture missing");
    if (mutation === "missing leaf")
      final.deps = final.deps?.filter((dep) => dep !== `${id}-producer`);
    else if (mutation === "missing dependency") leaf.deps = [];
    else if (mutation === "wrong cache") leaf.options = { ...leaf.options, cache: true };
    else if (mutation === "changed inputs") leaf.inputs = ["**/*.ts"];
    else leaf.checks = [{ check: "fingerprint", script: "just unreviewed", hash: "stdout" }];
  });
  expect(checkHarnessContract(snapshot).length).toBeGreaterThan(0);
});

test.each(["omitted", "wrong id", "environment override"] as const)(
  "runtime quality aggregate rejects %s validation",
  (mutation) => {
    const snapshot = localCoverageMoonFixture();
    const justfile = snapshot.read("Justfile");
    if (justfile === undefined) throw new Error("Justfile fixture missing");
    const command = `just runtime-unused-script-verify-run ${RUNTIME_QUALITY_LEAVES[0][0]}`;
    expect(justfile).toContain(command);
    const replacement =
      mutation === "omitted"
        ? ""
        : mutation === "wrong id"
          ? "just runtime-unused-script-verify-run unreviewed"
          : `KRR_OVERRIDE=1 ${command}`;
    replaceSources(snapshot, { Justfile: justfile.replace(command, replacement) });
    expect(checkHarnessContract(snapshot)).toContain(
      "runtime quality aggregate verification differs",
    );
  },
);

test.each(["missing prerequisite", "single leaf runner", "cached batch"])(
  "runtime unused batch rejects %s",
  (mutation) => {
    const snapshot = localCoverageMoonFixture();
    changeMoon(snapshot, (tasks) => {
      const task = tasks["runtime-unused-script-regression"];
      if (!task) throw new Error("runtime unused batch missing");
      if (mutation === "missing prerequisite") task.deps = [];
      else if (mutation === "single leaf runner")
        task.command = ["just", "runtime-unused-script-verify-run", RUNTIME_UNUSED_LEAF_IDS[0]];
      else task.options = { ...task.options, cache: true };
    });
    expect(checkHarnessContract(snapshot)).toContain(
      mutation === "cached batch"
        ? "moon contract invalid: unsafe moon task options runtime-unused-script-regression"
        : "runtime unused final verification differs",
    );
  },
);
