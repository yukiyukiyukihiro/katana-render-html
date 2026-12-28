import { readFileSync } from "node:fs";

/** @typedef {{getAttribute(name: string): string | null, loaded?: boolean}} LoadElement */
/** @typedef {{getAttribute(name: string): string | null, dispatchEvent(event: {type: string}): unknown}} ImageFixture */
/** @typedef {{contentDocument: object, dispatchEvent(event: {type: string}): unknown}} FrameFixture */
/** @typedef {[object, string, ((this: object, event: Event) => void) | null]} LoadHandler */
/** @typedef {{__krrNodeId: string}} MutationTargetFixture */
/** @typedef {{type: string, target: MutationTargetFixture, attributeName: string | null}} MutationRecordFixture */
/** @typedef {{observe(target: MutationTargetFixture, options: {attributes?: boolean, childList?: boolean, subtree?: boolean, attributeFilter?: string[]}): void, takeRecords(): MutationRecordFixture[]}} MutationObserverFixture */
/** @typedef {new (callback: () => void) => MutationObserverFixture} MutationObserverConstructor */
/** @typedef {{x: number, y: number, width: number, height: number}} IntersectionRectFixture */
/** @typedef {{owner: string, activeAxes?: [boolean, boolean] | undefined, x: number, y: number, width: number, height: number, corners: [number, number][], radiusX: number, radiusY: number, radii: [number, number][]}} ClipMetadataFixture */
const source = readFileSync(new URL("./dom_bootstrap.js", import.meta.url), "utf8");

export const elementChildrenImplementation = source.match(
  /^const __krrElementChildren = \(element\) => \{[\s\S]*?^\};/m,
)?.[0];

export const elementChildrenIndexedItemImplementation = source.match(
  /^const __krrElementChildrenIndexedItem = \(property, currentNodeIds\) => \{[\s\S]*?^\};/m,
)?.[0];

export const elementChildrenGetter = source.match(
  /^ {2}get children\(\) \{\n {4}return __krrElementChildren\(this\);\n {2}\},$/m,
)?.[0];

export const intersectionImplementation = source.match(
  /^const __krrIntersectionRect = \(first, second\) => \{[\s\S]*?(?=^globalThis\.IntersectionObserver)/m,
)?.[0];

export const nativeDomCapture =
  source.match(/^const __krrNativeDomRaw = globalThis\.__krr_dom;$/m)?.[0] +
  "\nconst __krrNativeDom = __krrNativeDomRaw;";

export const timerScheduler = source.match(
  /^const __krrTimerQueue = \[\];[\s\S]*?(?=^class __KrrEvent)/m,
)?.[0];

export const mutationWrapper = source.match(
  /^const __krrNativeDomRaw = globalThis\.__krr_dom;[\s\S]*?^};(?=\nconst __krrLifecycleCheckpoint)/m,
)?.[0];

export const mutationObserverImplementation = source.match(
  /^const __krrMutationObservers = new Set\(\);[\s\S]*?^};(?=\nlet __krrDocumentReadyState)/m,
)?.[0];

export const lifecycleCheckpoint = source.match(
  /^const __krrLifecycleCheckpoint = Promise\.resolve\.bind\(Promise\);$/m,
)?.[0];

export const listenerOptions = source.match(
  /^const __krrListenerOptions = \(options\) => \(\{[\s\S]*?^\}\);/m,
)?.[0];

export const imageLoadEventType = source.match(
  /const __krrImageLoadEventType = \(_image, source\) => \{[\s\S]*?\n\};/,
)?.[0];

export const imageSrcProperties = source.match(
  /^ {2}get src\(\) \{[\s\S]*?^ {2}set src\(value\) \{[\s\S]*?^ {2}\},$/m,
)?.[0];

export const getAttributeMethod = source.match(
  /^ {2}getAttribute\(name\) \{[\s\S]*?^ {2}\},$/m,
)?.[0];

export const focusedNodeImplementation = source.match(
  /^let __krrFocusedNodeId = null;[\s\S]*?^};$/m,
)?.[0];

export const activeElementGetter = source.match(
  /^ {2}get activeElement\(\) \{[\s\S]*?^ {2}\},$/m,
)?.[0];

export const tagNameGetter = source.match(/^ {2}get tagName\(\) \{[\s\S]*?^ {2}\},$/m)?.[0];

export const anchorHashGetter = source.match(/^ {2}get hash\(\) \{[\s\S]*?^ {2}\},$/m)?.[0];

export const valueGetter = source.match(/^ {2}get value\(\) \{[\s\S]*?^ {2}\},$/m)?.[0];

export const valueSetter = source.match(/^ {2}set value\(value\) \{[\s\S]*?^ {2}\},$/m)?.[0];

export const hiddenGetter = source.match(/^ {2}get hidden\(\) \{[\s\S]*?^ {2}\},$/m)?.[0];

export const setAttributeMethod = source.match(
  /^ {2}setAttribute\(name, value\) \{[\s\S]*?^ {2}\},$/m,
)?.[0];

export const bodyLoadHandler = source.match(
  /^const __krrInstallBodyLoadHandler = \(body, source\) => \{[\s\S]*?^\};/m,
)?.[0];

export const staticBodyLoadHandler = source.match(
  /^globalThis\.__krrInstallStaticBodyLoadHandler = \(parserSource, laterToken = false\) => \{[\s\S]*?^\};/m,
)?.[0];

export const windowLoadNodeCheck = source.match(
  /^const __krrIsWindowLoadNode = \(nodeId\) => \{[\s\S]*?^\};/m,
)?.[0];

export const routeWindowLoadElement = source.match(
  /^const __krrRouteWindowLoadElement = \(element\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchListeners = source.match(
  /^const __krrDispatchListeners = \(listeners, target, event, capture\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchListenerEntry = source.match(
  /^const __krrDispatchListenerEntry = \(entries, entry, target, event, capture\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchHandler = source.match(
  /^const __krrDispatchHandler = \(target, event\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchDefaultAction = source.match(
  /^const __krrDispatchDefaultAction = \(target, event\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchTargetPhase = source.match(
  /^const __krrDispatchTargetPhase = \(target, event, capture, phase(?:, deferListenerError = false)?\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchElementPhase = source.match(
  /^const __krrDispatchElementPhase = \(target, event, capture, phase\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchElementEvent = source.match(
  /^const __krrDispatchElementEvent = \(target, event\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchCapture = source.match(
  /^const __krrDispatchCapture = \(event, ancestors\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchTarget = source.match(
  /^const __krrDispatchTarget = \(target, event\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchBubble = source.match(
  /^const __krrDispatchBubble = \(event, ancestors\) => \{[\s\S]*?^\};/m,
)?.[0];

export const beginDispatch = source.match(
  /^const __krrBeginDispatch = \(target, event\) => \{[\s\S]*?^\};/m,
)?.[0];

export const endDispatch = source.match(
  /^const __krrEndDispatch = \(event\) => \{[\s\S]*?^\};/m,
)?.[0];

export const throwDeferredListenerError = source.match(
  /^const __krrThrowDeferredListenerError = \(event\) => \{[\s\S]*?^\};/m,
)?.[0];

export const installEventTarget = source.match(
  /^const __krrInstallEventTarget = \(target\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchImageLoad = source.match(
  /^const __krrDispatchImageLoad = async \(image\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchPendingImages = source.match(
  /^const __krrDispatchPendingImages = async \(document, state = \{\}\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchLocalFrame = source.match(
  /^const __krrDispatchLocalFrame = \(frame\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchPendingLocalFrames = source.match(
  /^const __krrDispatchPendingLocalFrames = async \(document, state = \{\}\) => \{[\s\S]*?^\};/m,
)?.[0];

export const dispatchWindowLoad = source.match(
  /^globalThis\.__krrDispatchWindowLoad = async \(\) => \{[\s\S]*?^\};/m,
)?.[0];

export const seedPrevalidatedImageEvents = source.match(
  /^const __krrSeedPrevalidatedImageEvents = \(\) => \{[\s\S]*?^\};/m,
)?.[0];
