import { describe, expect, test } from "bun:test";
import { checkHarnessContract } from "./harness-contract";
import { moonFixture } from "./harness-suite-fixture-moon";
import { configureShellFixture, entry, input, recipe } from "./harness-suite-fixture-shell";
import { replaceSources } from "./harness-suite-fixture-snapshot";

describe("fixed moon quality graph and managed language scopes", () => {
  test("Bash registration requires both syntax checks, strict ShellCheck and CI reachability", () => {
    for (const [label, source, local, ci, name, accepted] of [
      ["valid", recipe, true, true, entry, true],
      ["source file", recipe, true, true, input, true],
      ["missing recipe", "", true, true, entry, false],
      ["no local", recipe, false, true, entry, false],
      ["no CI", recipe, true, false, entry, false],
      ["unknown", recipe, true, true, "scripts/runtime-assets/other.sh", false],
      [
        "warning only",
        recipe.replace("severity=info", "severity=warning"),
        true,
        true,
        entry,
        false,
      ],
      ["error only", recipe.replace("severity=info", "severity=error"), true, true, entry, false],
      [
        "exclude",
        recipe.replace(
          "shellcheck --external-sources",
          "shellcheck --exclude=SC1091 --external-sources",
        ),
        true,
        true,
        entry,
        false,
      ],
      ["missing syntax", recipe.replace(`    bash -n ${input}\n`, ""), true, true, entry, false],
    ] as const) {
      const snapshot = moonFixture();
      configureShellFixture(snapshot, source, name);
      if (local) snapshot.graph.localRecipes?.add("shell-lint");
      if (ci) snapshot.graph.ciRecipes?.add("shell-lint");
      expect(
        checkHarnessContract(snapshot).includes(
          `Bash syntax and ShellCheck registration unavailable: ${name}`,
        ),
        label,
      ).toBe(!accepted);
    }
  });

  test("Bash registration includes the shared Linux prerequisite and existing Mermaid checks", () => {
    const runtime = "scripts/release/install-linux-runtime-prerequisites.sh";
    const runtimeRecipe = recipe.replace(
      "\nshell-lint:\n",
      `\nshell-lint:\n    bash -n ${runtime}\n` +
        `    shellcheck --external-sources --source-path=SCRIPTDIR --severity=info ${runtime}\n`,
    );
    const runtimeSource = { [runtime]: "#!/usr/bin/env bash\nset -euo pipefail\n" };
    for (const [label, source, accepted] of [
      ["valid runtime", runtimeRecipe, true],
      ["missing runtime syntax", runtimeRecipe.replace(`    bash -n ${runtime}\n`, ""), false],
      [
        "weak runtime ShellCheck",
        runtimeRecipe.replace("severity=info", "severity=warning"),
        false,
      ],
      ["runtime missing recipe", "", false],
    ] as const) {
      const snapshot = moonFixture();
      configureShellFixture(snapshot, source, runtime, undefined, runtimeSource);
      if (source) {
        snapshot.graph.localRecipes?.add("shell-lint");
        snapshot.graph.ciRecipes?.add("shell-lint");
      }
      expect(
        checkHarnessContract(snapshot).includes(
          `Bash syntax and ShellCheck registration unavailable: ${runtime}`,
        ),
        label,
      ).toBe(!accepted);
      if (accepted) {
        snapshot.declaredCode = [entry, input, runtime];
        expect(
          checkHarnessContract(snapshot).filter((error) => error.startsWith("Bash syntax")),
        ).toEqual([]);
      }
    }
    const untracked = moonFixture();
    configureShellFixture(untracked, runtimeRecipe, runtime, undefined, runtimeSource);
    untracked.tracked.delete(runtime);
    untracked.graph.localRecipes?.add("shell-lint");
    untracked.graph.ciRecipes?.add("shell-lint");
    expect(checkHarnessContract(untracked)).toContain(
      `Bash syntax and ShellCheck registration unavailable: ${runtime}`,
    );
  });

  test("Bash registration rejects missing or mismatched ShellCheck source directives", () => {
    const directive = "# shellcheck source=mermaid-12.3.0-krr.pr6823.1.inputs.sh";
    const actual =
      'source "$repo_root/scripts/runtime-assets/mermaid-12.3.0-krr.pr6823.1.inputs.sh"';
    for (const altered of [
      "",
      "# shellcheck source=missing.sh",
      "# shellcheck source=other-existing.sh",
    ]) {
      const snapshot = moonFixture();
      configureShellFixture(snapshot, recipe, entry, `${altered}\n${actual}\n`, {
        "scripts/runtime-assets/other-existing.sh": "# other\n",
      });
      snapshot.tracked.add("scripts/runtime-assets/other-existing.sh");
      snapshot.graph.localRecipes?.add("shell-lint");
      snapshot.graph.ciRecipes?.add("shell-lint");
      expect(checkHarnessContract(snapshot)).toContain(
        `Bash syntax and ShellCheck registration unavailable: ${entry}`,
      );
      expect(altered).not.toBe(directive);
    }
  });

  test("rejects Python lint/type scopes that do not include the declared script", () => {
    const snapshot = moonFixture();
    snapshot.declaredCode = ["scripts/html/managed.py"];
    snapshot.tracked.add("scripts/html/managed.py");
    replaceSources(snapshot, {
      Justfile: snapshot.read("Justfile")?.replace("--strict scripts", "--strict other") ?? "",
    });
    expect(checkHarnessContract(snapshot)).toContain(
      "Python Ruff + strict type check registration unavailable: scripts/html/managed.py",
    );
  });
});
