import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import {
  chromeFontTextNodeIds,
  copyCatalogStage90Receipt,
  INPUT_STATE_OPERATIONS,
} from "./visual-state-fidelity";

describe("catalog stage90 resume receipts", () => {
  test("copies the prior unknown receipt exclusively and rejects tampered bytes", () => {
    const directory = fs.mkdtempSync(path.resolve("tmp/catalog-stage90-resume-test-"));
    try {
      const sourcePath = path.join(directory, "prior-unknown.json");
      const destinationPath = path.join(directory, "fresh-unknown.json");
      const original = Buffer.from('{"status":"unknown"}\n');
      fs.writeFileSync(sourcePath, original);
      const originalSha256 = createHash("sha256").update(original).digest("hex");
      expect(copyCatalogStage90Receipt(sourcePath, destinationPath, originalSha256)).toBe(
        originalSha256,
      );
      expect(fs.readFileSync(destinationPath)).toEqual(original);

      fs.writeFileSync(sourcePath, Buffer.from('{"status":"tampered"}\n'));
      expect(() =>
        copyCatalogStage90Receipt(
          sourcePath,
          path.join(directory, "tampered-copy.json"),
          originalSha256,
        ),
      ).toThrow(/receipt changed/);
      expect(fs.readFileSync(destinationPath)).toEqual(original);
    } finally {
      fs.rmSync(directory, { recursive: true, force: true });
    }
  });
});

describe("Chrome rendered text inventory", () => {
  test("visits deep text, pseudo content, shadow trees and frame documents once", () => {
    const text = { nodeId: 7, nodeType: 3 };
    const root = {
      nodeId: 1,
      nodeType: 9,
      children: [
        {
          nodeId: 2,
          nodeType: 1,
          children: [
            { nodeId: 3, nodeType: 1, children: [{ nodeId: 4, nodeType: 1, children: [text] }] },
          ],
          shadowRoots: [{ nodeId: 5, nodeType: 11, children: [{ nodeId: 8, nodeType: 3 }] }],
          pseudoElements: [
            { nodeId: 6, nodeType: 1, children: [text, { nodeId: 9, nodeType: 3 }] },
          ],
          contentDocument: { nodeId: 10, nodeType: 9, children: [{ nodeId: 11, nodeType: 3 }] },
          templateContent: { nodeId: 12, nodeType: 11, children: [{ nodeId: 13, nodeType: 3 }] },
        },
      ],
    };
    expect(chromeFontTextNodeIds(root)).toEqual([7, 8, 9, 11, 13]);
    expect(() => chromeFontTextNodeIds({ nodeId: 0, nodeType: 3 })).toThrow(/live DOM identity/);
  });
});

describe("input-state visual operation coverage", () => {
  test("covers every catalog boundary state with an executable operation", () => {
    expect(INPUT_STATE_OPERATIONS).toEqual([
      "empty",
      "filled",
      "selected",
      "expanded",
      "disabled",
      "focus-visible",
    ]);
  });
});
