import type { HarnessSnapshot } from "./harness-contract";
import { replaceSources } from "./harness-suite-fixture-snapshot";

const entry = "scripts/runtime-assets/mermaid-12.2.0-krr.pr6823.1.build.sh";

const input = "scripts/runtime-assets/mermaid-12.3.0-krr.pr6823.1.inputs.sh";

const recipe = `\nshell-lint:\n    bash -n ${entry}\n    bash -n ${input}\n    shellcheck --external-sources --source-path=SCRIPTDIR --severity=info ${entry}\n`;

const configureShellFixture = (
  snapshot: HarnessSnapshot,
  recipeBody: string,
  name: string,
  entrySource = '# shellcheck source=mermaid-12.3.0-krr.pr6823.1.inputs.sh\nsource "$repo_root/scripts/runtime-assets/mermaid-12.3.0-krr.pr6823.1.inputs.sh"\n',
  extraSources: Record<string, string> = {},
): void => {
  replaceSources(snapshot, {
    Justfile: `${snapshot.read("Justfile")}${recipeBody}`,
    [entry]: entrySource,
    [input]: "# inputs\n",
    ...extraSources,
  });
  snapshot.declaredCode = [name];
  snapshot.tracked.add(name);
  snapshot.tracked.add(entry);
  snapshot.tracked.add(input);
};

export { configureShellFixture, entry, input, recipe };
