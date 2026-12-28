import fs from "node:fs";
import type { NativeConsumerBinding } from "./harness-contract-graph";
import { sourceCode } from "./harness-contract-graph";

const nativeHtmlCallers = [
  ["scripts/html/dynamic-fidelity.ts", "src/lib.rs", "html-feature-lib-test"],
  ["scripts/html/toc-fidelity.ts", "src/lib.rs", "html-toc-lib-test"],
  ["scripts/html/fidelity-suite.ts", "examples/html_fidelity_probe.rs", "html-fidelity-example"],
] as const;

function nativeHtmlSourceFixture(caller: string) {
  const member = "crates/katana-render-runtime";
  const paths = [
    "Cargo.toml",
    `${member}/Cargo.toml`,
    `${member}/src/lib.rs`,
    `${member}/examples/html_fidelity_probe.rs`,
    `${member}/src/renderer/backends/html_interactive/tests/feature_diagnostic.rs`,
    `${member}/src/renderer/backends/html_interactive/tests/toc_diagnostic.rs`,
    `${member}/examples/probe/frame.rs`,
  ];
  const files = new Map(paths.map((name) => [name, fs.readFileSync(name, "utf8")]));
  const source = fs.readFileSync(caller, "utf8");
  const records: NativeConsumerBinding[] = [];
  const inspect = (text = source, name = caller) =>
    sourceCode(text, {
      name,
      read: (path) => files.get(path),
      onNativeConsumerBinding: (record) => records.push(record),
    });
  return { files, source, records, inspect };
}

const nativeConsumerMutations = [
  { name: "wrong caller", caller: "scripts/html/unknown.ts", needle: "", replacement: "" },
  { name: "shadow Bun", needle: "Bun.spawnSync(", replacement: "((Bun) => Bun.spawnSync)(" },
  { name: "wrong API", needle: "Bun.spawnSync(", replacement: "Bun.spawn(" },
  { name: "unknown additional call", needle: "", replacement: "\nBun.spawnSync([unbound]);" },
  {
    name: "duplicate native call",
    needle: "",
    replacement:
      "\nfunction extra(binary:string){Bun.spawnSync([binary, 'writes_fixture_feature_state_interactive', '--nocapture']);}",
  },
  {
    name: "wrong selector",
    needle: "writes_fixture_feature_state_interactive",
    replacement: "unverified_test",
  },
  { name: "wrong flags", needle: '"--nocapture"', replacement: '"--exact"' },
  {
    name: "head spread",
    needle: '[binary, "writes_fixture',
    replacement: '[...binary, "writes_fixture',
  },
];

export { nativeConsumerMutations, nativeHtmlCallers, nativeHtmlSourceFixture };
