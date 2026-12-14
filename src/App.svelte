<script>
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { readPreferences } from "./lib/stores/preferences.js";
  import MediaDock from "./lib/MediaDock.svelte";
  import Icons from "./lib/Icons.svelte";

  let prefs = $state.raw(null);
  let position = $state("free");
  let error = $state("");
  let mode = $derived(prefs?.mode);

  async function settings() {
    try { await invoke("open_settings"); }
    catch { error = "Couldn’t open settings. Try again."; }
  }

  async function refresh(first = false) {
    const next = readPreferences();
    try {
      // A temporarily unavailable monitor must not prevent playback.
      position = await invoke("placement_info").then(info => info.position).catch(() => position);
      if (first && !next.mode) return await settings();
      await invoke("set_mode", {
        keepVisible: next.keepVisible, reveal: !prefs,
      });
      prefs = next;
      error = "";
    } catch {
      error = "Couldn’t connect. Choose a player.";
      await settings();
    }
  }

  onMount(() => {
    const events = [
      listen("placement-changed", event => position = event.payload, { target: "main" }),
      listen("tray-settings", settings, { target: "main" }),
      listen("settings-closed", () => refresh(), { target: "main" }),
    ];
    Promise.all(events).then(() => refresh(true)).catch(() => settings());
    return () => events.forEach(event => event.then(off => off()));
  });
</script>

{#if !mode || error}
  <div class="dock setup">
    <button onclick={settings}><Icons icon="settings" />{error || "Set up Lector"}<Icons icon="arrow" /></button>
  </div>
{:else}
  {#key mode}
    <MediaDock {mode} layout={prefs.layouts[mode]} {settings} {position} />
  {/key}
{/if}

<style>
  .setup button { font-weight: 600; width: auto; padding: 0 8px; gap: 10px; }
</style>
