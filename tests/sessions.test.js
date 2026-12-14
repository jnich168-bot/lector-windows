import test from "node:test";
import assert from "node:assert/strict";
import { appName, eligible, hasClock, selectSession, sessionCommand, transport } from "../src/lib/stores/sessions.js";
import { layoutFor, preferences, readPreferences, savePreferences, useTint, activePoint } from "../src/lib/stores/preferences.js";

const song = {
  id: "native-a", appId: "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify",
  playing: true, position: 75, duration: 360, canPlay: true, canPause: true, canNext: true, canPrevious: true,
  canSeek: true, canRate: true,
};
const spoken = layoutFor("spoken");
const music = layoutFor("spotify");

test("first run requires a choice and spoken audio defaults to skips", () => {
  assert.equal(preferences(null).mode, null);
  assert.equal(preferences({ mode: "obsolete" }).mode, null);
  assert.deepEqual(layoutFor("spoken"), {
    artwork: true, progress: true, time: true, speed: true,
    centered: false, source: false, backdrop: "auto", opacity: 85, buttons: "skip", seconds: 30,
  });
  assert.equal(music.buttons, "track");
  assert.equal(spoken.buttons, "skip");
});

test("layouts are independent and unsupported preferences cannot replace defaults", () => {
  const value = preferences({ mode: "all", layouts: {
    spoken: { seconds: 15, artwork: false }, all: { time: false, seconds: 900, buttons: "invalid" },
  }});
  assert.equal(value.layouts.spoken.seconds, 15);
  assert.equal(value.layouts.all.seconds, 30);
  assert.equal(value.layouts.all.time, false);
  assert.equal(value.layouts.all.buttons, "auto");
  assert.equal(value.layouts.spoken.artwork, false);
});

test("dock visibility defaults on for upgrades and stays independent of the player", () => {
  assert.equal(preferences(null).keepVisible, true);
  assert.equal(preferences({ mode: "all", points: [] }).keepVisible, true);
  assert.equal(preferences({ keepVisible: "false" }).keepVisible, true);
  const disabled = preferences({ mode: "all", keepVisible: false });
  assert.equal(preferences({ ...disabled, mode: "spotify" }).keepVisible, false);
});

test("settings survive reload and never persist per-session metadata", () => {
  let data;
  globalThis.localStorage = { getItem: () => data, setItem: (_, value) => data = value };
  try {
    const prefs = preferences({ mode: "spotify" });
    prefs.layouts.spotify.time = true;
    prefs.keepVisible = false;
    prefs.points = [{ name: "Desk", monitor: "A", x: 0.25, y: 0.98 }];
    savePreferences({ ...prefs, pinned: song });
    assert.deepEqual(readPreferences(), prefs);
    assert.ok(!data.includes(song.id));
    data = "invalid";
    assert.equal(readPreferences().mode, null);
    assert.throws(() => savePreferences({ mode: "invalid" }));
  } finally { delete globalThis.localStorage; }
});

test("snap points retain only usable positions and match fixed locks across displays", () => {
  const location = { monitor: "A", x: 0.6, y: 0.98 };
  const { points } = preferences({ points: [
    null, {}, { ...location, x: -1 }, { ...location, y: Infinity }, { ...location, monitor: "" },
    { ...location, name: "  Work  ", title: "Unrelated data" },
    { ...location, monitor: "B", name: " " },
  ]});
  assert.deepEqual(points, [
    { ...location, name: "Work" },
    { ...location, monitor: "B", name: "Point 2" },
  ]);
  assert.equal(activePoint(points, null), -1);
  assert.equal(activePoint(points, { ...location, x: 0.6000000000000001 }), 0);
  assert.equal(activePoint(points, { ...location, monitor: "B" }), 1);
  assert.equal(activePoint(points, { ...location, x: 0.61 }), -1);
  assert.deepEqual(preferences({ points: "bad" }).points, []);
});

test("style is per profile and automatic tint follows only screen anchors", () => {
  const { layouts } = preferences({ mode: "spoken", layouts: {
    spoken: { centered: true, source: true, backdrop: "clear", opacity: 65 },
    all: { opacity: 0, backdrop: "custom", centered: "true" },
  }});
  assert.equal(layouts.spoken.centered, true);
  assert.equal(layouts.spoken.source, true);
  assert.equal(layouts.spoken.opacity, 65);
  assert.equal(useTint(layouts.spoken, "bottom-left"), false);
  assert.deepEqual(layouts.all, layoutFor("all"));
  for (const pos of ["free", "fixed"]) assert.equal(useTint(layouts.all, pos), false);
  for (const pos of ["top-left", "bottom-center", "bottom-right"]) assert.equal(useTint(layouts.all, pos), true);
  assert.equal(useTint(layoutFor("all", { backdrop: "tint" }), "free"), true);
});

test("Spotify targets desktop sessions without inferring the app from a page title", () => {
  const browser = { id: "browser", appId: "Chrome", title: "Spotify", current: true };
  const win32 = { id: "win32", appId: "C:\\Apps\\Spotify.exe" };
  const sessions = [browser, song, win32, { appId: "Spotify Helper.exe" }];
  assert.deepEqual(eligible(sessions, "spotify"), [song, win32]);
  assert.deepEqual(eligible(sessions, "obsolete"), []);
  assert.equal(appName(song.appId), "Spotify");
  assert.equal(appName(win32.appId), "Spotify");
  assert.equal(selectSession(eligible(sessions, "all"), "").id, browser.id);
  assert.equal(selectSession(eligible(sessions, "spotify"), "").id, song.id);
});

test("a pinned session cannot fall through to another tab or app", () => {
  const second = { ...song, id: "native-b", current: true };
  assert.equal(selectSession([song, second], song.id), song);
  assert.equal(selectSession([second], song.id), null);
  assert.equal(selectSession([], ""), null);
  assert.equal(sessionCommand(selectSession([second], song.id), music, "toggle"), null);
  assert.deepEqual(sessionCommand(song, music, "toggle"), { id: song.id, action: "pause", value: null });
});

test("automatic mode prefers tracks and uses timed skips on seek-only sources", () => {
  const layout = layoutFor("all");
  assert.equal(sessionCommand(song, layout, "forward").action, "next");
  const podcast = { ...song, canNext: false, canPrevious: false };
  assert.deepEqual(sessionCommand(podcast, layout, "back"), { id: song.id, action: "seek", value: 45 });
  assert.equal(sessionCommand(podcast, music, "forward"), null);
  assert.equal(sessionCommand({ ...podcast, position: 4 }, spoken, "back").value, 0);
  assert.equal(sessionCommand({ ...podcast, position: 350 }, spoken, "forward").value, 360);
});

test("missing capabilities disable the corresponding commands", () => {
  const radio = { ...song, canRate: false, canPause: false, canSeek: false, duration: null };
  for (const action of ["toggle", "forward", "back", "rate"]) {
    assert.equal(sessionCommand(radio, spoken, action, 1.2), null);
  }
  assert.equal(transport(song, music).speed, false);
  assert.equal(sessionCommand(song, spoken, "rate", 1.2).value, 1.2);
  for (const value of [NaN, 0, 3.1, Infinity]) assert.equal(sessionCommand(song, spoken, "rate", value), null);
  for (const position of [null, NaN, Infinity, -5, 365]) {
    assert.equal(hasClock({ ...song, position }), false);
    assert.equal(sessionCommand({ ...song, position }, spoken, "back"), null);
  }
});
