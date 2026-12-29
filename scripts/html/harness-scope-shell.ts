import { justRecipes } from "./harness-contract-graph";
import type { HarnessSnapshot } from "./harness-scope-validation";

function recipeRegistered(name: string, snapshot: HarnessSnapshot): boolean {
  return (
    snapshot.graph.localRecipes?.has(name) === true && snapshot.graph.ciRecipes?.has(name) === true
  );
}

const SHELL_ENTRY = "scripts/runtime-assets/mermaid-12.2.0-krr.pr6823.1.build.sh";
const SHELL_INPUT = "scripts/runtime-assets/mermaid-12.3.0-krr.pr6823.1.inputs.sh";
const SHELL_RUNTIME = "scripts/release/install-linux-runtime-prerequisites.sh";

function shellRegistered(name: string, snapshot: HarnessSnapshot): boolean {
  if (name !== SHELL_ENTRY && name !== SHELL_INPUT && name !== SHELL_RUNTIME) return false;
  const body = justRecipes(snapshot.read("Justfile") ?? "").get("shell-lint") ?? "";
  const commands = body
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean);
  const runtimeTracked = snapshot.tracked.has(SHELL_RUNTIME);
  const expected = [
    ...(runtimeTracked
      ? [
          `bash -n ${SHELL_RUNTIME}`,
          `shellcheck --external-sources --source-path=SCRIPTDIR --severity=info ${SHELL_RUNTIME}`,
        ]
      : []),
    `bash -n ${SHELL_ENTRY}`,
    `bash -n ${SHELL_INPUT}`,
    `shellcheck --external-sources --source-path=SCRIPTDIR --severity=info ${SHELL_ENTRY}`,
  ];
  return (
    commands.length === expected.length &&
    commands.every((line, index) => line === expected[index]) &&
    recipeRegistered("shell-lint", snapshot) &&
    snapshot.tracked.has(name) &&
    (!runtimeTracked || snapshot.read(SHELL_RUNTIME) !== undefined) &&
    shellSourceBinding(snapshot)
  );
}

function shellSourceBinding(snapshot: HarnessSnapshot): boolean {
  if (
    !snapshot.tracked.has(SHELL_ENTRY) ||
    !snapshot.tracked.has(SHELL_INPUT) ||
    snapshot.read(SHELL_INPUT) === undefined
  )
    return false;
  const lines = (snapshot.read(SHELL_ENTRY) ?? "").split(/\r?\n/).map((line) => line.trim());
  const directive = "# shellcheck source=mermaid-12.3.0-krr.pr6823.1.inputs.sh";
  const source = 'source "$repo_root/scripts/runtime-assets/mermaid-12.3.0-krr.pr6823.1.inputs.sh"';
  const index = lines.indexOf(directive);
  return (
    index >= 0 &&
    lines[index + 1] === source &&
    lines.filter((line) => /^#\s*shellcheck\s+source=/.test(line)).length === 1 &&
    lines.filter((line) => /^source\s/.test(line)).length === 1
  );
}

export { recipeRegistered, shellRegistered };
