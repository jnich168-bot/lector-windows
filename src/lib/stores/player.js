// Use integer tenths to avoid labels such as 1.2000000000000002.
const RATES = Array.from({ length: 26 }, (_, index) => (index + 5) / 10);
export function speedOptions(current) {
  const rates = new Set([...RATES, 0.75, 1.25, 1.75]);
  // Reflect speeds set in the full player even if they fall between presets.
  if (Number.isFinite(current) && current > 0) rates.add(current);
  return [...rates].sort((a, b) => a - b);
}

export function formatTime(seconds) {
  if (!Number.isFinite(seconds) || seconds < 0) return "0:00";
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = String(Math.floor(seconds % 60)).padStart(2, "0");
  return h ? `${h}:${String(m).padStart(2, "0")}:${s}` : `${m}:${s}`;
}
