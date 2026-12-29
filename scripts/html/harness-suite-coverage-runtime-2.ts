import { expect, test } from "bun:test";
import { checkHarnessContract } from "./harness-contract";
import { justRecipes } from "./harness-contract-graph";
import { localCoverageMoonFixture } from "./harness-suite-fixture-coverage";
import { replaceSources } from "./harness-suite-fixture-snapshot";

test.each([
  "omitted",
  "ignored",
  "reordered",
  "duplicate",
  "unlocked",
  "unprotected",
  "recursive",
] as const)("runtime script CAS outer recipe rejects %s boundary", (mutation) => {
  const snapshot = localCoverageMoonFixture();
  const justfile = snapshot.read("Justfile");
  if (justfile === undefined) throw new Error("Justfile fixture is missing");
  const body = justRecipes(justfile).get("runtime-script-cas-diagnostic-owned-run");
  if (body === undefined) throw new Error("CAS outer recipe missing");
  const [prerequisite, diagnostic] = body.split("\n").filter((line) => line.trim() !== "");
  if (prerequisite === undefined || diagnostic === undefined)
    throw new Error("CAS outer recipe commands missing");
  expect(prerequisite.trim()).toBe("bun run moon run krr:runtime-unused-script-regression");
  expect(diagnostic.trim()).toBe("just runtime-script-cas-diagnostic-run");
  const expected = `${prerequisite}\n${diagnostic}\n`;
  expect(justfile).toContain(expected);
  const wrapper =
    "python3 scripts/hooks/run_locked_command.py --protect-root-producer -- just runtime-script-cas-diagnostic-owned-run";
  expect(justfile).toContain(wrapper);
  const changes = {
    omitted: [expected, `${diagnostic}\n`],
    ignored: [expected, `${prerequisite} || true\n${diagnostic}\n`],
    reordered: [expected, `${diagnostic}\n${prerequisite}\n`],
    duplicate: [expected, `${prerequisite}\n${prerequisite}\n${diagnostic}\n`],
    unlocked: [wrapper, "just runtime-script-cas-diagnostic-owned-run"],
    unprotected: [wrapper, wrapper.replace(" --protect-root-producer", "")],
    recursive: [
      wrapper,
      wrapper.replace("runtime-script-cas-diagnostic-owned-run", "runtime-script-cas-diagnostic"),
    ],
  } as const;
  const [before, after] = changes[mutation];
  const changed = justfile.replace(before, after);
  expect(changed).not.toBe(justfile);
  replaceSources(snapshot, { Justfile: changed });
  expect(checkHarnessContract(snapshot)).toContain("runtime script CAS outer recipe differs");
});
