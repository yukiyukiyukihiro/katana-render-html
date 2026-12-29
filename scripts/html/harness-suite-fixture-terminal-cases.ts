import type { TerminalFixture } from "./harness-suite-fixture-terminal-model";
import { terminalAction } from "./harness-suite-fixture-terminal-model";

const terminalValidationCases: Array<[string, (fixture: TerminalFixture) => void, boolean]> = [
  ["synthetic completed exact closure", () => {}, true],
  ...["failed", "skipped", "cached", "cached-from-remote"].map(
    (status): [string, (fixture: TerminalFixture) => void, boolean] => [
      `dependency ${status}`,
      (fixture) => {
        terminalAction(fixture).status = status;
      },
      false,
    ],
  ),
  [
    "expected failure exit one",
    (fixture) => {
      const action = terminalAction(fixture);
      action.expectFailure = true;
      action.operations = [{ status: "passed", meta: { type: "task-execution", exitCode: 1 } }];
    },
    false,
  ],
  [
    "target state skipped",
    (fixture) => {
      fixture.report.context.targetStates[terminalAction(fixture).node.params.target] = {
        state: "skipped",
      };
    },
    false,
  ],
  [
    "duplicate action",
    (fixture) => {
      fixture.report.actions.push(structuredClone(terminalAction(fixture)));
    },
    false,
  ],
  [
    "partial actions",
    (fixture) => {
      fixture.report.actions.pop();
    },
    false,
  ],
  [
    "hash operation only",
    (fixture) => {
      terminalAction(fixture).operations = [
        { status: "passed", meta: { type: "hash-generation" } },
      ];
    },
    false,
  ],
  [
    "non-approved leaf cached",
    (fixture) => {
      const action = terminalAction(fixture, "krr:coverage");
      action.status = "cached";
      action.operations = [
        { status: "passed", meta: { type: "hash-generation", hash: "1".repeat(64) } },
        { status: "cached", meta: { type: "task-execution" } },
      ];
    },
    false,
  ],
  [
    "noop is execution",
    (fixture) => {
      const action = fixture.report.actions.find(
        (action) => fixture.contract.tasks[action.node.params.target.slice(4)]?.leaf === null,
      );
      if (!action) throw new Error("noop fixture is missing");
      action.operations = [{ status: "passed", meta: { type: "task-execution", exitCode: 0 } }];
    },
    false,
  ],
  [
    "auxiliary operation tail",
    (fixture) => {
      terminalAction(fixture).operations.push({
        status: "skipped",
        meta: { type: "hash-generation" },
      });
    },
    true,
  ],
  [
    "dependency order one nanosecond",
    (fixture) => {
      const consumer = terminalAction(fixture, "krr:source-static");
      const deps = fixture.contract.tasks["source-static"]?.deps;
      if (!deps) throw new Error("source-static fixture is missing");
      const last = fixture.report.actions
        .filter((action) => deps.includes(action.node.params.target.slice(4)))
        .sort((left, right) => left.finishedAt.localeCompare(right.finishedAt))
        .at(-1);
      if (!last) throw new Error("dependency fixture is missing");
      consumer.startedAt = `${last.finishedAt.slice(0, -9)}${String(BigInt(last.finishedAt.slice(-9)) - 1n).padStart(9, "0")}`;
    },
    false,
  ],
  [
    "invalid calendar day",
    (fixture) => {
      terminalAction(fixture).startedAt = "2026-02-30T00:00:00.000000000";
    },
    false,
  ],
  [
    "interrupted zero engine simulation",
    (fixture) => {
      fixture.report.status = "interrupted";
    },
    false,
  ],
  [
    "R22 interrupted skipped excerpt",
    (fixture) => {
      fixture.report.status = "interrupted";
      fixture.report.context.initialTargets = ["krr:source-static", "krr:fmt-check"];
      fixture.report.context.primaryTargets = ["krr:source-static", "krr:fmt-check"];
      fixture.report.actions = fixture.report.actions
        .slice(0, 8)
        .map((action) => ({ ...action, status: "skipped", operations: [] }));
    },
    false,
  ],
  [
    "wrong report SHA",
    (fixture) => {
      fixture.request.reportSha256 = "0".repeat(64);
    },
    false,
  ],
  [
    "wrong current HEAD",
    (fixture) => {
      fixture.request.headBefore = "0".repeat(40);
      fixture.request.headAfter = "0".repeat(40);
    },
    false,
  ],
  [
    "wrong current authority",
    (fixture) => {
      fixture.request.inputSha256Before["moon.yml"] = "0".repeat(64);
      fixture.request.inputSha256After["moon.yml"] = "0".repeat(64);
    },
    false,
  ],
  [
    "unknown request field",
    (fixture) => {
      Object.assign(fixture.request, { reportPath: "private.html" });
    },
    false,
  ],
  [
    "negative nanoseconds",
    (fixture) => {
      fixture.request.startedNs = "-1";
    },
    false,
  ],
  [
    "forged projection",
    (fixture) => {
      const changed = structuredClone(fixture.contract);
      delete changed.tasks[terminalAction(fixture).node.params.target.slice(4)];
      fixture.request.preflightText = JSON.stringify({
        schema: 1,
        staticContractOnly: true,
        errors: [],
        moonRunContract: changed,
      });
    },
    false,
  ],
];

export { terminalValidationCases };
