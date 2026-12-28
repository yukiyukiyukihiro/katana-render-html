import type { DynamicViewport, JsonValue } from "./dynamic-state";

interface KrrDynamicCaptureIdentity {
  schema: "krr-html84-raw-condition-v1";
  conditionId: string;
  caseId: string;
  state: string;
  operationKind: string;
  executionNonce: string;
  htmlSha256: string;
  binarySha256: string;
  viewport: DynamicViewport & { scale: number };
}

export type KrrDynamicCapture = KrrDynamicCaptureIdentity &
  (
    | {
        status: "observed";
        capturePath: string;
        captureSha256: string;
        stateValue: JsonValue;
        operationEvidence: Record<string, JsonValue>;
        frame: { generation: number; contentHeight: number; scrollY: number };
        targetVisible: true;
        resourceProvenance: { inventoryComplete: true; requests: JsonValue[] };
        fontProvenance: JsonValue[];
      }
    | {
        status: "unknown";
        unknownReason: string;
        stateValue?: JsonValue;
        capturePath?: string;
        captureSha256?: string;
        operationEvidence: Record<string, JsonValue>;
        diagnosticOperationEvidence?: Record<string, JsonValue>;
        observedOperationEvidence?: Record<string, JsonValue>;
        frame?: { generation: number; contentHeight?: number; scrollY?: number };
        geometry?: JsonValue[];
        targetVisible?: boolean;
        resourceProvenance?: JsonValue;
        fontProvenance?: JsonValue[];
      }
  );
