import { describe, expect, test } from "bun:test";
import { guardedFactsRecipeVerified, justRecipes } from "./harness-contract-graph";
import { justfile } from "./harness-suite-fixture-registration";

describe("finite Rust host and MathJax evidence registration", () => {
  test("counts top-level facts variables but ignores recipe-local CARGO assignment", () => {
    expect(justfile).toContain("root-test-and-coverage: plantuml-install");
    expect(justRecipes(justfile).get("root-test-and-coverage")).toContain("CARGO={{quote(CARGO)}}");
    expect(guardedFactsRecipeVerified(justfile, "mathjax-consumer-facts")).toBe(true);
    const globalShadow = justfile.replace(
      'export CARGO := env_var_or_default("CARGO", RTK_PROXY_CMD + "cargo")',
      'export CARGO := env_var_or_default("CARGO", RTK_PROXY_CMD + "cargo")\nCARGO := "cargo"',
    );
    expect(globalShadow).not.toBe(justfile);
    expect(guardedFactsRecipeVerified(globalShadow, "mathjax-consumer-facts")).toBe(false);
    const cargoNotExported = justfile.replace(
      'export CARGO := env_var_or_default("CARGO", RTK_PROXY_CMD + "cargo")',
      'CARGO := env_var_or_default("CARGO", RTK_PROXY_CMD + "cargo")',
    );
    expect(cargoNotExported).not.toBe(justfile);
    expect(guardedFactsRecipeVerified(cargoNotExported, "mathjax-consumer-facts")).toBe(false);
    const duplicateProxy = justfile.replace(
      'RTK_PROXY_CMD := if RTK == "" { "" } else { RTK + " proxy " }',
      'RTK_PROXY_CMD := if RTK == "" { "" } else { RTK + " proxy " }\nRTK_PROXY_CMD := ""',
    );
    expect(duplicateProxy).not.toBe(justfile);
    expect(guardedFactsRecipeVerified(duplicateProxy, "mathjax-consumer-facts")).toBe(false);
    const proxyBypassesRtk = justfile.replace(
      'RTK_PROXY_CMD := if RTK == "" { "" } else { RTK + " proxy " }',
      'RTK_PROXY_CMD := if RTK == "" { "" } else { "rtk proxy " }',
    );
    expect(proxyBypassesRtk).not.toBe(justfile);
    expect(guardedFactsRecipeVerified(proxyBypassesRtk, "mathjax-consumer-facts")).toBe(false);
    const cargoBypassesProxy = justfile.replace(
      'export CARGO := env_var_or_default("CARGO", RTK_PROXY_CMD + "cargo")',
      'export CARGO := env_var_or_default("CARGO", "cargo")',
    );
    expect(cargoBypassesProxy).not.toBe(justfile);
    expect(guardedFactsRecipeVerified(cargoBypassesProxy, "mathjax-consumer-facts")).toBe(false);
  });
});
