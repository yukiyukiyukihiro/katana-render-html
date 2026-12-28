import { expect, test } from "bun:test";
import {
  installElementChildrenHarness,
  installMutationObserverHarness,
} from "./dom_bootstrap_test-mutation.js";
import {
  elementChildrenGetter,
  elementChildrenImplementation,
  elementChildrenIndexedItemImplementation,
} from "./dom_bootstrap_test-source.js";

test("childrenは同一collectionを保ち、namedItemとlive iterationへ構造変更を反映する", () => {
  expect(elementChildrenImplementation).toBeDefined();
  expect(elementChildrenIndexedItemImplementation).toBeDefined();
  expect(elementChildrenGetter).toBeDefined();
  const { parent, element, childIds, attributes, bumpRevision } = installElementChildrenHarness();
  const children = parent.children;
  expect(parent.children).toBe(children);
  expect(children.length).toBe(2);
  expect(children[0]).toBe(element("first"));
  expect(children.item(1)).toBe(element("second"));
  expect(children.item(2)).toBeNull();
  expect(children.namedItem("duplicate")).toBe(element("first"));
  expect(children.namedItem("")).toBeNull();
  expect(Array.from(children)).toEqual([element("first"), element("second")]);

  attributes.get("first")?.set("id", "first-id");
  attributes.get("first")?.set("name", "duplicate");
  attributes.get("second")?.set("id", "duplicate");
  expect(children.namedItem("duplicate")).toBe(element("second"));
  attributes.get("first")?.set("name", "first-name");
  expect(children.duplicate).toBe(element("second"));
  expect("duplicate" in children).toBe(true);
  expect(Object.hasOwn(children, "duplicate")).toBe(true);
  expect(Reflect.ownKeys(children)).toContain("duplicate");
  expect(Object.keys(children)).toEqual(["0", "1"]);
  expect(Object.getOwnPropertyDescriptor(children, "duplicate")).toEqual({
    value: element("second"),
    writable: false,
    enumerable: false,
    configurable: true,
  });
  expect(Reflect.set(children, "length", 3)).toBe(false);
  expect(Reflect.set(children, "0", element("third"))).toBe(false);
  expect(Reflect.set(children, "duplicate", element("third"))).toBe(false);
  expect(Reflect.defineProperty(children, "0", { value: element("third") })).toBe(false);
  expect(Reflect.defineProperty(children, "duplicate", { value: element("third") })).toBe(false);
  expect(Reflect.deleteProperty(children, "0")).toBe(false);
  expect(Reflect.deleteProperty(children, "duplicate")).toBe(false);
  expect(Reflect.set(children, "customExpando", 1)).toBe(true);
  expect(children.customExpando).toBe(1);

  const iterator = children[Symbol.iterator]();
  expect(iterator.next()).toEqual({ done: false, value: element("first") });
  childIds.set("parent", ["first", "second", "third"]);
  bumpRevision();
  expect(iterator.next()).toEqual({ done: false, value: element("second") });
  expect(iterator.next()).toEqual({ done: false, value: element("third") });
  expect(iterator.next().done).toBe(true);

  attributes.get("first")?.set("id", "renamed");
  expect(children.namedItem("duplicate")).toBe(element("second"));
  childIds.set("parent", ["second"]);
  bumpRevision();
  expect(children.length).toBe(1);
  expect(children[0]).toBe(element("second"));
  expect(children[1]).toBeUndefined();
});

test("native bridge例外では公開戻り値を維持し、MutationObserverへ成功記録を送らない", () => {
  const { nativeDom, MutationObserver } = installMutationObserverHarness();
  const observer = new MutationObserver(() => {});
  observer.observe({ __krrNodeId: "root" }, { attributes: true });
  expect(nativeDom("setAttribute", "native-error", "title", "value")).toBeUndefined();
  expect(nativeDom("setAttribute", "mutation-error", "title", "value")).toBeUndefined();
  expect(observer.takeRecords()).toEqual([]);
  expect(() => nativeDom("setAttribute", "unknown-error", "title", "value")).toThrow(
    "unexpected failure",
  );
});
