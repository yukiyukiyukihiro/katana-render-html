import { expect, test } from "bun:test";
import { installMutationObserverHarness } from "./dom_bootstrap_test-mutation.js";
import { mutationObserverImplementation, mutationWrapper } from "./dom_bootstrap_test-source.js";

test("MutationObserverは実操作種別と属性名で通知し、属性filterを適用する", () => {
  expect(mutationWrapper).toBeDefined();
  expect(mutationObserverImplementation).toBeDefined();
  const { nativeDom, MutationObserver, earlyResult, operations, nativeArguments } =
    installMutationObserverHarness();
  expect(earlyResult).toBe("native-result");
  expect(operations).toEqual(["setAttribute"]);
  const target = { __krrNodeId: "root" };
  const attributes = new MutationObserver(() => {});
  const childList = new MutationObserver(() => {});
  const combined = new MutationObserver(() => {});
  const filtered = new MutationObserver(() => {});
  const caseMismatch = new MutationObserver(() => {});
  const whitespaceMismatch = new MutationObserver(() => {});
  const unicodeFilter = new MutationObserver(() => {});
  const unicodeMismatch = new MutationObserver(() => {});
  attributes.observe(target, { attributes: true });
  childList.observe(target, { childList: true });
  combined.observe(target, { attributes: true, childList: true });
  filtered.observe(target, { attributeFilter: ["class"] });
  caseMismatch.observe(target, { attributeFilter: ["CLASS"] });
  whitespaceMismatch.observe(target, { attributeFilter: [" class "] });
  unicodeFilter.observe(target, { attributeFilter: ["İd"] });
  unicodeMismatch.observe(target, { attributeFilter: ["İD"] });
  expect(() =>
    new MutationObserver(() => {}).observe(target, {
      attributes: false,
      attributeFilter: ["class"],
      childList: true,
    }),
  ).toThrow(TypeError);

  expect(nativeDom("setAttribute", "root", "title", "value")).toBe("native-result");
  nativeDom("setAttribute", "root", " CLASS ", "active");
  nativeDom("setAttribute", "root", "İD", "active");
  nativeDom("styleSet", "root", "fontSize", "12px");
  for (const mutation of [
    ["appendChild", "root", "child"],
    ["appendText", "root", "text"],
    ["insertAdjacentHTML", "root", "beforeend", "<i></i>"],
    ["insertAdjacentText", "root", "beforeend", "text"],
    ["remove", "root"],
    ["setTextContent", "root", "text"],
    ["setInnerHTML", "root", "<b></b>"],
  ]) {
    nativeDom(...mutation);
  }
  expect(attributes.takeRecords().map((record) => [record.type, record.attributeName])).toEqual([
    ["attributes", "title"],
    ["attributes", "class"],
    ["attributes", "İd"],
    ["attributes", "style"],
  ]);
  expect(childList.takeRecords().map((record) => record.type)).toEqual(
    Array.from({ length: 7 }, () => "childList"),
  );
  expect(combined.takeRecords().map((record) => record.type)).toEqual([
    "attributes",
    "attributes",
    "attributes",
    "attributes",
    ...Array.from({ length: 7 }, () => "childList"),
  ]);
  expect(filtered.takeRecords().map((record) => record.attributeName)).toEqual(["class"]);
  expect(caseMismatch.takeRecords()).toEqual([]);
  expect(whitespaceMismatch.takeRecords()).toEqual([]);
  expect(unicodeFilter.takeRecords().map((record) => record.attributeName)).toEqual(["İd"]);
  expect(unicodeMismatch.takeRecords()).toEqual([]);
  expect(nativeArguments).toContainEqual(["setAttribute", "root", " CLASS ", "active"]);
  expect(nativeArguments).toContainEqual(["setAttribute", "root", "İD", "active"]);
});

test("MutationObserverは変更前の祖先でremoveを配送し、同一targetのobserveを置換する", () => {
  const { nativeDom, MutationObserver } = installMutationObserverHarness();
  const root = { __krrNodeId: "root" };
  const child = { __krrNodeId: "child" };
  const subtree = new MutationObserver(() => {});
  const childSubtree = new MutationObserver(() => {});
  const replaced = new MutationObserver(() => {});
  subtree.observe(root, { childList: true, subtree: true });
  childSubtree.observe(child, { childList: true, subtree: true });
  replaced.observe(root, { childList: true });
  replaced.observe(root, { attributes: true, attributeFilter: ["title"] });

  nativeDom("insertAdjacentHTML", "child", "beforebegin", "<i></i>");
  expect(childSubtree.takeRecords()).toEqual([]);
  nativeDom("remove", "child");
  expect(subtree.takeRecords().map((record) => [record.type, record.target.__krrNodeId])).toEqual([
    ["childList", "root"],
    ["childList", "root"],
  ]);
  expect(subtree.takeRecords()).toEqual([]);
  nativeDom("setTextContent", "root", "text");
  nativeDom("setAttribute", "root", "title", "value");
  expect(replaced.takeRecords().map((record) => [record.type, record.attributeName])).toEqual([
    ["attributes", "title"],
  ]);
});
