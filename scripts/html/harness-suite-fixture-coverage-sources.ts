import path from "node:path";
import {
  MATHJAX_UNUSED_INPUTS,
  NATIVE_WIDTH_HASH_INPUTS,
} from "../quality/owned-validation-contract";
import { runtimeUnusedImportInputs } from "../runtime-bundles/runtime-mathjax-audit-evidence-inputs";
import type { HarnessSnapshot } from "./harness-contract";
import {
  canonicalBunTestSourcePaths,
  finitePinnedImportClosure,
} from "./harness-suite-fixture-coverage-imports";

function loadCoverageSources(root: string, snapshot: HarnessSnapshot) {
  const runtimeImportSources = runtimeUnusedImportInputs(root).sources.map((file) =>
    path.relative(root, file),
  );
  const canonicalRecipeSourcePaths = canonicalBunTestSourcePaths(root);
  const fixtureCrateScriptPaths = [
    "crates/katana-render-runtime/src/markdown/diagram_runtime/source/drawio/runtime_definition.ts",
    "crates/katana-render-runtime/src/markdown/diagram_runtime/source/mathjax/runtime_definition.ts",
    "crates/katana-render-runtime/src/markdown/diagram_runtime/source/mermaid/runtime_definition.ts",
    "crates/katana-render-runtime/src/markdown/diagram_runtime/source/mermaid/runtime_entrypoint.ts",
    "crates/katana-render-runtime/src/markdown/diagram_runtime/source/shared/dom_fragments.ts",
    "crates/katana-render-runtime/src/markdown/diagram_runtime/source/shared/runtime_bundle.ts",
    "crates/katana-render-runtime/src/markdown/diagram_runtime/source/zenuml/runtime_definition.ts",
  ];
  const pinnedSourcePaths = new Set([
    ...runtimeImportSources.filter((name) => !canonicalRecipeSourcePaths.has(name)),
    ...NATIVE_WIDTH_HASH_INPUTS,
    ...MATHJAX_UNUSED_INPUTS,
    "scripts/build/initialize_ci_capacity_state.py",
    "scripts/quality/duplication-check_test.ts",
    ...fixtureCrateScriptPaths,
    "scripts/quality/moon_cache_contract_test.py",
    "scripts/mermaid/browser-process-observe.py",
    "scripts/quality/duplication-schema.ts",
    "scripts/quality/owned-source-inventory.ts",
    "scripts/release/runtime_script_cache_cli.py",
    "scripts/runtime-bundles/bundle-runtime.ts",
    "scripts/runtime-bundles/runtime-bundle-cli.ts",
    "scripts/runtime-bundles/runtime-mathjax-audit-evidence.ts",
    "scripts/runtime-bundles/runtime-rust-facts-host.ts",
    "scripts/runtime-bundles/runtime-rust-facts-host-inputs.ts",
    "scripts/runtime-bundles/runtime-rust-facts-host-protocol.ts",
    "scripts/runtime-bundles/runtime-source-provenance.ts",
    "scripts/runtime-bundles/runtime-unused-semantic-node.ts",
    "scripts/runtime-bundles/runtime-unused-check.ts",
    "scripts/mermaid/official-renderer.ts",
  ]);
  const syntheticSourcePaths = new Set(
    [...canonicalRecipeSourcePaths].filter((name) => !pinnedSourcePaths.has(name)),
  );
  for (const name of finitePinnedImportClosure(root, pinnedSourcePaths, syntheticSourcePaths))
    pinnedSourcePaths.add(name);
  for (const name of [...pinnedSourcePaths, ...canonicalRecipeSourcePaths])
    snapshot.tracked.add(name);
  return { pinnedSourcePaths, canonicalRecipeSourcePaths, fixtureCrateScriptPaths };
}

export { loadCoverageSources };
