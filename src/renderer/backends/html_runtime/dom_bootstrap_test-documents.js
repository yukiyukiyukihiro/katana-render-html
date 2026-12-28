/** @typedef {import("./dom_bootstrap_test-source.js").ImageFixture} ImageFixture */
/** @typedef {import("./dom_bootstrap_test-source.js").FrameFixture} FrameFixture */

import { expect, test } from "bun:test";
import { createDocumentWindowLoadDispatcher } from "./dom_bootstrap_test-resources.js";
import {
  dispatchLocalFrame,
  dispatchPendingImages,
  dispatchPendingLocalFrames,
  lifecycleCheckpoint,
} from "./dom_bootstrap_test-source.js";

export const createWindowLoadDispatcher = (
  /** @type {ImageFixture[]} */ images,
  /** @type {string[]} */ calls,
  /** @type {FrameFixture[]} */ frames = [],
  /** @type {{resolve: () => unknown}} */ pagePromise = Promise,
  checkpoint = Promise.resolve.bind(Promise),
) => {
  const document = {
    body: null,
    querySelectorAll(/** @type {string} */ selector) {
      if (selector === "img") return images;
      if (selector === "iframe") return frames;
      return [];
    },
  };
  const dispatchPending = createPendingImageDispatcher(
    document,
    (/** @type {ImageFixture} */ image) => {
      const source = image.getAttribute("src");
      const eventType = source === "broken" ? "error" : "load";
      image.dispatchEvent(new Event(eventType));
      return source;
    },
    pagePromise,
    checkpoint,
  );
  const dispatchFrames = createPendingLocalFrameDispatcher(document, pagePromise, checkpoint);
  const dispatch = createDocumentWindowLoadDispatcher(
    document,
    calls,
    dispatchPending,
    dispatchFrames,
    pagePromise,
    checkpoint,
    (image) => {
      const source = image.getAttribute("src");
      image.dispatchEvent(new Event("load"));
      return source;
    },
  );
  return dispatch;
};

export const createPendingImageDispatcher = (
  /** @type {object} */ document,
  /** @type {(image: ImageFixture) => string | null} */ dispatchImage,
  /** @type {{resolve: () => unknown}} */ pagePromise = Promise,
  checkpoint = Promise.resolve.bind(Promise),
) =>
  new Function(
    "document",
    "Promise",
    "__krrLifecycleCheckpoint",
    "__krrDispatchImageLoad",
    `${dispatchPendingImages}\nreturn __krrDispatchPendingImages;`,
  )(document, pagePromise, checkpoint, dispatchImage);

export const createPendingLocalFrameDispatcher = (
  /** @type {object} */ document,
  /** @type {{resolve: () => unknown}} */ pagePromise = Promise,
  checkpoint = Promise.resolve.bind(Promise),
) =>
  new Function(
    "document",
    "Promise",
    "__krrLifecycleCheckpoint",
    `${dispatchLocalFrame}\n${dispatchPendingLocalFrames}\nreturn __krrDispatchPendingLocalFrames;`,
  )(document, pagePromise, checkpoint);

test("空iframe再走査はページ側Promise置換に依存しない", async () => {
  expect(lifecycleCheckpoint).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  const pagePromise = {
    resolve() {
      calls.push("page-promise");
      return Promise.resolve();
    },
  };
  const document = { querySelectorAll: () => [] };
  const dispatch = createPendingLocalFrameDispatcher(document, pagePromise, () => {
    calls.push("lifecycle-checkpoint");
    return Promise.resolve();
  });

  await dispatch(document);
  expect(calls).toEqual(["lifecycle-checkpoint", "lifecycle-checkpoint"]);
});
