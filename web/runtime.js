async function injectraRuntime(request, execute) {
  const key = Symbol.for("injectra.runtime.v1");
  const state = globalThis[key] ??= { entries: new Map(), busy: new Set() };
  const { entries: registry, busy } = state;
  if (!request || typeof request !== "object") throw new Error("Invalid runtime request");
  if (request.operation === "list") {
    return {
      bundles: Array.from(registry.entries(), ([bundleId, entry]) => ({
        id: bundleId,
        nodes: entry.nodes.length,
        cleanups: entry.cleanups.length,
      })),
    };
  }
  const { id } = request;
  if (busy.has(id)) throw new Error(`Bundle operation already in progress: ${id}`);
  busy.add(id);

  function isPolicyError(error) {
    const text = String(error && error.message ? error.message : error);
    const name = error && error.name ? String(error.name) : "";
    return (
      name === "SecurityError" ||
      /TrustedHTML|TrustedScript|TrustedScriptURL|Trusted Types|Content Security Policy/i.test(text)
    );
  }

  function wrapMountError(stage, error, hint) {
    const text = String(error && error.message ? error.message : error);
    if (isPolicyError(error)) {
      return new Error(`[injectra:policy:${stage}] ${hint ? `${hint}: ` : ""}${text}`);
    }
    return new Error(`[injectra:mount:${stage}] ${text}`);
  }

  const XHTML = "http://www.w3.org/1999/xhtml";
  const SVG = "http://www.w3.org/2000/svg";
  const isXml = Boolean(document.contentType && /xml/i.test(document.contentType));

  function createHtmlEl(tag) {
    return isXml && typeof document.createElementNS === "function"
      ? document.createElementNS(XHTML, tag)
      : document.createElement(tag);
  }

  function markOwned(el) {
    if (typeof el.setAttribute === "function") {
      el.setAttribute("data-injectra", id);
    } else if (el.dataset) {
      el.dataset.injectra = id;
    }
  }

  function mountDomNodes(parent, nodes, svgNs) {
    for (const spec of nodes) {
      if (typeof spec === "string") {
        parent.appendChild(document.createTextNode(spec));
        continue;
      }
      if (!spec || typeof spec !== "object" || typeof spec.t !== "string") {
        throw new Error("Invalid declarative DOM node");
      }
      const lowerTag = spec.t.toLowerCase();
      if (lowerTag === "script") {
        throw new Error("Declarative DOM mount does not allow <script> elements; put behavior in JS");
      }
      const useSvg = svgNs || spec.ns === "svg" || lowerTag === "svg";
      const el = useSvg
        ? document.createElementNS(SVG, spec.t)
        : createHtmlEl(spec.t);
      if (Array.isArray(spec.a)) {
        for (const pair of spec.a) {
          if (!Array.isArray(pair) || pair.length !== 2) continue;
          const attrName = String(pair[0]);
          const attrValue = String(pair[1]);
          const lowerAttr = attrName.toLowerCase();
          if (lowerAttr.startsWith("on")) {
            throw new Error(`Declarative DOM mount does not allow inline event attribute: ${attrName}`);
          }
          if (lowerTag === "iframe" && lowerAttr === "srcdoc") {
            throw new Error("Declarative DOM mount does not allow iframe srcdoc attribute");
          }
          el.setAttribute(attrName, attrValue);
        }
      }
      if (Array.isArray(spec.c) && spec.c.length > 0) {
        mountDomNodes(el, spec.c, useSvg && lowerTag !== "foreignobject");
      }
      parent.appendChild(el);
    }
  }

  try {
    async function dispose(entry) {
      const errors = [];
      for (const cleanup of entry.cleanups.slice().reverse()) {
        try { await cleanup(); } catch (error) { errors.push(String(error)); }
      }
      if (Array.isArray(entry.sheets)) {
        for (const [host, sheet] of entry.sheets) {
          try {
            if (host && Array.isArray(host.adoptedStyleSheets)) {
              host.adoptedStyleSheets = host.adoptedStyleSheets.filter(s => s !== sheet);
            }
          } catch (error) { errors.push(String(error)); }
        }
      }
      for (const node of entry.nodes) node.remove();
      if (errors.length) throw new Error(`Cleanup incomplete: ${errors.join("; ")}`);
    }

    const previous = registry.get(id);
    if (previous) {
      // Remove ownership first: a failing callback must not be silently retried.
      registry.delete(id);
      await dispose(previous);
    }
    if (request.operation === "remove") {
      return { id, status: previous ? "removed" : "absent" };
    }
    if (request.operation !== "apply") throw new Error("Unknown operation");
    const hasRoots = () => Boolean((document.head && document.body) || (isXml && document.documentElement));
    if (!hasRoots() && document.readyState === "loading") {
      const waitMs = Math.min(Math.max(Number(request.waitMs) || 3000, 100), 30000);
      await new Promise(resolve => {
        let done = false;
        let pollTimer = null;
        let deadlineTimer = null;
        const finish = () => {
          if (done) return;
          done = true;
          if (pollTimer) clearTimeout(pollTimer);
          if (deadlineTimer) clearTimeout(deadlineTimer);
          document.removeEventListener?.("DOMContentLoaded", onReady);
          resolve();
        };
        const onReady = () => {
          if (hasRoots()) finish();
        };
        document.addEventListener?.("DOMContentLoaded", onReady, { once: true });
        const poll = () => {
          if (done) return;
          if (hasRoots() || document.readyState !== "loading") {
            finish();
            return;
          }
          pollTimer = setTimeout(poll, 50);
        };
        pollTimer = setTimeout(poll, 50);
        deadlineTimer = setTimeout(finish, waitMs);
      });
    }
    if (!hasRoots()) throw new Error("Page not ready: document head/body missing");

    const styleHost = document.head || document.documentElement;
    const bodyHost = document.body || document.documentElement;
    const useShadow = request.mountMode === "shadow";
    const useAdoptedCss = request.cssMode === "adopted-stylesheet";

    const entry = { nodes: [], cleanups: [], sheets: [] };
    try {
      let shadowRoot = null;
      if (useShadow) {
        const shadowHost = createHtmlEl("div");
        markOwned(shadowHost);
        if (typeof shadowHost.attachShadow !== "function") {
          throw new Error("[injectra:mount:shadow-mount] Host document does not support Shadow DOM attachShadow()");
        }
        shadowRoot = shadowHost.attachShadow({ mode: "open" });
        entry.nodes.push(shadowHost);
        bodyHost.append(shadowHost);
      }

      if (request.css) {
        if (useAdoptedCss) {
          const sheetHost = shadowRoot || document;
          try {
            if (typeof CSSStyleSheet !== "function" || typeof CSSStyleSheet.prototype.replaceSync !== "function" || !Array.isArray(sheetHost.adoptedStyleSheets)) {
              throw new Error("Constructable Stylesheets (adoptedStyleSheets) unsupported in this context");
            }
            const sheet = new CSSStyleSheet();
            sheet.replaceSync(request.css);
            sheetHost.adoptedStyleSheets = [...sheetHost.adoptedStyleSheets, sheet];
            entry.sheets.push([sheetHost, sheet]);
          } catch (error) {
            throw wrapMountError("css-mount", error, "Host page policy or context blocked adoptedStyleSheets mount");
          }
        } else {
          try {
            const style = createHtmlEl("style");
            markOwned(style);
            style.textContent = request.css;
            if (!shadowRoot) entry.nodes.push(style);
            (shadowRoot || styleHost).append(style);
            if (
              "sheet" in style &&
              style.sheet === null &&
              (!shadowRoot || Array.isArray(shadowRoot.adoptedStyleSheets))
            ) {
              throw new Error(
                '[injectra:policy:css-mount] Host page CSP (style-src) silently blocked <style> mount; use css_mode="adopted-stylesheet" if supported',
              );
            }
          } catch (error) {
            if (String(error && error.message ? error.message : error).includes("[injectra:policy:")) {
              throw error;
            }
            throw wrapMountError("css-mount", error, "Host page policy blocked <style> mount");
          }
        }
      }

      let root = null;
      if (Array.isArray(request.dom) && request.dom.length > 0) {
        try {
          root = createHtmlEl("div");
          markOwned(root);
          mountDomNodes(root, request.dom, false);
          if (!shadowRoot) entry.nodes.push(root);
          (shadowRoot || bodyHost).append(root);
        } catch (error) {
          throw wrapMountError("dom-mount", error, "Host page policy blocked declarative DOM mount");
        }
      } else if (request.html) {
        try {
          root = createHtmlEl("div");
          markOwned(root);
          root.innerHTML = request.html;
          if (!shadowRoot) entry.nodes.push(root);
          (shadowRoot || bodyHost).append(root);
        } catch (error) {
          throw wrapMountError(
            "html-mount",
            error,
            'Host page policy (Trusted Types / CSP) blocked innerHTML mount; use html_mode="dom" for declarative DOM construction',
          );
        }
      }

      const context = useShadow
        ? Object.freeze({
            root,
            shadowRoot,
            onCleanup(callback) {
              if (typeof callback !== "function") throw new TypeError("cleanup must be a function");
              entry.cleanups.push(callback);
            },
          })
        : Object.freeze({
            root,
            onCleanup(callback) {
              if (typeof callback !== "function") throw new TypeError("cleanup must be a function");
              entry.cleanups.push(callback);
            },
          });
      await execute(context);
      registry.set(id, entry);
      return { id, status: previous ? "updated" : "applied" };
    } catch (error) {
      try { await dispose(entry); }
      catch (cleanupError) { throw new Error(`${error}; ${cleanupError}`); }
      throw error;
    }
  } finally {
    busy.delete(id);
  }
}
