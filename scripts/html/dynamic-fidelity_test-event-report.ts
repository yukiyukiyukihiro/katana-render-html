import type { JsonValue } from "./dynamic-state";
import { sha256File } from "./reference-capture";

export function scriptRealEventsEvidence(
  fixture: string,
  expectedState: JsonValue,
  includeContentHeight: boolean,
): { initial: JsonValue; shifted: JsonValue; evidence: Record<string, JsonValue> } {
  const initial = { result: "", key: "" };
  const shifted = { result: "", key: "Shift" };
  const pointerTrace = (targetNodeId: number, base: number): JsonValue[] =>
    ["move", "down", "up"].map((kind, index) => {
      const frame = (generation: number): Record<string, JsonValue> => ({
        generation,
        scrollY: 0,
        ...(includeContentHeight ? { contentHeight: 900 } : {}),
      });
      return {
        kind,
        targetNodeId,
        x: base,
        y: base,
        preFrame: frame(1 + index),
        postFrame: frame(2 + index),
      };
    });
  const evidence: Record<string, JsonValue> = {
    schema: "krr-html84-operation-evidence-v1",
    kind: "script-real-events",
    status: "observed",
    sourceSha256Before: sha256File(fixture),
    sourceSha256After: sha256File(fixture),
    preFrame: { generation: 1, scrollY: 0 },
    postFrame: { generation: 8, scrollY: 0 },
    target: { selector: "#field", nodeId: 2, visible: true },
    state: { before: initial, after: expectedState },
    steps: [
      ...pointerTrace(2, 20),
      { kind: "text", targetNodeId: 2, text: "入力", stateBefore: initial, stateAfter: initial },
      {
        kind: "key_down",
        targetNodeId: 2,
        key: "Shift",
        stateBefore: initial,
        stateAfter: shifted,
      },
      {
        kind: "key_up",
        targetNodeId: 2,
        key: "Shift",
        stateBefore: shifted,
        stateAfter: shifted,
      },
      ...pointerTrace(4, 40),
    ],
    delivery: "session-load",
    events: [
      {
        type: "focus",
        targetNodeId: 2,
        focused: true,
        stateBefore: initial,
        stateAfter: initial,
      },
      { type: "input", targetNodeId: 2, stateBefore: initial, stateAfter: initial },
      {
        type: "keydown",
        targetNodeId: 2,
        key: "Shift",
        stateBefore: initial,
        stateAfter: shifted,
      },
      { type: "keyup", targetNodeId: 2, key: "Shift", stateBefore: shifted, stateAfter: shifted },
      { type: "click", targetNodeId: 4, stateBefore: shifted, stateAfter: expectedState },
      { type: "submit", targetNodeId: 3, stateBefore: shifted, stateAfter: expectedState },
    ],
  };
  return { initial, shifted, evidence };
}
