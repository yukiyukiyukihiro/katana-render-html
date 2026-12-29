import { describe, expect, test } from "bun:test";
import { sourceCode } from "./harness-contract-graph";
import {
  nativeWidthFactsCaller,
  nativeWidthFactsRead,
  nativeWidthFactsSource,
} from "./harness-suite-fixture-width";
import { nativeWidthFactsCallMutations } from "./harness-suite-fixture-width-call";

describe("fixed native artifact and Python collector bindings", () => {
  test.each(nativeWidthFactsCallMutations)(
    "NativeWidth facts route rejects %s",
    (_name, before, after) => {
      expect(nativeWidthFactsSource).toContain(before);
      const changed = nativeWidthFactsSource.replace(before, after);
      expect(changed).not.toBe(nativeWidthFactsSource);
      expect(
        sourceCode(changed, { name: nativeWidthFactsCaller, read: nativeWidthFactsRead }),
      ).toContain("!unresolved-executable");
    },
  );
});
