/** @typedef {import("./dom_bootstrap_test-source.js").ImageFixture} ImageFixture */

import { expect, test } from "bun:test";
import { createPendingImageDispatcher } from "./dom_bootstrap_test-documents.js";
import { dispatchImageLoad } from "./dom_bootstrap_test-source.js";

/** @param {ImageFixture} image
 * @param {(image: object, source: string) => string} validate */
const createImageLoadDispatcher = (image, validate) => {
  return new Function(
    "image",
    "Event",
    "__krrImageLoadEventType",
    "__krrLifecycleCheckpoint",
    `${dispatchImageLoad}\nreturn __krrDispatchImageLoad;`,
  )(
    image,
    class Event {
      constructor(/** @type {string} */ type) {
        this.type = type;
      }
    },
    validate,
    Promise.resolve.bind(Promise),
  );
};

test("onerrorのsrc差替えはload/errorを再評価し最大8回で終了する", async () => {
  expect(dispatchImageLoad).toBeDefined();

  /** @type {string[]} */
  const eventTypes = [];
  const image = {
    source: "broken",
    getAttribute(/** @type {string} */ name) {
      expect(name).toBe("src");
      return this.source;
    },
    dispatchEvent(/** @type {{type: string}} */ event) {
      eventTypes.push(event.type);
      if (event.type === "error" && this.source === "broken") this.source = "valid";
    },
  };
  const dispatch = createImageLoadDispatcher(image, (_image, source) =>
    source === "valid" ? "load" : "error",
  );

  await dispatch(image);
  expect(eventTypes).toEqual(["error", "load"]);

  image.source = "a";
  image.dispatchEvent = (event) => {
    eventTypes.push(event.type);
    image.source = image.source === "a" ? "b" : "a";
  };
  eventTypes.length = 0;
  await dispatch(image);
  expect(eventTypes).toHaveLength(8);
  expect(eventTypes.every((eventType) => eventType === "error")).toBe(true);
});

test("onloadのsrc差替え後も新しいsrcを検証してload/errorを再dispatchする", async () => {
  expect(dispatchImageLoad).toBeDefined();

  /** @type {string[]} */
  const eventTypes = [];
  const image = {
    source: "valid",
    getAttribute(/** @type {string} */ name) {
      expect(name).toBe("src");
      return this.source;
    },
    dispatchEvent(/** @type {{type: string}} */ event) {
      eventTypes.push(event.type);
      if (event.type === "load" && this.source === "valid") this.source = "broken";
    },
  };
  const dispatch = createImageLoadDispatcher(image, (_image, source) =>
    source === "valid" ? "load" : "error",
  );

  await dispatch(image);
  expect(eventTypes).toEqual(["load", "error"]);
});

test("同一画像の各source event前にmicrotaskを処理し中間srcをキャンセルする", async () => {
  expect(dispatchImageLoad).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  const image = {
    source: "A",
    getAttribute(/** @type {string} */ name) {
      expect(name).toBe("src");
      return this.source;
    },
    dispatchEvent(/** @type {{type: string}} */ event) {
      calls.push(`${this.source}:${event.type}`);
      if (this.source === "A") {
        this.source = "B";
        queueMicrotask(() => {
          this.source = "C";
          calls.push("microtask");
        });
      }
    },
  };
  const dispatch = createImageLoadDispatcher(image, (_image, source) =>
    source === "A" || source === "C" ? "load" : "error",
  );

  await dispatch(image);

  expect(calls).toEqual(["A:load", "microtask", "C:load"]);
  expect(image.source).toBe("C");
});

test("8回目の同期src差替えは未dispatchとして次のscanで評価する", async () => {
  expect(dispatchImageLoad).toBeDefined();

  /** @type {string[]} */
  const dispatchedSources = [];
  const image = {
    source: "source0",
    getAttribute(/** @type {string} */ name) {
      expect(name).toBe("src");
      return this.source;
    },
    dispatchEvent() {
      dispatchedSources.push(this.source);
      const index = Number(this.source.slice("source".length));
      if (index < 8) this.source = `source${index + 1}`;
    },
  };
  const dispatchImage = new Function(
    "Event",
    "__krrImageLoadEventType",
    "__krrLifecycleCheckpoint",
    `${dispatchImageLoad}\nreturn __krrDispatchImageLoad;`,
  )(class Event {}, () => "load", Promise.resolve.bind(Promise));
  const document = { querySelectorAll: () => [image] };
  const dispatchPending = createPendingImageDispatcher(document, dispatchImage);

  await dispatchPending(document);

  expect(dispatchedSources).toEqual(Array.from({ length: 9 }, (_, index) => `source${index}`));
  expect(image.source).toBe("source8");
});
