// Offline timing diagnostics, never permission to select a target or submit a payload.
export const observationGapMs = 1500;

export function observationQuality(times) {
  const missing = { maxGapMs: null, overLimit: null, gaps: [] };
  if (!Array.isArray(times) || !times.length) return { status: "missing", ...missing };
  if (times.some((t, i) => !Number.isFinite(t) || t < 0 || (i && t <= times[i - 1]))) {
    return { status: "invalid", ...missing };
  }
  if (times.length < 2) return { status: "single", ...missing };
  const gaps = [];
  let maxGapMs = 0;
  for (let i = 1; i < times.length; i++) {
    const from = times[i - 1], to = times[i];
    maxGapMs = Math.max(maxGapMs, to - from);
    if (to - from > observationGapMs) gaps.push({ from, to, duration: to - from });
  }
  return { status: gaps.length ? "sparse" : "regular", maxGapMs, overLimit: gaps.length, gaps };
}
