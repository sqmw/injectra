import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { requireTool, root } from "../scripts/test-env.mjs";
import { inspectLivePanel } from "../scripts/live-panel.mjs";

const { JSDOM } = requireTool("jsdom");
const source = readFileSync(resolve(root, "web/runtime.js"), "utf8");
const setup = () => {
  const dom = new JSDOM("<!doctype html><html><head></head><body><p>Original</p></body></html>", { runScripts: "outside-only" });
  return { dom, window: dom.window, runtime: dom.window.eval(`(${source})`) };
};
const request = { operation: "apply", id: "test", css: "body { color: red }", html: "<button>Test</button>" };

for (const contentType of ["text/html", "application/xhtml+xml"]) {
  test(`live verification reads its own panel in ${contentType} without assuming tag case`, async () => {
    const dom = new JSDOM('<html xmlns="http://www.w3.org/1999/xhtml"><head></head><body /></html>',
      { contentType, runScripts: "outside-only" });
    const { window } = dom;
    try {
      const runtime = window.eval(`(${source})`);
      const inspect = () => window.eval(`(${inspectLivePanel})('[data-injectra="test"]')`);
      assert.equal(inspect().nodes, 0);
      await runtime({ ...request, html: '<button style="background-color: rgb(76, 85, 213)">Test</button>' }, ({ root }) => {
        root.dataset.clicks = "0";
        root.querySelector("button").addEventListener("click", () => { root.dataset.clicks = "1"; });
      });
      assert.equal(window.document.querySelector("div").tagName, contentType === "text/html" ? "DIV" : "div");
      assert.equal(inspect().nodes, 2);
      assert.equal(inspect().background, "rgb(76, 85, 213)");
      assert.equal(inspect().clicks, "0");
      window.document.querySelector("button").click();
      assert.equal(inspect().clicks, "1");
      await runtime({ operation: "remove", id: "test" });
      assert.equal(inspect().nodes, 0);
      assert.equal(inspect().clicks, null);
    } finally { window.close(); }
  });
}

test("overlapping operations on the same id are rejected", async () => {
  const { dom, runtime } = setup();
  let release;
  const pending = runtime(request, () => new Promise(resolve => { release = resolve; }));
  try {
    await assert.rejects(runtime(request, async () => {}), /already in progress/);
    release();
    await pending;
    assert.equal((await runtime({ operation: "remove", id: "test" })).status, "removed");
  } finally { dom.window.close(); }
});

test("same id updates without accumulating nodes and removal runs cleanup", async () => {
  const { dom, window, runtime } = setup();
  let balance = 0;
  const script = async context => { balance++; context.onCleanup(() => balance--); };
  try {
    await runtime(request, script);
    const updated = await runtime(request, script);
    assert.equal(updated.status, "updated");
    assert.equal(balance, 1);
    assert.equal(window.document.querySelectorAll("[data-injectra]").length, 2);
    await runtime({ operation: "remove", id: "test" });
    assert.equal(balance, 0);
    assert.equal(window.document.querySelectorAll("[data-injectra]").length, 0);
    assert.equal(window.document.body.textContent, "Original");
    assert.equal((await runtime({ operation: "remove", id: "test" })).status, "absent");
  } finally { dom.window.close(); }
});

test("script failure cleans owned nodes and registered effects", async () => {
  const { dom, window, runtime } = setup();
  let cleaned = false;
  try {
    await assert.rejects(runtime(request, async context => {
      context.onCleanup(() => { cleaned = true; });
      throw new Error("script failed");
    }), /script failed/);
    assert.equal(cleaned, true);
    assert.equal(window.document.querySelectorAll("[data-injectra]").length, 0);
  } finally { dom.window.close(); }
});

test("cleanup failures remain visible while owned nodes are removed", async () => {
  const { dom, window, runtime } = setup();
  try {
    await runtime(request, async context => context.onCleanup(() => { throw Error("cannot undo"); }));
    await assert.rejects(runtime({ operation: "remove", id: "test" }), /Cleanup incomplete/);
    assert.equal(window.document.querySelectorAll("[data-injectra]").length, 0);
  } finally { dom.window.close(); }
});

test("independent bundle IDs do not remove one another", async () => {
  const { dom, window, runtime } = setup();
  try {
    await runtime(request, async () => {});
    await runtime({ ...request, id: "second" }, async () => {});
    await runtime({ operation: "remove", id: "test" });
    assert.equal(window.document.querySelectorAll('[data-injectra="second"]').length, 2);
  } finally { dom.window.close(); }
});

test("list reports managed bundles across empty, active, concurrent and cleaned states", async () => {
  const { dom, runtime } = setup();
  const list = async () => JSON.parse(JSON.stringify(await runtime({ operation: "list" }, null)));
  try {
    assert.deepEqual(await list(), { bundles: [] });
    await runtime(request, async context => { context.onCleanup(() => {}); });
    await runtime({ operation: "apply", id: "second", css: "a{}", html: "" }, async () => {});
    assert.deepEqual(await list(), {
      bundles: [
        { id: "test", nodes: 2, cleanups: 1 },
        { id: "second", nodes: 1, cleanups: 0 },
      ],
    });
    let release;
    const inflight = runtime(
      { operation: "apply", id: "busy-one", css: "b{}", html: "" },
      () => new Promise(resolve => { release = resolve; }),
    );
    assert.deepEqual(await list(), {
      bundles: [
        { id: "test", nodes: 2, cleanups: 1 },
        { id: "second", nodes: 1, cleanups: 0 },
      ],
    });
    release();
    await inflight;
    await runtime({ operation: "remove", id: "test" });
    await runtime({ operation: "remove", id: "second" });
    await runtime({ operation: "remove", id: "busy-one" });
    await assert.rejects(
      runtime(request, async () => { throw new Error("boom"); }),
      /boom/,
    );
    assert.deepEqual(await list(), { bundles: [] });
  } finally { dom.window.close(); }
});

test("declarative dom mount works when innerHTML is blocked by Trusted Types and policy errors separate from script errors", async () => {
  const { dom, window, runtime } = setup();
  const blockedDesc = Object.getOwnPropertyDescriptor(window.Element.prototype, "innerHTML");
  Object.defineProperty(window.Element.prototype, "innerHTML", {
    configurable: true,
    get: blockedDesc.get,
    set() {
      throw new window.TypeError(
        "Failed to set the 'innerHTML' property on 'Element': This document requires 'TrustedHTML' assignment.",
      );
    },
  });
  try {
    // 1. innerHTML path reports structured policy block and cleans up mounted <style>.
    await assert.rejects(
      runtime(request, async () => {}),
      /\[injectra:policy:html-mount\].*TrustedHTML/,
    );
    assert.equal(window.document.querySelectorAll("[data-injectra]").length, 0);

    // 2. Declarative DOM path mounts HTML controls, text, and SVG without touching innerHTML.
    const domReq = {
      operation: "apply",
      id: "tt.safe",
      css: '[data-injectra="tt.safe"] button { color: rgb(1, 2, 3); }',
      html: "",
      dom: [
        { t: "button", a: [["type", "button"], ["data-v", "a&b"]], c: ["<Safe>"] },
        { t: "svg", ns: "svg", a: [["viewBox", "0 0 10 10"]], c: [{ t: "circle", ns: "svg", a: [["r", "4"]] }] },
      ],
    };
    let cleaned = 0;
    const applied = await runtime(domReq, async context => {
      assert.ok(context.root);
      context.onCleanup(() => { cleaned++; });
    });
    assert.equal(applied.status, "applied");
    assert.equal(window.document.querySelector('[data-injectra="tt.safe"] button').textContent, "<Safe>");
    assert.equal(
      window.document.querySelector('[data-injectra="tt.safe"] circle').namespaceURI,
      "http://www.w3.org/2000/svg",
    );

    const updated = await runtime({ ...domReq, dom: [{ t: "span", c: ["v2"] }] }, async context => {
      context.onCleanup(() => { cleaned++; });
    });
    assert.equal(updated.status, "updated");
    assert.equal(cleaned, 1);
    assert.equal(window.document.querySelectorAll('[data-injectra="tt.safe"]').length, 2);

    // 3. User script failure is NOT mislabeled as a policy block.
    let scriptErr;
    try {
      await runtime(domReq, async () => { throw new Error("user-logic-error"); });
    } catch (e) {
      scriptErr = e;
    }
    assert.match(String(scriptErr), /user-logic-error/);
    assert.doesNotMatch(String(scriptErr), /\[injectra:policy:/);
    assert.equal(window.document.querySelectorAll('[data-injectra="tt.safe"]').length, 0);
  } finally {
    Object.defineProperty(window.Element.prototype, "innerHTML", blockedDesc);
    dom.window.close();
  }
});

test("apply awaits DOMContentLoaded when document is loading and rejects when readyState is not loading without head/body", async () => {
  // 1. Immediate failure when readyState is complete and head/body are absent.
  const brokenDom = new JSDOM("", { runScripts: "outside-only" });
  const brokenDoc = brokenDom.window.document;
  brokenDoc.head?.remove();
  brokenDoc.body?.remove();
  const brokenRuntime = brokenDom.window.eval(`(${source})`);
  try {
    await assert.rejects(
      brokenRuntime({ operation: "apply", id: "missing-dom", css: "body{}", html: "" }, async () => {}),
      /Page not ready: document head\/body missing/,
    );
  } finally { brokenDom.window.close(); }

  // 2. Bounded wait succeeds once head/body become available during loading state.
  const listeners = new Map();
  const fakeStyle = { dataset: {} };
  const fakeRoot = { dataset: {}, innerHTML: "" };
  let appendedHead = false;
  let appendedBody = false;
  const fakeDoc = {
    readyState: "loading",
    head: null,
    body: null,
    addEventListener(type, fn) { listeners.set(type, fn); },
    removeEventListener(type) { listeners.delete(type); },
    createElement(tag) {
      if (tag === "style") return fakeStyle;
      if (tag === "div") return fakeRoot;
      return {};
    },
  };
  const loadingDom = new JSDOM("<!doctype html><html><head></head><body></body></html>", { runScripts: "outside-only" });
  const loadingRuntime = loadingDom.window.eval(
    `(${source.replace(/\bdocument\b/g, "__injectraTestDoc")})`,
  );
  // Test directly via VM function wrapper bound to fakeDoc using globalThis on JSDOM window:
  loadingDom.window.__injectraTestDoc = fakeDoc;
  setTimeout(() => {
    fakeDoc.head = { append() { appendedHead = true; } };
    fakeDoc.body = { append() { appendedBody = true; } };
    fakeDoc.readyState = "interactive";
    const fn = listeners.get("DOMContentLoaded");
    if (fn) fn();
  }, 40);
  try {
    const applied = await loadingRuntime({ operation: "apply", id: "loading-wait", css: "a{}", html: "<p>ok</p>" }, async () => {});
    assert.equal(applied.status, "applied");
    assert.equal(appendedHead, true);
    assert.equal(appendedBody, true);
  } finally { loadingDom.window.close(); }

  // 3. DocumentStart preload waitMs honors bounded override when head/body arrive after initial tick.
  const preloadListeners = new Map();
  let preloadAppendedHead = false;
  let preloadAppendedBody = false;
  const preloadDoc = {
    readyState: "loading",
    head: null,
    body: null,
    addEventListener(type, fn) { preloadListeners.set(type, fn); },
    removeEventListener(type) { preloadListeners.delete(type); },
    createElement(tag) { return { tag, dataset: {}, appendChild() {}, setAttribute() {} }; },
    createTextNode(t) { return { textContent: t }; },
  };
  const preloadDom = new JSDOM("<!doctype html><html><head></head><body></body></html>", { runScripts: "outside-only" });
  const preloadRuntime = preloadDom.window.eval(
    `(${source.replace(/\bdocument\b/g, "__injectraPreloadDoc")})`,
  );
  preloadDom.window.__injectraPreloadDoc = preloadDoc;
  setTimeout(() => {
    preloadDoc.head = { append() { preloadAppendedHead = true; } };
    preloadDoc.body = { append() { preloadAppendedBody = true; } };
    preloadDoc.readyState = "interactive";
    const fn = preloadListeners.get("DOMContentLoaded");
    if (fn) fn();
  }, 180);
  try {
    const applied = await preloadRuntime(
      { operation: "apply", id: "preload-wait", css: "a{}", html: "", dom: [{ t: "span", c: ["ok"] }], waitMs: 10000 },
      async () => {},
    );
    assert.equal(applied.status, "applied");
    assert.equal(preloadAppendedHead, true);
    assert.equal(preloadAppendedBody, true);
  } finally { preloadDom.window.close(); }

  // 4. Lower-clamped waitMs times out deterministically when readyState stays loading with missing DOM roots.
  const stuckDoc = {
    readyState: "loading",
    head: null,
    body: null,
    addEventListener() {},
    removeEventListener() {},
  };
  const stuckDom = new JSDOM("<!doctype html><html><head></head><body></body></html>", { runScripts: "outside-only" });
  const stuckRuntime = stuckDom.window.eval(
    `(${source.replace(/\bdocument\b/g, "__injectraStuckDoc")})`,
  );
  stuckDom.window.__injectraStuckDoc = stuckDoc;
  try {
    await assert.rejects(
      stuckRuntime({ operation: "apply", id: "preload-timeout", css: "a{}", html: "", waitMs: 100 }, async () => {}),
      /Page not ready: __injectraStuckDoc head\/body missing/,
    );
  } finally { stuckDom.window.close(); }
});

test("detects silent style-src CSP block when style.sheet stays null and cleans up blocked style node", async () => {
  const { dom, window, runtime } = setup();
  const sheetDesc = Object.getOwnPropertyDescriptor(window.HTMLStyleElement.prototype, "sheet");
  Object.defineProperty(window.HTMLStyleElement.prototype, "sheet", {
    configurable: true,
    get() { return null; },
  });
  try {
    await assert.rejects(
      runtime({ operation: "apply", id: "csp.css", css: "body { color: red; }", html: "<p>x</p>" }, async () => {}),
      /\[injectra:policy:css-mount\].*style-src/,
    );
    assert.equal(window.document.querySelectorAll("[data-injectra]").length, 0);
  } finally {
    if (sheetDesc) Object.defineProperty(window.HTMLStyleElement.prototype, "sheet", sheetDesc);
    dom.window.close();
  }
});

test("opt-in cssMode adopted-stylesheet mounts, replaces and disposes cleanly without inflating user cleanups", async () => {
  const { dom, window, runtime } = setup();
  class FakeStyleSheet {
    constructor() { this.text = ""; }
    replaceSync(css) { this.text = css; }
  }
  window.CSSStyleSheet = FakeStyleSheet;
  window.document.adoptedStyleSheets = [];
  try {
    const applied = await runtime(
      { operation: "apply", id: "adopted.css", css: "p { color: green; }", cssMode: "adopted-stylesheet", html: "" },
      async () => {},
    );
    assert.equal(applied.status, "applied");
    assert.equal(window.document.adoptedStyleSheets.length, 1);
    assert.equal(window.document.adoptedStyleSheets[0].text, "p { color: green; }");
    assert.equal(window.document.querySelectorAll("style[data-injectra]").length, 0);
    const listed = JSON.parse(JSON.stringify(await runtime({ operation: "list" }, null)));
    assert.deepEqual(listed, { bundles: [{ id: "adopted.css", nodes: 0, cleanups: 0 }] });

    const updated = await runtime(
      { operation: "apply", id: "adopted.css", css: "p { color: blue; }", cssMode: "adopted-stylesheet", html: "" },
      async () => {},
    );
    assert.equal(updated.status, "updated");
    assert.equal(window.document.adoptedStyleSheets.length, 1);
    assert.equal(window.document.adoptedStyleSheets[0].text, "p { color: blue; }");

    await runtime({ operation: "remove", id: "adopted.css" });
    assert.equal(window.document.adoptedStyleSheets.length, 0);
  } finally { dom.window.close(); }
});

test("opt-in mountMode shadow scopes DOM and CSS inside an open ShadowRoot and removes cleanly", async () => {
  const { dom, window, runtime } = setup();
  try {
    let seenShadow = false;
    const applied = await runtime(
      {
        operation: "apply",
        id: "shadow.panel",
        css: "button { color: rgb(9, 8, 7); }",
        html: "",
        dom: [{ t: "button", c: ["ShadowBtn"] }],
        mountMode: "shadow",
      },
      async context => {
        assert.ok(context.shadowRoot);
        assert.ok(context.root);
        assert.equal(context.root.querySelector("button").textContent, "ShadowBtn");
        seenShadow = true;
      },
    );
    assert.equal(applied.status, "applied");
    assert.equal(seenShadow, true);
    const hosts = window.document.querySelectorAll('[data-injectra="shadow.panel"]');
    assert.equal(hosts.length, 1);
    assert.ok(hosts[0].shadowRoot);
    assert.equal(hosts[0].shadowRoot.querySelectorAll("style").length, 1);
    assert.equal(hosts[0].shadowRoot.querySelector("button").textContent, "ShadowBtn");
    assert.equal(window.document.querySelectorAll("style[data-injectra]").length, 0);

    await runtime({ operation: "remove", id: "shadow.panel" });
    assert.equal(window.document.querySelectorAll('[data-injectra="shadow.panel"]').length, 0);
  } finally { dom.window.close(); }
});

test("XML documents without head/body or dataset mount safely via XHTML namespace and documentElement fallback", async () => {
  const dom = new JSDOM('<root xmlns="urn:example:doc"><item>hi</item></root>', {
    contentType: "application/xml",
    runScripts: "outside-only",
  });
  const { window } = dom;
  try {
    assert.equal(window.document.head, null);
    assert.equal(window.document.body, null);
    const runtime = window.eval(`(${source})`);
    const applied = await runtime(
      { operation: "apply", id: "xml.safe", css: "", html: "", dom: [{ t: "span", c: ["XHTML"] }] },
      async context => {
        assert.ok(context.root);
        assert.equal(context.root.namespaceURI, "http://www.w3.org/1999/xhtml");
        assert.equal(context.root.getAttribute("data-injectra"), "xml.safe");
      },
    );
    assert.equal(applied.status, "applied");
    assert.equal(window.document.querySelectorAll('[data-injectra="xml.safe"]').length, 1);
    await runtime({ operation: "remove", id: "xml.safe" });
    assert.equal(window.document.querySelectorAll('[data-injectra="xml.safe"]').length, 0);
  } finally { dom.window.close(); }
});

test("declarative dom mount rejects iframe srcdoc attribute as defense in depth", async () => {
  const { dom, window, runtime } = setup();
  try {
    await assert.rejects(
      runtime(
        { operation: "apply", id: "bad.srcdoc", css: "", html: "", dom: [{ t: "iframe", a: [["srcdoc", "<p>x</p>"]] }] },
        async () => {},
      ),
      /iframe srcdoc/,
    );
    assert.equal(window.document.querySelectorAll("[data-injectra]").length, 0);
  } finally { dom.window.close(); }
});
