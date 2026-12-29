/** @typedef {import("./dom_bootstrap_test-source.js").ImageFixture} ImageFixture */

import { expect, test } from "bun:test";
import {
  createPendingImageDispatcher,
  createPendingLocalFrameDispatcher,
} from "./dom_bootstrap_test-documents.js";
import { dispatchWindowLoad } from "./dom_bootstrap_test-source.js";

/** @param {object} document @param {string[]} calls
 * @param {(document: object) => Promise<unknown>} dispatchPending
 * @param {(document: object) => Promise<unknown>} dispatchFrames
 * @param {{resolve: () => unknown}} pagePromise
 * @param {() => Promise<unknown>} checkpoint
 * @param {(image: ImageFixture) => unknown} dispatchImage */
export const createDocumentWindowLoadDispatcher = (
  document,
  calls,
  dispatchPending,
  dispatchFrames,
  pagePromise,
  checkpoint,
  dispatchImage,
) => {
  const pageGlobal = {};
  return new Function(
    "globalThis",
    "document",
    "window",
    "Event",
    "Promise",
    "__krrLifecycleCheckpoint",
    "__krrRouteWindowLoadElement",
    "__krrElement",
    "__krrNativeDom",
    "__krrImageLoadEventType",
    "__krrDispatchImageLoad",
    "__krrDispatchPendingImages",
    "__krrDispatchPendingLocalFrames",
    "__krrDocumentReadyState",
    "__krrDispatchDocumentReadyStateChange",
    "__krrDispatchElementReadyStateChange",
    "__krrThrowReadyStateListenerError",
    `${dispatchWindowLoad}\nreturn globalThis.__krrDispatchWindowLoad;`,
  )(
    pageGlobal,
    document,
    { dispatchEvent: () => calls.push("window") },
    class Event {
      constructor(/** @type {string} */ type) {
        this.type = type;
      }
    },
    pagePromise,
    checkpoint,
    () => false,
    () => null,
    () => null,
    () => "load",
    dispatchImage,
    dispatchPending,
    dispatchFrames,
    "interactive",
    () => {},
    () => {},
    () => {},
  );
};

test("resource eventがqueueMicrotaskを登録した後にWindow loadをdispatchする", async () => {
  expect(dispatchWindowLoad).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  const image = {
    getAttribute: () => "valid",
    dispatchEvent() {
      calls.push("resource");
      queueMicrotask(() => calls.push("microtask"));
    },
  };
  const body = null;
  const document = {
    body,
    querySelectorAll(/** @type {string} */ selector) {
      return selector === "img" ? [image] : [];
    },
  };
  const dispatchPending = createPendingImageDispatcher(
    document,
    (/** @type {ImageFixture} */ target) => {
      const source = target.getAttribute("src");
      target.dispatchEvent(new Event("load"));
      return source;
    },
  );
  const dispatchFrames = createPendingLocalFrameDispatcher(document);
  const dispatch = createDocumentWindowLoadDispatcher(
    document,
    calls,
    dispatchPending,
    dispatchFrames,
    Promise,
    Promise.resolve.bind(Promise),
    (target) => target.dispatchEvent(new Event("load")),
  );

  await dispatch();
  expect(calls).toEqual(["resource", "microtask", "window"]);
});
