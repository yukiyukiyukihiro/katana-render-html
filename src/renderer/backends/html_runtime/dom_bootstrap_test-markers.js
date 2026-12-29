import { expect, test } from "bun:test";
import {
  imageLoadEventType,
  nativeDomCapture,
  seedPrevalidatedImageEvents,
} from "./dom_bootstrap_test-source.js";

test("author指定の画像loadマーカーを除去しnative検証結果を使う", () => {
  expect(seedPrevalidatedImageEvents).toBeDefined();
  expect(imageLoadEventType).toBeDefined();

  const sourceUrl = "data:image/png;base64,AA==";
  const attributes = new Map([
    ["src", sourceUrl],
    ["data-krr-prevalidated-image-event", "load"],
  ]);
  const image = {
    getAttribute(/** @type {string} */ name) {
      return attributes.get(name) ?? null;
    },
    removeAttribute(/** @type {string} */ name) {
      attributes.delete(name);
    },
  };
  const seed = new Function(
    "document",
    "__krrPrevalidatedImageEventAttribute",
    `${seedPrevalidatedImageEvents}\nreturn __krrSeedPrevalidatedImageEvents;`,
  )({ querySelectorAll: () => [image] }, "data-krr-prevalidated-image-event");
  seed();

  expect(attributes.has("data-krr-prevalidated-image-event")).toBe(false);
  /** @type {unknown[][]} */
  const calls = [];
  const imageEventType = new Function(
    "globalThis",
    `${nativeDomCapture}\n${imageLoadEventType}\nreturn __krrImageLoadEventType;`,
  )({
    __krr_dom(/** @type {unknown[]} */ ...arguments_) {
      calls.push(arguments_);
      return "error";
    },
  });

  expect(imageEventType(image, sourceUrl)).toBe("error");
  expect(calls).toEqual([["validateImageDataUrl", sourceUrl]]);
});

test("author指定の画像errorマーカーもnativeのload結果を上書きしない", () => {
  expect(imageLoadEventType).toBeDefined();

  const sourceUrl = "data:image/png;base64,AA==";
  /** @type {unknown[][]} */
  const calls = [];
  const imageEventType = new Function(
    "globalThis",
    `${nativeDomCapture}\n${imageLoadEventType}\nreturn __krrImageLoadEventType;`,
  )({
    __krr_dom(/** @type {unknown[]} */ ...arguments_) {
      calls.push(arguments_);
      return "load";
    },
  });

  expect(imageEventType({ getAttribute: () => sourceUrl }, sourceUrl)).toBe("load");
  expect(calls).toEqual([["validateImageDataUrl", sourceUrl]]);
});

test("初期DOM列挙を提供しないminimal bridgeではマーカー除去をskipする", () => {
  expect(seedPrevalidatedImageEvents).toBeDefined();

  const seed = new Function(
    "document",
    "__krrPrevalidatedImageEventAttribute",
    `${seedPrevalidatedImageEvents}\nreturn __krrSeedPrevalidatedImageEvents;`,
  )(
    {
      querySelectorAll() {
        throw new Error("DOM state is unavailable");
      },
    },
    "data-krr-prevalidated-image-event",
  );

  expect(() => seed()).not.toThrow();
});
