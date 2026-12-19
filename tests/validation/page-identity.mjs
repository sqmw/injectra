// Offline business-role evidence only. The output never grants write access.
function describe(sample, view) {
  const docs = view.parts.filter(p => p.kind === "document" && p.visible && p.enabled);
  const has = (p, name) => p.direct.includes(name) || p.inText.includes(name);
  switch (sample) {
    case "P06-WIN":
      if (docs.some(d => has(d, "vault") && has(d, "agreement"))) return "vault-and-agreement";
      return docs.some(d => has(d, "spaces")) ? "space-hint" : "unknown";
    case "P08-WIN":
      if (!docs.length) return "no-document";
      return docs.some(d => has(d, "designer")) ? "design-hint" : "unknown";
    case "P14-WIN":
      if (docs.some(d => has(d, "projectAction"))) return "project-hint";
      return docs.some(d => has(d, "welcome")) ? "welcome-hint" : "unknown";
    case "P16-WIN":
      if (docs.some(d => has(d, "feeds") && has(d, "auth"))) return "feeds-and-auth";
      return docs.some(d => has(d, "feeds")) ? "feeds-hint" : "unknown";
    case "W04-WIN": {
      const tab = view.editor;
      const welcome = docs.filter(d => d.direct.includes("welcome"));
      if (welcome.length !== 1) return "unknown";
      if (!tab?.exactTitle || !tab.welcomeSelected || tab.welcomeTabs !== 1 ||
          !tab.welcomeOption || tab.trustLabel !== false) return "welcome-hint";
      if (!tab.explorerSelected || tab.textCheckError !== false ||
          !tab.explicitNoFolder || !welcome[0].direct.includes("noFolder")) return "welcome-tab";
      return "welcome-no-folder";
    }
    default: throw new Error("Unknown role contract");
  }
}

function fingerprint(zone) {
  return [zone.key, zone.kind, zone.visible, zone.enabled, zone.modal,
    ...[zone.direct, zone.offscreen, zone.inText].map(tags => [...new Set(tags)].sort())];
}

function inspect(sample, frame) {
  if (frame.surfaces !== 1 || frame.views?.length !== 1) return null;
  const view = frame.views[0];
  if (!view?.owned || !view.visible || !view.enabled || !view.root?.visible ||
      !view.root.enabled || !Array.isArray(view.parts)) return null;
  const zones = [view.root, ...view.parts];
  const keys = zones.map(z => z.key);
  if (keys.some(k => !k || k === "unavailable") || new Set(keys).size !== keys.length) return null;
  const state = describe(sample, view);
  const dialog = view.parts.some(p => p.visible && p.kind === "dialog");
  const signature = JSON.stringify([view.key, state, zones.map(z => JSON.stringify(fingerprint(z))).sort()]);
  return { state, dialog, signature };
}

export function reviewPageIdentity(sample, frames) {
  let previous = -1;
  let last = null;
  let count = 0;
  let start = 0;
  for (const frame of frames) {
    const at = frame.at;
    if (!Number.isFinite(at) || at < 0 || at <= previous || at > 15000) {
      return { stable: false, state: "invalid-time", count: 0, span: 0 };
    }
    const current = inspect(sample, frame);
    if (!current || previous < 0 || at - previous > 1500 || last?.signature !== current.signature) {
      count = 0;
      start = at;
    }
    if (current) count++;
    previous = at;
    last = current;
  }
  const span = count ? previous - start : 0;
  return { state: last?.state ?? "unobserved", count, span,
    dialog: last?.dialog ?? null, stable: count >= 5 && span >= 4000 };
}
