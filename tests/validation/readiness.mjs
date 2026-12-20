// Offline review of recorded lab observations. No application or network access.
import { observationGapMs } from "./observation-quality.mjs";

const limits = { samples: 5, span: 4000, budget: 15000 };

function inspect(frame, restart) {
  const views = frame.views;
  if (!Array.isArray(views) || views.length === 0 || views.length !== frame.total) {
    return "incomplete-set";
  }
  const ids = views.map(view => view?.id);
  if (ids.some(id => typeof id !== "string" || !id.trim()) || new Set(ids).size !== ids.length) {
    return "invalid-id";
  }
  if (views.some(view => view.isolated !== true)) return "unbound";
  if (views.some(view => !["main", "other"].includes(view.role))) return "unknown-role";
  if (views.filter(view => view.role === "main").length !== 1) return "not-unique";
  if (views.some(view => view.blocked !== false)) return "blocked";
  const target = views.find(view => view.role === "main");
  if (target.ready !== true) return "not-ready";
  if (restart && (restart.previousClosed !== true || restart.fresh !== true ||
      typeof restart.expected !== "string" || !restart.expected.trim() ||
      restart.expected !== target.resource || target.demo !== false)) {
    return "restart-unconfirmed";
  }
  return null;
}

// Keep the old rule solely for reproducing historical decisions.
export const reviewLegacyReadiness = (frames, options) => assess(frames, options, true);
export const reviewReadiness = (frames, options) => assess(frames, options, false);

function assess(frames, { restart } = {}, legacy) {
  let previous = -1;
  let start = 0;
  let key;
  let count = 0;
  let reason = "no-observation";
  if (restart !== undefined && (!restart || typeof restart !== "object")) {
    return { qualified: false, reason: "restart-unconfirmed" };
  }
  for (const frame of frames) {
    const at = frame?.at;
    if (!Number.isFinite(at) || at < 0 || at <= previous || at > limits.budget) {
      return { qualified: false, reason: "invalid-time" };
    }
    const gap = at - previous;
    previous = at;
    reason = inspect(frame, restart);
    if (reason) {
      count = 0;
      key = undefined;
      continue;
    }
    const next = JSON.stringify(frame.views.map(v =>
      [v.id, v.role, v.resource ?? null]).sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0));
    if (key !== next || (legacy && gap > observationGapMs)) {
      count = 0;
      start = at;
    }
    key = next;
    count++;
  }
  if (!count) return { qualified: false, reason };
  const span = previous - start;
  const qualified = count >= limits.samples && span >= limits.span;
  return { qualified, reason: qualified ? "stable" : "short-window", count, span };
}
