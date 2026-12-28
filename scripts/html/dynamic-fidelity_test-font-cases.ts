import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { assertCoreTextPostScriptOrder, validateFontProvenance } from "./coretext-font-provenance";
import {
  CORETEXT_TEST_AXIS_DEFAULT,
  CORETEXT_TEST_AXIS_ID,
  CORETEXT_TEST_AXIS_MAXIMUM,
  CORETEXT_TEST_AXIS_MINIMUM,
  CORETEXT_TEST_AXIS_OUT_OF_RANGE,
  CORETEXT_TEST_U32_OVERFLOW,
  withDynamicFixture,
} from "./dynamic-fidelity_test-catalog";
import type { JsonValue } from "./dynamic-state";

describe("CoreText font provenance", () => {
  test("accepts legacy physical faces and strictly validates descriptor bounds and paths", async () => {
    await withDynamicFixture((_fixture, directory) => {
      const fontPath = path.join(directory, "font.bin");
      fs.writeFileSync(fontPath, "font bytes");
      const legacy = coreTextFace(fontPath);
      delete legacy.coreTextDescriptor;
      expect(validateFontProvenance([legacy])).toHaveLength(1);
      expect(validateFontProvenance([{ ...legacy, selectedNodeId: null }])).toHaveLength(1);
      for (const nodeId of [null, 0, -1])
        expect(() =>
          validateFontProvenance([{ ...legacy, scope: "node", selectedNodeId: nodeId }]),
        ).toThrow();
      const valid = coreTextFace(fontPath);
      expect(validateFontProvenance([valid])[0]?.coreTextDescriptor?.postScriptName).toBe(
        "Fixture-Regular",
      );
      for (const mutation of invalidCoreTextDescriptors(fontPath, directory))
        expect(() => validateFontProvenance([mutation])).toThrow();
    });
  });

  test("binds descriptor PostScript names to the selected-font order", async () => {
    await withDynamicFixture((_fixture, directory) => {
      const fontPath = path.join(directory, "font.bin");
      fs.writeFileSync(fontPath, "font bytes");
      const faces = [coreTextFace(fontPath), coreTextFace(fontPath, "Fixture-Italic")];
      const validated = validateFontProvenance(faces);
      expect(() =>
        assertCoreTextPostScriptOrder(validated, ["Fixture-Regular", "Fixture-Italic"]),
      ).not.toThrow();
      expect(() =>
        assertCoreTextPostScriptOrder(validated, ["Fixture-Italic", "Fixture-Regular"]),
      ).toThrow(/ordered selected-font request/);
      const legacy = validateFontProvenance(
        faces.map((face) => {
          const copy = { ...face };
          delete copy.coreTextDescriptor;
          return copy;
        }),
      );
      expect(() =>
        assertCoreTextPostScriptOrder(legacy, ["Legacy-Regular", "Legacy-Italic"]),
      ).not.toThrow();
    });
  });
});

type CoreTextTestFace = Record<string, JsonValue> & { coreTextDescriptor?: JsonValue };

function coreTextFace(fontPath: string, postScriptName = "Fixture-Regular"): CoreTextTestFace {
  const canonicalPath = fs.realpathSync(fontPath);
  return {
    family: "Fixture Sans",
    scope: "capture",
    source: "CoreText physical descriptor",
    filePath: canonicalPath,
    fileSha256: createHash("sha256").update(fs.readFileSync(fontPath)).digest("hex"),
    faceIndex: 0,
    selected: true,
    fileBytesVerified: true,
    coreTextDescriptor: {
      urlPath: canonicalPath,
      postScriptName,
      variationAxes: [
        {
          identifier: CORETEXT_TEST_AXIS_ID,
          minimumValue: CORETEXT_TEST_AXIS_MINIMUM,
          maximumValue: CORETEXT_TEST_AXIS_MAXIMUM,
          defaultValue: CORETEXT_TEST_AXIS_DEFAULT,
        },
      ],
      variationCoordinates: [
        { identifier: CORETEXT_TEST_AXIS_ID, value: CORETEXT_TEST_AXIS_DEFAULT },
      ],
    },
  };
}

function invalidCoreTextDescriptors(
  fontPath: string,
  directory: string,
): Record<string, JsonValue>[] {
  const face = coreTextFace(fontPath);
  const descriptor = face.coreTextDescriptor as Record<string, JsonValue>;
  const axis = (descriptor.variationAxes as JsonValue[])[0] as Record<string, JsonValue>;
  const coordinate = (descriptor.variationCoordinates as JsonValue[])[0] as Record<
    string,
    JsonValue
  >;
  const otherPath = path.join(directory, "other-font.bin");
  fs.writeFileSync(otherPath, "other bytes");
  const canonicalOtherPath = fs.realpathSync(otherPath);
  return [
    { ...face, coreTextDescriptor: { ...descriptor, extra: true } },
    { ...face, coreTextDescriptor: { ...descriptor, urlPath: "relative/font.ttf" } },
    { ...face, coreTextDescriptor: { ...descriptor, urlPath: canonicalOtherPath } },
    { ...face, coreTextDescriptor: { ...descriptor, variationAxes: [] } },
    { ...face, coreTextDescriptor: { ...descriptor, variationCoordinates: [] } },
    { ...face, coreTextDescriptor: { ...descriptor, variationAxes: [axis, axis] } },
    {
      ...face,
      coreTextDescriptor: { ...descriptor, variationCoordinates: [coordinate, coordinate] },
    },
    {
      ...face,
      coreTextDescriptor: {
        ...descriptor,
        variationAxes: [{ ...axis, identifier: CORETEXT_TEST_U32_OVERFLOW }],
      },
    },
    {
      ...face,
      coreTextDescriptor: {
        ...descriptor,
        variationAxes: [{ ...axis, extra: true }],
      },
    },
    {
      ...face,
      coreTextDescriptor: {
        ...descriptor,
        variationAxes: [{ ...axis, minimumValue: CORETEXT_TEST_AXIS_OUT_OF_RANGE }],
      },
    },
    {
      ...face,
      coreTextDescriptor: {
        ...descriptor,
        variationAxes: [{ ...axis, defaultValue: CORETEXT_TEST_AXIS_OUT_OF_RANGE }],
      },
    },
    {
      ...face,
      coreTextDescriptor: {
        ...descriptor,
        variationCoordinates: [{ identifier: 1, value: CORETEXT_TEST_AXIS_DEFAULT }],
      },
    },
    {
      ...face,
      coreTextDescriptor: {
        ...descriptor,
        variationCoordinates: [{ ...coordinate, value: CORETEXT_TEST_AXIS_OUT_OF_RANGE }],
      },
    },
    {
      ...face,
      coreTextDescriptor: {
        ...descriptor,
        variationAxes: [{ ...axis, maximumValue: Number.POSITIVE_INFINITY }],
      },
    },
  ];
}
