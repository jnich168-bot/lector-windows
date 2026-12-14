<script>
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { appName, eligible, hasClock, selectSession, sessionCommand, transport } from "./stores/sessions.js";
  import { formatTime, speedOptions } from "./stores/player.js";
  import { profiles, useTint } from "./stores/preferences.js";
  import Icons from "./Icons.svelte";

  let { mode, layout, settings, position } = $props();
  const dock = getCurrentWindow();
  let sessions = $state.raw([]);
  let pinned = $state("");
  let loading = $state(true);
  let failed = $state(false);
  let busy = $state(false);
  let notice = $state("");
  let timer, messageTimer, stopped = false, inFlight = false;
  let sources = $derived(eligible(sessions, mode));
  let active = $derived(selectSession(sources, pinned));
  let title = $derived(active?.title || (active ? appName(active.appId)
    : loading ? "Connecting…" : failed ? "Windows media unavailable" : pinned ? "Player disconnected"
    : mode === "spotify" ? "Spotify" : mode === "spoken" ? "Books & podcasts" : "All media"));
  let hint = $derived(loading ? "Looking for players" : failed ? "Retrying automatically" :
    pinned ? "Choose another player" : mode === "spotify" ? "Play in the Spotify desktop app" :
    mode === "spoken" ? "Play a book or podcast in your app" : "Start playback in a Windows app");
  let secondary = $derived(active ? (!layout.source && active.artist) || appName(active.appId) : hint);
  let clock = $derived(hasClock(active));
  let controls = $derived(transport(active, layout));
  let playLabel = $derived(active?.playing ? "Pause" : "Play");
  let rate = $derived(active?.rate > 0 ? Math.round(active.rate * 100) / 100 : null);
  let auto = $derived(mode === "spotify" ? "Spotify desktop" : "Follow Windows");
  let profile = $derived(profiles.find(p => p.id === mode));

  async function poll() {
    if (inFlight || stopped) return;
    clearTimeout(timer);
    inFlight = true;
    try {
      const list = await invoke("media_sessions");
      if (stopped) return;
      sessions = list;
      failed = false;
    } catch {
      failed = true;
      sessions = [];
    } finally {
      inFlight = false;
      loading = false;
      if (!stopped) timer = setTimeout(poll, failed ? 4500 : 1000);
    }
  }

  function message(text) {
    notice = text;
    clearTimeout(messageTimer);
    messageTimer = setTimeout(() => notice = "", 3600);
  }

  async function send(action, value) {
    const command = sessionCommand(active, layout, action, value);
    if (!command || busy || stopped) return;
    busy = true;
    try {
      await invoke("media_control", command);
      notice = "";
    } catch {
      message("Player declined the command");
    } finally {
      busy = false;
      await poll();
    }
  }

  onMount(() => {
    const events = [
      listen("tray-play-pause", () => send("toggle"), { target: "main" }),
      listen("startup-error", () => message("Windows startup failed"), { target: "main" }),
    ];
    poll();
    return () => {
      stopped = true;
      clearTimeout(timer);
      clearTimeout(messageTimer);
      events.forEach(event => event.then(off => off()));
    };
  });

  function drag(event) {
    if (position === "free" && event.button === 0 && !event.target.closest("button, select, label")) dock.startDragging();
  }
</script>

{#snippet side(forward)}
  {@const action = forward ? "forward" : "back"}
  {@const label = controls.skip ? (forward ? "Forward " : "Back ") + layout.seconds + " seconds"
    : forward ? "Next track" : "Previous track"}
  {#if controls.back || controls.forward}
    <button disabled={!controls[action] || busy} onclick={() => send(action)} aria-label={label} title={label}>
      <Icons icon={controls.skip ? action : forward ? "next" : "previous"} seconds={layout.seconds}/>
    </button>
  {/if}
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="dock" class:locked={position !== "free"} class:tinted={useTint(layout, position)}
  style:--tint={layout.opacity / 100} onmousedown={drag} oncontextmenu={event => { event.preventDefault(); settings(); }}>
  {#if layout.artwork}
    <div class="cover" style:color={profile.colour}>
      {#if active?.artwork}<img src={active.artwork} alt="" />
      {:else}<Icons icon={mode} size={17}/>{/if}
    </div>
  {/if}
  <div class="info" class:centered={layout.centered} title={active ? [title, active.artist, appName(active.appId), clock && formatTime(active.position) + " of " + formatTime(active.duration)].filter(Boolean).join(" · ") : hint}>
    <div class="title">{title}</div>
    <div class="sub">
      {#if layout.time && clock}<span>{formatTime(active.position)}</span> · {/if}{notice || secondary}
    </div>
  </div>

  {#if layout.progress && clock}
    {@const percent = active.position * 100 / active.duration}
    <div class="mini-progress" role="progressbar" aria-valuenow={Math.round(percent)} aria-label="Playback progress">
      <div style:width={percent + "%"}></div>
    </div>
  {/if}
  <div class="controls">
    {@render side(false)}
    <button class="play" disabled={!controls.toggle || busy} title={active ? playLabel : hint} aria-label={playLabel}
      onclick={() => send("toggle")}>
      <Icons icon={active?.playing ? "pause" : "play"} size={18} />
    </button>
    {@render side(true)}
    {#if controls.speed}
      <select class="speed" value={rate ?? ""} aria-label="Playback speed" title="Change playback speed"
        disabled={busy} onchange={event => {
          const requested = Number(event.currentTarget.value);
          event.currentTarget.value = String(rate ?? "");
          send("rate", requested);
        }}>
        {#if !rate}<option disabled value="">Rate</option>{/if}
        {#each speedOptions(rate) as speed}<option value={speed}>{speed}x</option>{/each}
      </select>
    {/if}
  </div>
  <div class="divider"></div>
  <div class="destinations">
    <label class="source" class:pinned={!!pinned} title={"Choose player · " + (pinned ? active?.title || "Disconnected" : auto)}>
      <Icons icon="source" size={15} />
      <select aria-label="Choose player" bind:value={pinned}>
        <option value="">{auto}</option>
        {#if pinned && !active}<option value={pinned} disabled>Disconnected</option>{/if}
        {#each sources as session (session.id)}
          <option value={session.id}>{appName(session.appId)} · {session.title || session.artist || "Untitled"}</option>
        {/each}
      </select>
    </label>
    <button class="sm" title="Dock settings" aria-label="Dock settings" onclick={settings}><Icons icon="settings" size={15} /></button>
    <button class="sm" title="Hide to tray" aria-label="Hide to tray" onclick={() => dock.hide()}><Icons icon="hide"/></button>
  </div>
</div>

<style>
  .cover { display: grid; place-items: center; background: #16181b99; flex: none; }
  .source { display: grid; place-items: center; position: relative; width: 22px; height: 26px; border-radius: 6px; filter: drop-shadow(0 1px 2px #000); }
  .source:hover { background: #ffffff1f; }
  .source:focus-within { outline: 1px solid #fff; }
  .pinned { color: #9ee7c9; }
  .source select { position: absolute; inset: 0; width: 100%; height: 100%; cursor: pointer; color-scheme: dark; opacity: 0; }
  .sub { color: #ffffffbf; }
  .play:disabled { opacity: .55; }
</style>
