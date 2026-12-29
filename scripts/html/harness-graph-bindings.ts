export interface ExecutionGraph {
  local: Set<string>;
  ci: Set<string>;
  errors: string[];
  localRecipes?: Set<string>;
  ciRecipes?: Set<string>;
  unitExecutableBindings?: Array<UnitExecutableBinding & { lane: "local" | "ci" }>;
  externalToolBindings?: Array<ExternalToolBinding & { lane: "local" | "ci" }>;
  nativeConsumerBindings?: Array<NativeConsumerBinding & { lane: "local" | "ci" }>;
}

export interface NativeConsumerBinding {
  proofKind: "source-ownership-classification";
  artifactVerified: false;
  executionVerified: false;
  caller: string;
  callerSourceSha256: string;
  function: string;
  argvClass: "html-feature-lib-test" | "html-toc-lib-test" | "html-fidelity-example";
  swcVersion: string;
  manifest: string;
  entrypoint: string;
  expectedProducerSources: Array<{ path: string; sourceSha256: string }>;
}

export interface ExternalToolRequest {
  kind: "typescript-bootstrap";
  caller: string;
  target: string;
  executable: "process.execPath";
  argvClass: "typescript-show-config-safe-project";
  callerSourceSha256: string;
  callerAstSha256: string;
  swcVersion: string;
}

export interface ExternalToolBinding extends ExternalToolRequest {
  packageName: "typescript";
  packageVersion: "7.0.2";
  verification: "observed-local-pins";
  artifactVerified: false;
  inputPins: Array<{ name: string; physicalPath: string; sha256: string }>;
  runtime: { kind: "bun"; version: "1.4.5"; path: string; sha256: string };
  lockIdentities: Array<{
    name: string;
    version: string;
    defaultRegistry: boolean;
    integrity: string;
  }>;
}

export type ExternalToolResolver = (
  request: ExternalToolRequest,
) => ExternalToolBinding | undefined;

export interface UnitExecutableBinding {
  proofKind: "reviewed-canonical-unit-source";
  artifactVerified: false;
  caller: string;
  callerSourceSha256: string;
  callerAstSha256: string;
  wrapper: string;
  wrapperSourceSha256: string;
  wrapperAstSha256: string;
  swcVersion: string;
  executions: Array<
    | { kind: "unit-self-runtime-version"; executable: "process.execPath"; argv: ["--version"] }
    | {
        kind: "unit-known-absent-temp-path";
        executable: "streamFixture().missingBinary";
        argv: [[], ["--version"]];
      }
    | {
        kind: "unit-self-runtime-temp-environment";
        executable: "process.execPath";
        argv: ["-e", "childProgram"];
        temporaryDirectory: "tempRoots.entries().tempRoot";
      }
    | {
        kind: "unit-runtime-asset-compressor-cli";
        executable: "process.execPath";
        script: "scripts/runtime-assets/runtime-package-asset-compressor.ts";
        argv: [
          ["--write", "--zenuml-only"],
          ["--zenuml-only", "--check"],
          ["--check", "--zenuml-only"],
        ];
        cwd: "temporaryRoot()";
        stdio: { stdout: "pipe"; stderr: "pipe" };
      }
  >;
}

interface SourceCodeContext {
  name: string;
  importer?: string;
  importerSource?: string;
  read: (name: string) => string | undefined;
  onUnitBinding?: (binding: UnitExecutableBinding) => void;
  onNativeConsumerBinding?: (binding: NativeConsumerBinding) => void;
  resolveExternalTool?: ExternalToolResolver;
  onExternalToolBinding?: (binding: ExternalToolBinding) => void;
}

export type ManagedCodeResolver = (reference: string, importer: string | undefined) => string;

export type { SourceCodeContext };
