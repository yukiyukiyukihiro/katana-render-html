import { executionGraph } from "./harness-contract-graph";
import { fixture } from "./harness-suite-fixture-snapshot";

const macosBrowserDefinition =
  'MACOS_BROWSER_CONTRACT_RUN := if os() == "macos" { "node node_modules/playwright/cli.js test --config scripts/html/playwright.macos.config.ts" } else { "true" }';

function macosBrowserGraph(definition: string, body: string) {
  const snapshot = fixture();
  const justfile = `${definition}\ncheck:\n    python3 scripts/hooks/run_parallel_checks.py\ncheck-assets:\n    just macos-browser-contract-test\nmacos-browser-contract-test:\n    ${body}\n`;
  const prior = snapshot.read;
  const read = (name: string) => {
    if (name === "Justfile") return justfile;
    if (name === ".github/workflows/test.yml") return "run: just macos-browser-contract-test";
    if (name === "scripts/html/playwright.macos.config.ts") return "export default {};";
    return prior(name);
  };
  return executionGraph(snapshot.policy, read, {}, new Set());
}

export { macosBrowserDefinition, macosBrowserGraph };
