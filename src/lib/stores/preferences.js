export const profiles = [
  { id: "browser", title: "Audible", colour: "#ffba77", track: "The Crossing", artist: "Browser player" },
  { id: "spotify", title: "Spotify", colour: "#70dda1", track: "Night Drive", artist: "Sol Cortez" },
  { id: "spoken", title: "Books & podcasts", colour: "#c3abff", track: "Signal Hill", artist: "Ep. 42" },
  { id: "all", title: "All media", colour: "#81c8ff", track: "Ocean Avenue", artist: "North Shore" },
];

const key = "lector.v3.layout";
const flag = (value, fallback) => typeof value === "boolean" ? value : fallback;

export function layoutFor(id, source = {}) {
  const speech = id === "spoken" || id === "browser";
  const buttons = ["track", "skip", "auto"].includes(source?.buttons)
    ? source.buttons : speech ? "skip" : id === "spotify" ? "track" : "auto";
  return {
    artwork: flag(source?.artwork, true),
    progress: flag(source?.progress, true),
    time: flag(source?.time, id !== "spotify"),
    speed: flag(source?.speed, speech),
    centered: flag(source?.centered, false),
    source: flag(source?.source, false),
    backdrop: ["clear", "tint", "auto"].includes(source?.backdrop) ? source.backdrop : "auto",
    opacity: Number.isInteger(source?.opacity) && source.opacity >= 30 && source.opacity <= 100 ? source.opacity : 85,
    buttons,
    seconds: [10, 15, 30].includes(source?.seconds) ? source.seconds : 30,
  };
}

export function snapPoints(input) {
  if (!Array.isArray(input)) return [];
  const valid = n => Number.isFinite(n) && n >= 0 && n <= 1;
  return input.filter(p => typeof p?.monitor === "string" && p.monitor.length > 0 &&
    p.monitor.length <= 256 && valid(p.x) && valid(p.y))
    .map(({ name, monitor, x, y }, i) => ({
      name: typeof name === "string" && name.trim() ? name.trim().slice(0, 32) : "Point " + (i + 1),
      monitor, x, y,
    }));
}

export function activePoint(points, fixed) {
  return fixed ? points.findIndex(p => p.monitor === fixed.monitor &&
    Math.abs(p.x - fixed.x) < 1e-8 && Math.abs(p.y - fixed.y) < 1e-8) : -1;
}

export function preferences(value) {
  const mode = profiles.some(p => p.id === value?.mode) ? value.mode : null;
  const layouts = Object.fromEntries(profiles.map(({ id }) => [id, layoutFor(id, value?.layouts?.[id])]));
  return { mode, layouts, points: snapPoints(value?.points), keepVisible: flag(value?.keepVisible, true) };
}

export function readPreferences() {
  try {
    const data = localStorage.getItem(key);
    return preferences(JSON.parse(data));
  } catch { return preferences(null); }
}

export function useTint(layout, position) {
  return layout.backdrop === "tint" ||
    (layout.backdrop === "auto" && position !== "free" && position !== "fixed" && position !== "points");
}

export function savePreferences(value) {
  const next = preferences(value);
  if (!next.mode) throw new Error("Choose a player");
  localStorage.setItem(key, JSON.stringify(next));
}
