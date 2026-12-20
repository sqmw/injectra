// Read only the current verification panel. This function runs in the page.
export function inspectLivePanel(selector) {
  const nodes = document.querySelectorAll(selector);
  const root = [...nodes].find(node =>
    node.localName === "div" && node.namespaceURI === "http://www.w3.org/1999/xhtml");
  const button = root?.querySelector("button");
  return {
    nodes: nodes.length,
    clicks: root?.dataset.clicks ?? null,
    background: button ? getComputedStyle(button).backgroundColor : null,
  };
}
