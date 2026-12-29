import fs from "node:fs";

const nativeUnitCaller = "scripts/mermaid/native-cli-process_test.ts";

const nativeUnitWrapper = "scripts/mermaid/native-cli-process.ts";

function actualNativeUnitSources() {
  return {
    caller: fs.readFileSync(nativeUnitCaller, "utf8"),
    wrapper: fs.readFileSync(nativeUnitWrapper, "utf8"),
  };
}

export { actualNativeUnitSources, nativeUnitCaller, nativeUnitWrapper };
