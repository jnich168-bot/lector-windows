<script>
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { appName, eligible, hasClock, pausedSeek, selectSession, sessionCommand, transport, withPausedSeek } from "./stores/sessions.js";
  import { formatTime, speedOptions } from "./stores/player.js";
  import { profiles, useTint } from "./stores/preferences.js";
  import Icons from "./Icons.svelte";
  import BrowserButtons from "./BrowserButtons.svelte";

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
  let browser = $derived(mode === "browser");
  let pending = $state.raw(null);
  let reported = $derived(selectSession(sources, pinned, mode));
  let active = $derived(withPausedSeek(reported, pending));
  $effect(() => {
    if (pending && !active?.estimated) pending = null;
  });
  let title = $derived(active?.title || (active ? appName(active.appId)
    : loading ? "Connecting…" : failed ? "Windows media unavailable" : pinned ? "Player disconnected"
    : browser ? "Audible in browser" : mode === "spotify" ? "Spotify" : mode === "spoken" ? "Books & podcasts" : "All media"));
  let hint = $derived(loading ? "Looking for players" : failed ? "Retrying automatically" :
    pinned ? "Choose another player" : mode === "spotify" ? "Play in the Spotify desktop app" :
    browser ? "Open library · Pick player" :
    mode === "spoken" ? "Play a book or podcast in your app" : "Start playback in a Windows app");
  let secondary = $derived(active ? (!layout.source && active.artist) || appName(active.appId) : hint);
  let clock = $derived(hasClock(active));
  let controls = $derived(transport(active, layout));
  let playLabel = $derived(active?.playing ? "Pause" : "Play");
  let rate = $derived(active?.rate > 0 ? Math.round(active.rate * 100) / 100 : null);
  let auto = $derived(browser ? "Choose browser player" : mode === "spotify" ? "Spotify desktop" : "Follow Windows");
  let choosing = $state(false);
  let browserButtons = $state();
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

  async function chooseSource(event) {
    if (choosing) return;
    const rect = event.currentTarget.getBoundingClientRect();
    const choices = [{ id: "", label: auto }, ...sources.map(s => ({
      id: s.id, label: appName(s.appId) + " · " + (s.title || s.artist || "Untitled"),
    }))];
    choosing = true;
    try {
      const choice = await invoke("choose_source", {
        choices, selected: pinned, fraction: (rect.x + rect.width / 2) / window.innerWidth,
      });
      if (stopped || choice == null) return;
      if (choice && !sources.some(s => s.id === choice)) return message("Player disconnected");
      pinned = choice;
      notice = "";
    } catch { message("Couldn’t open player list"); }
    finally { choosing = false; }
  }

  async function send(action, value) {
    const source = reported;
    const command = sessionCommand(active, layout, action, value);
    if (!command || busy || stopped) return;
    busy = true;
    try {
      await invoke("media_control", command);
      if (browser && command.action === "seek" && !stopped && pinned === command.id) {
        pending = pausedSeek(source, command);
      }
      notice = "";
      if (action === "toggle") await browserButtons?.minimize(command.id);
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
  <div class="info" class:centered={layout.centered} title={active ? [title, active.artist, appName(active.appId), clock && formatTime(active.position) + " of " + formatTime(active.duration), active.estimated && "Requested position · waiting for browser clock"].filter(Boolean).join(" · ") : hint}>
    <div class="title">{title}</div>
    <div class="sub">
      {#if notice}{notice}
      {:else}{#if layout.time && clock}<span>{active.estimated ? "≈" : ""}{formatTime(active.position)}</span> · {/if}{secondary}{/if}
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
    {#if browser}
      <BrowserButtons {message} session={active} bind:this={browserButtons} />
    {/if}
    <button class="source" class:pinned={!!pinned} class:choose={browser && !active} title={"Choose player · " + (pinned ? active?.title || "Disconnected" : auto)}
      onclick={chooseSource} aria-label="Choose player" aria-haspopup="menu" aria-expanded={choosing}>
      <Icons icon="source" size={15} />
    </button>
    <button class="sm" title="Dock settings" aria-label="Dock settings" onclick={settings}><Icons icon="settings" size={15} /></button>
    <button class="sm" title="Hide to tray" aria-label="Hide to tray" onclick={() => dock.hide()}><Icons icon="hide"/></button>
  </div>
</div>

<style>
  .cover { display: grid; place-items: center; background: #16181b99; flex: none; }
  .source { display: grid; place-items: center; position: relative; width: 22px; height: 26px; border-radius: 6px; filter: drop-shadow(0 1px 2px #000); }
  .source:hover { background: #ffffff1f; }
  .source[aria-expanded=true] { background: #ffffff20; }
  .pinned { color: #9ee7c9; }
  .choose { color: #ffca81; }
  .sub { color: #ffffffbf; }
  .play:disabled { opacity: .55; }
</style>
