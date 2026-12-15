// Only an explicit player choice may override Windows' current session.
// Pins last until this dock closes. Session IDs must never be used as book IDs.
export function eligible(sessions, mode) {
  if (mode === "spotify") {
    return sessions.filter(s => /^(?:Spotify(?:\.exe)?|SpotifyAB\.SpotifyMusic_[^!]+!Spotify|.*[\\/]Spotify\.exe)$/i.test(s.appId));
  }
  return ["spoken", "all", "browser"].includes(mode) ? sessions : [];
}

export function selectSession(sessions, id, mode) {
  if (id) return sessions.find(session => session.id === id) ?? null;
  // Windows identifies a media session, never a particular website.
  if (mode === "browser") return null;
  return sessions.find(s => s.current) ?? sessions.find(s => s.playing) ?? sessions[0] ?? null;
}

export function appName(appId) {
  if (!appId) return "Windows";
  const name = appId.split(/[\\/]/).at(-1).split("!")[0].split("_")[0].replace(/\.exe$/i, "");
  if (/^SpotifyAB\.SpotifyMusic$/i.test(name)) return "Spotify";
  if (/^msedge$/i.test(name)) return "Edge";
  return name.slice(0, 40) || "Windows";
}

export function hasClock(session) {
  return Number.isFinite(session?.duration) && session.duration > 0 &&
    Number.isFinite(session.position) && session.position >= 0 && session.position <= session.duration;
}

// Chrome can accept several seeks while continuing to publish the same
// paused timeline. Keep only the last accepted target for that exact clock.
export function pausedSeek(source, command) {
  if (command?.action !== "seek" || command.id !== source?.id || source.playing ||
      !source.canSeek || !hasClock(source) || !Number.isFinite(command.value) ||
      command.value < 0 || command.value > source.duration || command.value === source.position) return null;
  const { id, appId, title, duration, position } = source;
  return { id, appId, title, duration, position, target: command.value };
}

export function withPausedSeek(source, pending) {
  if (!source || !pending || source.playing || !source.canSeek ||
      source.id !== pending.id || source.appId !== pending.appId || source.title !== pending.title ||
      source.duration !== pending.duration || source.position !== pending.position) return source;
  return { ...source, position: pending.target, estimated: true };
}

export function transport(session, layout) {
  const seek = session?.canSeek && hasClock(session);
  const tracks = session?.canPrevious || session?.canNext;
  const skip = layout.buttons === "skip" || (layout.buttons === "auto" && !tracks);
  return {
    skip,
    back: !!(skip ? seek : session?.canPrevious),
    forward: !!(skip ? seek : session?.canNext),
    toggle: !!(session?.playing ? session.canPause : session?.canPlay),
    speed: !!(layout.speed && session?.canRate),
  };
}

export function sessionCommand(session, layout, action, value = null) {
  if (!session?.id) return null;
  const controls = transport(session, layout);
  const command = { id: session.id, action, value: null };
  if (action === "toggle" && controls.toggle) {
    command.action = session.playing ? "pause" : "play";
  } else if ((action === "back" || action === "forward") && controls[action]) {
    if (controls.skip) {
      const delta = action === "back" ? -layout.seconds : layout.seconds;
      command.action = "seek";
      command.value = Math.max(0, Math.min(session.position + delta, session.duration));
    } else command.action = action === "back" ? "previous" : "next";
  } else if (action === "rate" && controls.speed && Number.isFinite(value) && value >= .5 && value <= 3) {
    command.value = value;
  } else return null;
  return command;
}
