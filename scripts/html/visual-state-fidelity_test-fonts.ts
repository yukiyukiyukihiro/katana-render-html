import { describe, expect, test } from "bun:test";
import type { ChromiumFontInstance } from "./chromium-font-trace";
import {
  assertChromeObserverFontFaceBindings,
  selectChromeObserverFontFaces,
} from "./chromium-observer-font-pins";
import { createCatalogStage90ConditionPlan } from "./stage-score-suite";
import { createChromeFontIdentityRequest } from "./visual-state-fidelity";

describe("Chrome font identity request", () => {
  const font = {
    familyName: "Fixture Sans",
    postScriptName: "FixtureSans-Regular",
    glyphCount: 7,
    isCustomFont: true,
  };
  const resource = {
    url: "file:///fixture/font.woff2",
    bodyPath: "/tmp/font.woff2",
    bytesSha256: "a".repeat(64),
  };

  test("preserves the exact planned condition order and physical resource references", () => {
    const request = createChromeFontIdentityRequest(
      [
        { conditionId: "condition-a", selectedFonts: [font], resourceFiles: [resource] },
        { conditionId: "condition-b", selectedFonts: [font], resourceFiles: [] },
      ],
      ["condition-a", "condition-b"],
    );
    expect(request.schema).toBe("krr-chrome-font-identity-request-v1");
    expect(request.captures).toEqual([
      { conditionId: "condition-a", selectedFonts: [font], resourceFiles: [resource] },
      { conditionId: "condition-b", selectedFonts: [font], resourceFiles: [] },
    ]);
  });

  test("covers the complete stage90 plan in its canonical order", () => {
    const plan = createCatalogStage90ConditionPlan();
    const conditionIds = plan.conditions.map((condition) => condition.conditionId);
    const request = createChromeFontIdentityRequest(
      conditionIds.map((conditionId) => ({
        conditionId,
        selectedFonts: [font],
        resourceFiles: [],
      })),
      conditionIds,
    );
    expect(request.captures).toHaveLength(84);
    expect(request.captures.map((capture) => capture.conditionId)).toEqual(conditionIds);
  });

  test.each([
    ["duplicate conditions", ["condition-a", "condition-a"]],
    ["out-of-order conditions", ["condition-b", "condition-a"]],
    ["missing conditions", ["condition-a"]],
  ])("rejects %s", (_label, expectedIds) => {
    expect(() =>
      createChromeFontIdentityRequest(
        [
          { conditionId: "condition-a", selectedFonts: [font], resourceFiles: [] },
          { conditionId: "condition-b", selectedFonts: [font], resourceFiles: [] },
        ],
        expectedIds,
      ),
    ).toThrow(/condition coverage/);
  });

  test.each([
    ["zero glyphs", { ...font, glyphCount: 0 }],
    ["non-integer glyphs", { ...font, glyphCount: 1.5 }],
    ["missing PostScript name", { ...font, postScriptName: "" }],
  ])("rejects a selected font with %s", (_label, selectedFont) => {
    expect(() =>
      createChromeFontIdentityRequest(
        [{ conditionId: "condition-a", selectedFonts: [selectedFont], resourceFiles: [] }],
        ["condition-a"],
      ),
    ).toThrow(/invalid evidence/);
  });

  test.each([
    ["relative body path", { ...resource, bodyPath: "font.woff2" }],
    ["invalid digest", { ...resource, bytesSha256: "not-a-sha" }],
    ["empty URL", { ...resource, url: "" }],
  ])("rejects a resource with %s", (_label, resourceFile) => {
    expect(() =>
      createChromeFontIdentityRequest(
        [{ conditionId: "condition-a", selectedFonts: [font], resourceFiles: [resourceFile] }],
        ["condition-a"],
      ),
    ).toThrow(/invalid evidence/);
  });
});

describe("retained Chrome system font face evidence", () => {
  const selected = {
    familyName: "Proof Sans",
    postScriptName: "ProofSans-Regular",
    isCustomFont: false,
  };
  const instance = {
    processId: 2,
    processRole: "renderer",
    physicalFilePath: "/fixture/proof.ttc",
    physicalFileSHA256: "d".repeat(64),
    physicalFaceTtcIndex: 1,
    postScriptName: selected.postScriptName,
    fvarTablePresent: false,
    axes: [],
    coordinates: [],
    paintSerials: [1],
    join: { retainedPaintCount: 1, strikeCacheCount: 1, scalerFontCount: 1 },
  } satisfies ChromiumFontInstance;

  test("uses one verified physical identity even when represented in multiple renderer records", () => {
    const faces = selectChromeObserverFontFaces(
      [selected],
      [instance, { ...instance, processId: 3 }],
    );
    expect(faces).toEqual([
      {
        postScriptName: selected.postScriptName,
        filePath: instance.physicalFilePath,
        fileSha256: instance.physicalFileSHA256,
        faceIndex: instance.physicalFaceTtcIndex,
      },
    ]);
    expect(
      selectChromeObserverFontFaces([{ ...selected, isCustomFont: true }], [instance]),
    ).toEqual([]);
    expect(selectChromeObserverFontFaces([selected, selected], [instance])).toEqual([]);
    expect(
      selectChromeObserverFontFaces(
        [selected],
        [instance, { ...instance, physicalFilePath: "/fixture/other.ttc" }],
      ),
    ).toEqual([]);
  });

  test("revalidates the request against the retained trace and binds any fallback response", () => {
    const trace = { traceSha256: "a".repeat(64), sessionId: "fixture", instances: [instance] };
    const faces = selectChromeObserverFontFaces([selected], trace.instances);
    const font = {
      scope: "capture",
      family: selected.familyName,
      source:
        "Chrome CDP fixture; Chrome retained font observation; exact PostScript-name match; physical file SHA and face index verified",
      filePath: "/fixture/proof.ttc",
      fileSha256: instance.physicalFileSHA256,
      faceIndex: instance.physicalFaceTtcIndex,
    };
    expect(() =>
      assertChromeObserverFontFaceBindings(faces, [selected], trace, [font]),
    ).not.toThrow();
    expect(() =>
      assertChromeObserverFontFaceBindings(faces, [selected], undefined, [font]),
    ).toThrow(/retained trace/);
    expect(() =>
      assertChromeObserverFontFaceBindings(undefined, [selected], trace, [font]),
    ).toThrow(/selected physical face/);
    expect(() =>
      assertChromeObserverFontFaceBindings(faces, [selected], trace, [{ ...font, faceIndex: 2 }]),
    ).toThrow(/selected physical face/);
    const forgedName = "Unobserved-NamedInstance";
    expect(() =>
      assertChromeObserverFontFaceBindings(
        faces.map((face) => ({ ...face, postScriptName: forgedName })),
        [{ ...selected, postScriptName: forgedName }],
        trace,
        [font],
      ),
    ).toThrow(/retained trace/);
  });
});
