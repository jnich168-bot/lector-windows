import test from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { eligible, pausedSeek, selectSession, sessionCommand, transport, withPausedSeek } from "../src/lib/stores/sessions.js";
import { preferences, layoutFor } from "../src/lib/stores/preferences.js";

const layout = layoutFor("browser");
const music = { id: "music", current: true, playing: true, appId: "Spotify.exe" };
const book = { id: "book", appId: "Chrome", position: 65, duration: 100, canPlay: true, canPause: true, canSeek: true };
const list = [music, book];

test("successive skips follow the accepted position until Chrome updates the paused clock", () => {
  const original = {...book, position: 405.125, duration: 750};
  let pending = null;
  for (const [action, target] of [["back",375.125],["back",345.125],["forward",375.125],["forward",405.125]]) {
    const command = sessionCommand(withPausedSeek(original, pending), layout, action);
    assert.equal(command.value, target);
    pending = pausedSeek(original, command);
    assert.equal(withPausedSeek(original, pending).position, target);
  }
  assert.equal(pending, null);
});

test("resume, clock updates, different sessions and books invalidate the estimate", () => {
  const pending = pausedSeek(book, sessionCommand(book, layout, "forward"));
  assert.equal(withPausedSeek(book, pending).estimated, true);
  for (const changed of [{playing:true}, {position:95}, {position:4}, {id:"x"}, {title:"new"}, {duration:120}, {canSeek:false}]) {
    const next = {...book, ...changed};
    assert.equal(withPausedSeek(next,pending), next);
  }
  assert.equal(withPausedSeek(null,pending),null);
  assert.equal(pausedSeek(book,{id:"music", action:"seek", value:0}),null);
});

test("browser profile is opt-in, keeping all existing preferences", () => {
  assert.equal(preferences(null).mode, null);
  for (const mode of ["all", "spoken", "spotify", "browser"]) {
    assert.equal(preferences({mode}).mode, mode);
  }
  assert.equal(layout.buttons,"skip");
  assert.equal(layout.seconds,30);
});

test("never guess the website from an app, title, or current player", () => {
  assert.equal(selectSession(list, "", "browser"), null);
  assert.equal(selectSession([book], "", "browser"), null);
  assert.equal(selectSession(eligible(list, "browser"), "book", "browser"), book);
  assert.equal(selectSession([music], "book", "browser"), null);
  assert.equal(selectSession(list, "", "all"), music);
  assert.equal(sessionCommand(null,layout,"toggle"), null);
});

test("only send supported Windows media commands to the chosen session", () => {
  assert.deepEqual(sessionCommand(book,layout,"toggle"), {id:"book",action:"play",value:null});
  assert.deepEqual(sessionCommand({...book, playing:true},layout,"toggle"), {id:"book",action:"pause",value:null});
  assert.deepEqual(sessionCommand(book,layout,"back"), {id:"book",action:"seek",value:35});
  assert.equal(sessionCommand({...book, canSeek:false},layout,"forward"), null);
  assert.equal(sessionCommand(book,layout,"rate",1.5), null);
  assert.equal(transport(book,layout).speed,false);
});

test("browser shortcuts are local-only and preserve the Windows update channel", () => {
  const json = name => JSON.parse(readFileSync("src-tauri/" + name, "utf8"));
  const config = json("tauri.conf.json");
  assert.equal(config.identifier, "com.byjacknicholson.lector");
  assert.equal(config.bundle.active, true);
  assert.ok(config.plugins?.updater?.pubkey);
  assert.match(config.app.security.csp,/frame-src 'none'/);
  const picker = json("capabilities/picker.json");
  assert.deepEqual(picker.windows, ["picker"]);
  assert.deepEqual(picker.permissions.filter(p => !p.startsWith("core:")).sort(), ["allow-picker-data","allow-picker-done"]);
  assert.ok(json("capabilities/default.json").permissions.includes("allow-choose-source"));
  for (const name of readdirSync("src-tauri/capabilities")) {
    const capability = json("capabilities/" + name);
    assert.ok(!capability.remote);
    if (capability.permissions.some(p => p.startsWith("allow-browser-") || p === "allow-choose-source")) assert.deepEqual(capability.windows,["main"]);
    if (capability.permissions.some(p => p.startsWith("allow-picker-"))) assert.deepEqual(capability.windows,["picker"]);
    assert.doesNotMatch(JSON.stringify(capability),/control-player|report-playback|open-player/);
  }
});
