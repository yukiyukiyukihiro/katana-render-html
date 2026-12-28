import { describe, expect, test } from "bun:test";
import { fidelityAcceptancePlan, runFidelityAcceptance } from "./fidelity-acceptance-cli";

describe("fixed fidelity acceptance CLI routes", () => {
  test.each([
    [
      "reports-final",
      "final",
      "tmp/html-fidelity/visual-feature-results.json",
      "tmp/html-fidelity/dynamic/script-feature-results.json",
    ],
    [
      "reports-interim",
      "interim",
      "tmp/html-fidelity/interim/interim-visual-feature-results.json",
      "tmp/html-fidelity/dynamic-interim/interim-script-feature-results.json",
    ],
    [
      "reports-release95",
      "release95",
      "tmp/html-fidelity/release95/release95-visual-feature-results.json",
      "tmp/html-fidelity/dynamic-release95/release95-script-feature-results.json",
    ],
  ] as const)("%s binds both report paths", (mode, phase, visualReport, scriptReport) => {
    expect(fidelityAcceptancePlan([mode])).toEqual({
      kind: "reports",
      phase,
      visualReport,
      scriptReport,
    });
  });

  test("returned capture plans cannot change the fixed routes", () => {
    const argv = ["dynamic-interim", "tmp/html-fidelity/dynamic-interim/test-build.jsonl"];
    const expected = fidelityAcceptancePlan(argv);
    const changed = fidelityAcceptancePlan(argv);
    if (changed.kind !== "dynamic" && changed.kind !== "input-state")
      throw new Error("expected dynamic capture route");
    changed.output = "alternative-output";
    changed.threshold = 99;
    if (changed.options) Object.assign(changed.options, { phase: "final" });
    expect(fidelityAcceptancePlan(argv)).toEqual(expected);
  });

  test.each([
    { argv: [] },
    { argv: ["unsupported"] },
    { argv: ["input-state-final"] },
    { argv: ["dynamic-interim", "tmp/html-fidelity/dynamic/test-build.jsonl"] },
    { argv: ["dynamic-final", ""] },
    { argv: ["dynamic-final", "tmp/html-fidelity/dynamic/test-build.jsonl", "--min-score", "90"] },
    { argv: ["reports-final", "--phase", "interim"] },
    { argv: ["reports-interim", "alternative-report.json"] },
  ])("rejects unsupported arguments %j before any capture", async ({ argv }) => {
    expect(() => fidelityAcceptancePlan(argv)).toThrow();
    await expect(runFidelityAcceptance(argv)).rejects.toThrow();
  });
});
