/** @typedef {import("./dom_bootstrap_test-source.js").MutationObserverConstructor} MutationObserverConstructor */

import {
  elementChildrenGetter,
  elementChildrenImplementation,
  elementChildrenIndexedItemImplementation,
  mutationObserverImplementation,
  mutationWrapper,
} from "./dom_bootstrap_test-source.js";

export const installMutationObserverHarness = () => {
  const parents = new Map([["child", "root"]]);
  /** @type {string[]} */
  const operations = [];
  /** @type {unknown[][]} */
  const nativeArguments = [];
  /** @param {string} operation @param {unknown} nodeId */
  const nativeMutationFailure = (operation, nodeId) => {
    if (nodeId === "native-error" || (nodeId === "mutation-error" && operation !== "eventPath"))
      return Object.assign(new Error("native failure"), { name: "KrrNativeDomError" });
    return nodeId === "unknown-error" ? new Error("unexpected failure") : null;
  };
  /** @param {unknown} nodeId */
  const nativeEventPath = (nodeId) => {
    const path = [String(nodeId)];
    while (true) {
      const current = path.at(-1);
      if (current === undefined) break;
      const parent = parents.get(current);
      if (parent === undefined) break;
      path.push(parent);
    }
    return path;
  };
  /** @type {(operation: string, nodeId: unknown, ...args: unknown[]) => unknown} */
  const nativeMutation = (operation, nodeId, ...args) => {
    operations.push(operation);
    nativeArguments.push([operation, nodeId, ...args]);
    const failure = nativeMutationFailure(operation, nodeId);
    if (failure) throw failure;
    if (operation === "eventPath") return nativeEventPath(nodeId);
    if (operation === "remove") parents.delete(String(nodeId));
    return "native-result";
  };
  const pageGlobal = {
    __krr_dom: nativeMutation,
  };
  /** @param {string} nodeId */
  const element = (nodeId) => ({ __krrNodeId: nodeId });
  const install = new Function(
    "globalThis",
    "__krrElement",
    "operations",
    "nativeArguments",
    `${mutationWrapper}\nconst earlyResult = __krrNativeDom("setAttribute", "root", "title", "early");\n${mutationObserverImplementation}\nreturn {nativeDom: __krrNativeDom, MutationObserver: globalThis.MutationObserver, earlyResult, operations, nativeArguments};`,
  );
  return /** @type {{nativeDom: (...args: unknown[]) => unknown, MutationObserver: MutationObserverConstructor, earlyResult: unknown, operations: string[], nativeArguments: unknown[][]}} */ (
    install(pageGlobal, element, operations, nativeArguments)
  );
};

export const installElementChildrenHarness = () => {
  let revision = 0;
  const childIds = new Map([["parent", ["first", "second"]]]);
  const attributes = new Map([
    [
      "first",
      new Map([
        ["id", "duplicate"],
        ["name", "first-name"],
      ]),
    ],
    ["second", new Map([["name", "duplicate"]])],
  ]);
  const wrappers = new Map();
  const nativeDom = (
    /** @type {string} */ operation,
    /** @type {string} */ nodeId,
    /** @type {string} */ name,
  ) => {
    if (operation === "treeRevision") return String(revision);
    if (operation === "elementChildren") return [...(childIds.get(nodeId) ?? [])];
    if (operation === "getAttribute") return attributes.get(nodeId)?.get(name) ?? null;
    throw new Error(`unexpected native operation: ${operation}`);
  };
  const element = (/** @type {string} */ nodeId) => {
    const existing = wrappers.get(nodeId);
    if (existing) return existing;
    const wrapper = {
      __krrNodeId: nodeId,
      get id() {
        return nativeDom("getAttribute", nodeId, "id") ?? "";
      },
      getAttribute(/** @type {string} */ name) {
        return nativeDom("getAttribute", nodeId, name);
      },
    };
    wrappers.set(nodeId, wrapper);
    return wrapper;
  };
  const childrenFor = new Function(
    "__krrNativeDom",
    "__krrElement",
    `const __krrElementChildrenCollections = new WeakMap();\n${elementChildrenIndexedItemImplementation}\n${elementChildrenImplementation}\nreturn __krrElementChildren;`,
  )(nativeDom, element);
  const elementPrototype = new Function(
    "__krrElementChildren",
    `return ({${elementChildrenGetter}});`,
  )(childrenFor);
  const parent = Object.assign(Object.create(elementPrototype), { __krrNodeId: "parent" });
  return {
    parent,
    element,
    childIds,
    attributes,
    bumpRevision: () => {
      revision += 1;
    },
  };
};
