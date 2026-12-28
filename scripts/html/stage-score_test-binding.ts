import { describe, expect, test } from "bun:test";
import fs from "node:fs";
import path from "node:path";
import type { JsonValue } from "./dynamic-state";
import { sha256File } from "./reference-capture";
import { assertStrictStage90Manifest } from "./stage-score";
import { bindingFixture } from "./stage-score_test-binding-fixture";

describe("stage score contract", () => {
  test("strict binder recomputes pixels and requires operation evidence", () => {
    const { temporary, png, evidencePath, evidence, image, manifest, trusted } = bindingFixture();
    try {
      expect(() =>
        assertStrictStage90Manifest(manifest as JsonValue, trusted as JsonValue),
      ).not.toThrow();
      const tinyPng = path.join(temporary, "reference-1x1.png");
      const tinyResult = Bun.spawnSync(["magick", "-size", "1x1", "xc:white", tinyPng]);
      expect(tinyResult.exitCode).toBe(0);
      const tinyImage = {
        ...image,
        referencePath: tinyPng,
        referenceSha256: sha256File(tinyPng),
        candidatePath: tinyPng,
        candidateSha256: sha256File(tinyPng),
      };
      expect(() =>
        assertStrictStage90Manifest(
          { ...manifest, images: [tinyImage] } as JsonValue,
          { ...trusted, images: [tinyImage] } as JsonValue,
        ),
      ).toThrow("dimensions differ from viewport");
      const state = { ready: true, text: "done", items: ["a", "b"] };
      const stateEvidence = {
        ...evidence,
        kind: "state",
        observedState: state,
      };
      fs.writeFileSync(evidencePath, JSON.stringify(stateEvidence));
      const stateImage = {
        ...image,
        kind: "state",
        expectedState: state,
        operationEvidenceSha256: sha256File(evidencePath),
      };
      expect(() =>
        assertStrictStage90Manifest(
          { ...manifest, images: [stateImage] } as JsonValue,
          { ...trusted, images: [stateImage] } as JsonValue,
        ),
      ).not.toThrow();
      fs.writeFileSync(
        evidencePath,
        JSON.stringify({ ...stateEvidence, observedState: { ...state, ready: false } }),
      );
      expect(() =>
        assertStrictStage90Manifest(
          {
            ...manifest,
            images: [{ ...stateImage, operationEvidenceSha256: sha256File(evidencePath) }],
          } as JsonValue,
          { ...trusted, images: [stateImage] } as JsonValue,
        ),
      ).toThrow("dynamic state mismatch");
      expect(() =>
        assertStrictStage90Manifest(
          { ...manifest, images: [] } as JsonValue,
          { ...trusted, images: [] } as JsonValue,
        ),
      ).toThrow("coverage");
      expect(() =>
        assertStrictStage90Manifest(
          JSON.parse(JSON.stringify({ ...manifest, performance: undefined })) as JsonValue,
          JSON.parse(JSON.stringify({ ...trusted, performance: undefined })) as JsonValue,
        ),
      ).toThrow("profile");
      expect(() =>
        assertStrictStage90Manifest(
          {
            ...manifest,
            images: [{ ...image, viewport: { width: 960, height: 100, scale: 1 } }],
          } as JsonValue,
          trusted as JsonValue,
        ),
      ).toThrow("contract");
      const swappedPath = path.join(temporary, "basic-11-japanese-labels.png");
      const swapped = Bun.spawnSync([
        "git",
        "--no-replace-objects",
        "show",
        "805d199265c015b515af11f3e5db640a59203d04:tests/fixtures/drawio/representative/official/basic-11-japanese-labels.png",
      ]);
      expect(swapped.exitCode).toBe(0);
      fs.writeFileSync(swappedPath, swapped.stdout);
      expect(() =>
        assertStrictStage90Manifest(
          {
            ...manifest,
            images: [
              { ...image, candidatePath: swappedPath, candidateSha256: sha256File(swappedPath) },
            ],
          } as JsonValue,
          trusted as JsonValue,
        ),
      ).toThrow("trusted image");
      const linkedDirectory = path.join(temporary, "linked");
      fs.symlinkSync(path.dirname(png), linkedDirectory);
      expect(() =>
        assertStrictStage90Manifest(
          {
            ...manifest,
            images: [{ ...image, candidatePath: path.join(linkedDirectory, path.basename(png)) }],
          } as JsonValue,
          trusted as JsonValue,
        ),
      ).toThrow("symlinked");
      fs.writeFileSync(
        evidencePath,
        JSON.stringify({ ...evidence, viewport: { width: 960, height: 100, scale: 1 } }),
      );
      expect(() =>
        assertStrictStage90Manifest(
          {
            ...manifest,
            images: [{ ...image, operationEvidenceSha256: sha256File(evidencePath) }],
          } as JsonValue,
          trusted as JsonValue,
        ),
      ).toThrow("identity");
      fs.writeFileSync(evidencePath, JSON.stringify({ ...evidence, observedHash: "#other" }));
      expect(() =>
        assertStrictStage90Manifest(
          {
            ...manifest,
            images: [{ ...image, operationEvidenceSha256: sha256File(evidencePath) }],
          } as JsonValue,
          trusted as JsonValue,
        ),
      ).toThrow("identity");
      fs.writeFileSync(evidencePath, JSON.stringify({ ...evidence, targetVisible: false }));
      expect(() =>
        assertStrictStage90Manifest(manifest as JsonValue, trusted as JsonValue),
      ).toThrow("operation evidence changed");
    } finally {
      fs.rmSync(temporary, { recursive: true, force: true });
    }
  });
});
