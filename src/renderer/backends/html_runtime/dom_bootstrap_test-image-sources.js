/** @typedef {import("./dom_bootstrap_test-source.js").ImageFixture} ImageFixture */

import { expect, test } from "bun:test";
import {
  createPendingImageDispatcher,
  createWindowLoadDispatcher,
} from "./dom_bootstrap_test-documents.js";
import { dispatchPendingImages } from "./dom_bootstrap_test-source.js";

test("Window load schedulerはページ側Promise変更後もcompleteまで進む", async () => {
  /** @type {string[]} */
  const noResourceCalls = [];
  const pagePromise = {
    resolve: () => {
      throw new Error("page Promise.resolve patched");
    },
  };
  await createWindowLoadDispatcher([], noResourceCalls, [], pagePromise)();
  expect(noResourceCalls).toEqual(["window"]);

  /** @type {string[]} */
  const calls = [];
  const replacementPromise = {
    resolve: () => {
      throw new Error("replacement Promise.resolve patched");
    },
  };
  const images = [
    {
      getAttribute: () => "valid",
      dispatchEvent: (/** @type {{type: string}} */ event) => calls.push(`image:${event.type}`),
    },
  ];
  const frames = [
    {
      contentDocument: {},
      dispatchEvent: (/** @type {{type: string}} */ event) => calls.push(`frame:${event.type}`),
    },
  ];
  await createWindowLoadDispatcher(images, calls, frames, replacementPromise)();
  expect(calls).toEqual(["frame:load", "image:load", "window"]);
});

test("別画像のload handlerによるsrc差替え後に既読画像を再評価する", async () => {
  expect(dispatchPendingImages).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  /** @type {ImageFixture[]} */
  const images = [];
  const firstImage = {
    source: "valid",
    getAttribute(/** @type {string} */ name) {
      expect(name).toBe("src");
      return this.source;
    },
    dispatchEvent(/** @type {{type: string}} */ event) {
      calls.push(`first:${event.type}`);
    },
  };
  const secondImage = {
    source: "valid",
    getAttribute(/** @type {string} */ name) {
      expect(name).toBe("src");
      return this.source;
    },
    dispatchEvent(/** @type {{type: string}} */ event) {
      calls.push(`second:${event.type}`);
      if (event.type === "load") firstImage.source = "broken";
    },
  };
  images.push(firstImage, secondImage);
  const document = {
    querySelectorAll(/** @type {string} */ selector) {
      expect(selector).toBe("img");
      return images;
    },
  };
  const dispatch = createPendingImageDispatcher(document, (/** @type {ImageFixture} */ image) => {
    const source = image.getAttribute("src");
    image.dispatchEvent(new Event(source === "valid" ? "load" : "error"));
    return source;
  });

  await dispatch(document);
  expect(calls).toEqual(["first:load", "second:load", "first:error"]);
});

test("画像load handlerのmicrotaskによるsrc差替えを保留して再評価する", async () => {
  expect(dispatchPendingImages).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  const image = {
    source: "valid",
    getAttribute(/** @type {string} */ name) {
      expect(name).toBe("src");
      return this.source;
    },
    dispatchEvent(/** @type {{type: string}} */ event) {
      calls.push(event.type);
      if (event.type === "load") queueMicrotask(() => (this.source = "broken"));
    },
  };
  const document = {
    querySelectorAll(/** @type {string} */ selector) {
      expect(selector).toBe("img");
      return [image];
    },
  };
  const dispatch = createPendingImageDispatcher(document, (/** @type {ImageFixture} */ target) => {
    const source = target.getAttribute("src");
    target.dispatchEvent(new Event(source === "valid" ? "load" : "error"));
    return source;
  });

  await dispatch(document);
  expect(calls).toEqual(["load", "error"]);
});
