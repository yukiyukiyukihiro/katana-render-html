import { setDefaultTimeout } from "bun:test";
import { REPOSITORY_GRAPH_TEST_TIMEOUT_MS } from "./harness-suite-fixture-timeout";

setDefaultTimeout(REPOSITORY_GRAPH_TEST_TIMEOUT_MS);
