// Summarize anonymous, recorded native observations only. No live UI access.

function roleHint(sample, flags) {
  const has = label => flags.includes(label);
  switch (sample) {
    case "P03-WIN":
      return has("graph") ? "graph" : null;
    case "P06-WIN":
    case "P08-WIN":
      return has("workspace") || has("blankSpace") ? "workspace" : null;
    case "P14-WIN":
    case "W04-WIN":
      return has("welcome") ? "welcome" : null;
    case "P16-WIN":
      return has("feeds") || has("emptyFeeds") ? "feeds" : null;
    default:
      throw new Error("Unexpected sample");
  }
}

function classify(sample, frame) {
  if (frame.surfaces !== 1 || frame.windows !== 1 || frame.views?.length !== 1) {
    return { state: "incomplete", hint: null };
  }
  const view = frame.views[0];
  if (!view?.key || view.owned !== true || view.visible !== true || !Array.isArray(view.flags) ||
      !Number.isInteger(view.docs) || view.docs < 0) {
    return { state: "unobserved", hint: null };
  }
  const flags = view.flags;
  const hint = roleHint(sample, flags);
  let state;
  if (!view.enabled || view.modal !== false || view.dialogs !== 0) state = "dialog-signal";
  else if (flags.includes("demo") || flags.includes("demoTitle")) state = "demo";
  else if (flags.includes("agreement") || flags.includes("consent")) state = "agreement-signal";
  else if (flags.includes("auth") || flags.includes("accountHeading")) state = "auth-signal";
  else if (flags.includes("projectHint")) state = "project-signal";
  else if (flags.includes("intro") || flags.includes("setup")) state = "onboarding-signal";
  else if (!view.docs) state = "no-document-signal";
  else state = hint ? "role-hint" : "unknown";
  return { state, hint };
}

// A stable observation of a blocker is useful, but never evidence of write readiness.
// Track changes in state, owner-local window key and signals, independent of ordering.
export function reviewNativeRoles(sample, frames) {
  const points = frames.map(frame => {
    const { state, hint } = classify(sample, frame);
    const view = frame.views?.[0];
    const regions = view?.parts?.map(part =>
      JSON.stringify([part.kind, [...new Set(part.flags)].sort()])).sort();
    const identity = JSON.stringify([
      view?.key, view?.docs, view?.dialogs, view?.modal, view?.enabled, regions,
      state, hint, Array.isArray(view?.flags) ? [...new Set(view.flags)].sort() : [],
    ]);
    return { at: frame.at, state, hint, identity };
  });
  const final = points.at(-1);
  const usable = p => p && !["incomplete", "unobserved"].includes(p.state);
  let start = points.length - 1;
  while (start > 0 && points[start - 1].identity === final.identity &&
         points[start].at - points[start - 1].at <= 1500) start--;
  const count = usable(final) ? points.length - start : 0;
  const span = count ? final.at - points[start].at : 0;
  const timing = points.every((p, i) => Number.isFinite(p.at) && p.at >= 0 &&
    p.at <= 15000 && (!i || p.at > points[i - 1].at));
  return {
    hint: final?.hint ?? null,
    state: final?.state ?? "no-observation",
    count,
    span,
    steadySignal: timing && count >= 5 && span >= 4000,
  };
}
