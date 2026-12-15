<script>
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import icon from "../../assets/icon.svg";
  import Position from "./Position.svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { profiles, layoutFor, readPreferences, savePreferences, activePoint } from "./stores/preferences.js";
  import DockPreview from "./DockPreview.svelte";
  import Glass from "./Glass.svelte";
  import Icons from "./Icons.svelte";

  const current = getCurrentWindow();
  const saved = readPreferences();
  const switches = [["artwork", "Artwork"], ["progress", "Progress bar"], ["time", "Elapsed time"], ["speed", "Playback speed"]];
  const hues = { browser: 0, spotify: -78, spoken: 32, all: -22 };
  let mode = $state(saved.mode ?? "all");
  let layouts = $state(saved.layouts);
  let layout = $derived(layouts[mode]);
  let profile = $derived(profiles.find(p => p.id === mode));
  let tab = $state("Player");
  let position = $state("free");
  let monitor = $state("");
  let initial = $state.raw(null);
  let points = $state(saved.points);
  let keepVisible = $state(saved.keepVisible);
  let selected = $state(0);
  let picking = $state(false);
  let point = $derived(position === "points" ? points[selected] : null);
  let saving = $state(false);
  let note = $state("");

  onMount(() => {
    invoke("placement_info").then(info => {
      initial = info;
      const index = activePoint(points, info.fixed);
      selected = Math.max(index, 0);
      position = index >= 0 ? "points" : info.position;
      monitor = info.monitor || info.monitors[0]?.id || "";
    }).catch(() => note = "Display settings unavailable");
  });

  let help = $derived({
    browser: "Choose your book with the monitor. The four squares show or hide the player.",
    spotify: "Control Spotify on your desktop through Windows.",
    spoken: "Skip by time in compatible audiobook and podcast apps.",
    all: "Follow the active Windows player or pin one from the dock."
  }[mode]);

  async function apply() {
    if (saving || picking || (position === "points" && !point)) return;
    saving = true;
    try {
      const lock = point ? "fixed" : position;
      if (initial && (point || lock !== initial.position ||
          (lock !== "free" && lock !== "fixed" && monitor !== initial.monitor))) {
        await invoke("set_placement", { position: lock, monitor, point });
      }
      savePreferences({ mode, layouts, points, keepVisible });
      await current.close();
    } catch {
      note = "Couldn’t save. Check display and storage.";
      saving = false;
    }
  }

  function keyboard(event) {
    if (event.target.closest("select")) return;
    if (event.key === "Escape") current.close();
    if (event.target.closest(".choice") && ["ArrowLeft", "ArrowRight"].includes(event.key)) {
      event.preventDefault();
      const index = profiles.findIndex(p => p.id === mode);
      const step = event.key === "ArrowRight" ? 1 : -1;
      const next = (index + profiles.length + step) % profiles.length;
      mode = profiles[next].id;
      document.querySelectorAll(".choice")[next].focus();
    }
    if (event.key === "Enter" && !event.target.closest("button")) apply();
  }
</script>

<svelte:window onkeydown={keyboard}/>
<main style:--hue={hues[mode] + "deg"}>
  <Glass />
  <header>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="brand" onmousedown={event => { if (!event.button) current.startDragging(); }}>
      <img src={icon} width="22" height="22" alt="" draggable="false"/>Lector
    </div>
    <nav aria-label="Dock settings">
      {#each ["Player", "Style", "Position"] as name}
        <button disabled={picking} aria-pressed={tab === name} onclick={() => tab = name}>{name}</button>
      {/each}
    </nav>
    <button class="close" aria-label="Close settings" title="Close (Esc)" onclick={() => current.close()}><Icons icon="close" size={14}/></button>
  </header>

  <div class="preview">
    {#key mode}<DockPreview {profile} {layout} {position} />{/key}
  </div>

  <section class="configuration">
    {#if tab === "Position"}
      {#if initial}
        <Position bind:position bind:monitor bind:points bind:selected bind:picking monitors={initial.monitors} />
        <button class="option visibility" role="switch" aria-checked={keepVisible}
          aria-label="Keep dock visible" aria-describedby="visibility-hint" disabled={picking}
          onclick={() => keepVisible = !keepVisible}>
          <Icons icon="source" size={16}/>
          <span>Keep dock visible
            <small id="visibility-hint">Stay on top when you switch apps or play on another display.</small>
          </span>
          <span class="switch"></span>
        </button>
      {:else}
        <p>{note || "Finding displays…"}</p>
      {/if}
    {:else if tab === "Style"}
      <div class="strip" role="group" aria-label="Dock background">
        {#each [["auto", "Automatic"], ["clear", "Clear"], ["tint", "Tinted"]] as [value, label]}
          <button aria-pressed={layout.backdrop === value} onclick={() => layout.backdrop = value}>{label}</button>
        {/each}
      </div>
      <p>{layout.backdrop === "auto" ? "Add a dark background when the dock snaps to a screen edge."
        : layout.backdrop === "clear" ? "Let your desktop show through the dock." : "Keep the controls readable against bright backgrounds."}</p>
      <div class="options">
        {#each [["centered", "Centre text"], ["source", "Show player name"]] as [key, title]}
          <button class="option" role="switch" aria-checked={layout[key]} aria-label={title}
            onclick={() => layout[key] = !layout[key]}>
            <Icons icon={key === "centered" ? "center" : "source"} size={16}/>{title}<span class="switch"></span>
          </button>
        {/each}
      </div>
      <label class="row" class:muted={layout.backdrop === "clear"}>
        <span><Icons icon="contrast" size={16}/>Tint opacity</span>
        <input type="range" min="30" max="100" step="5" aria-label="Tint opacity" disabled={layout.backdrop === "clear"}
          bind:value={layout.opacity} />
        <output>{layout.opacity}%</output>
      </label>
      <p class="caption">Style is saved for {profile.title}.</p>
    {:else}
      <div class="strip" role="group" aria-label="Choose a player">
        {#each profiles as item}
          <button class="choice" aria-pressed={item.id === mode} aria-label={item.title}
            onclick={() => mode = item.id}>
            <Icons icon={item.id} size={15}/>
            {item.title}
          </button>
        {/each}
      </div>
      <p role="status">{help}</p>

      <div class="options">
        {#each switches as [key, title]}
          <button class="option" role="switch" aria-checked={layout[key]} aria-label={title}
            title={key === "speed" ? "Shown when the player allows speed changes" : title}
            onclick={() => layouts[mode][key] = !layout[key]}>
            <Icons icon={key} size={16}/>{title}<span class="switch"></span>
          </button>
        {/each}
      </div>
      <div class="row">
        <span><Icons icon="settings" size={16}/>
          Side buttons
        </span>
        <select aria-label="Side buttons" bind:value={layout.buttons}>
          <option value="auto">Automatic</option>
          <option value="track">Previous / next</option>
          <option value="skip">Timed skips</option>
        </select>
        {#if layout.buttons !== "track"}
          <div class="strip interval" role="group" aria-label="Skip interval">
            {#each [10, 15, 30] as seconds}
              <button aria-label={seconds + " seconds"} aria-pressed={layout.seconds === seconds}
                onclick={() => layouts[mode].seconds = seconds}>{seconds}s</button>
            {/each}
          </div>
        {/if}
      </div>
    {/if}
  </section>

  <footer>
    {#if note}
      <small role="alert" class="warning">{note}</small>
    {:else if tab === "Position"}
      <button class="reset" disabled={!initial || position === "free" || picking} onclick={() => position = "free"}><Icons icon="reset" size={14}/>Unlock dock</button>
    {:else}
      <button class="reset" onclick={() => layouts[mode] = layoutFor(mode)}><Icons icon="reset" size={14}/>Reset layout</button>
    {/if}
    <button class="apply" disabled={saving || picking || (position === "points" && !point)} onclick={apply}>{point && tab === "Position" ? "Snap to point" : saved.mode ? "Save changes" : "Show my dock"}<Icons icon="enter" size={15}/></button>
  </footer>
</main>

<style>
  main {
    isolation: isolate; position: relative; overflow: hidden;
    display: flex; flex-direction: column; height: 100%;
    color: #f6f6f8; color-scheme: dark;
    font: 13px/1.35 "Segoe UI Variable Text", "Segoe UI", sans-serif;
    background: linear-gradient(150deg, #202134a8, #1e1e29a3 35%, #15151daf 78%),
      radial-gradient(ellipse at 76% 2%, #6883c664, transparent 74%);
    box-shadow: inset 0 0 0 1px #ffffff28;
  }
  header, .brand, .row, .row span, footer { display: flex; align-items: center; }
  header { height: 48px; z-index: 1; padding: 0 15px 0 20px; }
  .brand { flex: 1; height: 100%; gap: 8px; font-weight: 630; letter-spacing: -.4px; font-size: 15px; color: #fff; text-shadow: 0 1px 6px #0b0c1838; }
  button { filter: none; width: auto; height: auto; font-weight: 500; }
  button:active:enabled { transform: none; }
  nav { display: flex; gap: 3px; padding: 3px; border-radius: 20px; background: #11121a52; margin-right: 18px; box-shadow: 0 0 0 1px #ffffff12; }
  nav button { color: #ffffffb8; font-size: 12px; height: 24px; padding: 0 15px; border-radius: 15px; }
  nav button[aria-pressed=true] { color: #fff; background: #ffffff24; box-shadow: inset 0 1px #ffffff28, 0 1px 4px #0001; }
  input[type=range] { width: 185px; accent-color: #9c9bff; cursor: pointer; }
  output { width: 36px; text-align: right; font-variant-numeric: tabular-nums; }
  .muted { opacity: .48; }
  .configuration .caption { margin: 4px auto 0; text-align: left; padding: 0 3px; }
  .close { width: 24px; height: 24px; color: #ffffffdf; background: #ffffff14; border-radius: 50%; box-shadow: inset 0 0 0 1px #ffffff16; }
  .close:hover:enabled { background: #ffffff32; }
  .preview { padding: 9px 0 35px; }
  section { position: relative; margin: 0 24px; }
  .configuration :global(.strip) {
    display: flex; align-items: center; gap: 2px; padding: 4px; background: #07070d4d; border-radius: 14px;
    box-shadow: inset 0 1px 3px #0002, 0 1px #ffffff12, 0 0 0 1px #ffffff08;
  }
  .configuration :global(.strip button) {
    flex: 1 0 auto; width: auto; filter: none; font-weight: 500; border-radius: 10px; height: 32px; gap: 7px; padding: 0 7px;
    font-size: 12px; letter-spacing: -.1px; color: #ffffffb8;
    transition: background .18s, box-shadow .18s, color .18s;
  }
  .configuration :global(.strip button:hover:enabled) { background-color: #ffffff0e; color: white; }
  .configuration :global(.strip button:focus-visible), .option:focus-visible { outline: 1px solid #d6d6ff99; outline-offset: 1px; }
  .configuration :global(.strip button[aria-pressed=true]) {
    color: white; background: linear-gradient(172deg,#ffffff2b,#ffffff1a);
    box-shadow: inset 0 1px #ffffff35, inset 0 0 0 1px #ffffff0c, 0 2px 5px #09091638;
  }
  .configuration :global(p) { color: #e3e4f1bf; text-align: center; font-size: 12px; margin: 10px 0 14px; letter-spacing: .05px; }
  footer .warning { color: #f9cea0; }
  .options { display: grid; grid-template-columns: 1fr 1fr; column-gap: 38px; padding: 0 3px; }
  .option, .row span { justify-content: flex-start; height: 42px; gap: 10px; font-weight: 410; color: #ececf2; }
  .option :global(svg), .row :global(svg) { color: #d8daebbd; stroke-width: 1.65; }
  .option:hover:enabled { background: transparent; }
  .visibility { width: 100%; height: 50px; padding: 0 4px; margin-top: 9px; border-top: 1px solid #ffffff13; text-align: left; border-radius: 0; }
  .visibility small { display: block; color: #e3e4f1bf; font-size: 11.5px; margin-top: 2px; }
  .switch {
    position: relative; width: 32px; height: 19px; border-radius: 15px; background: #ffffff2e; margin-left: auto;
    box-shadow: inset 0 1px 2px #0002, inset 0 0 0 1px #ffffff0e; transition: background .18s ease;
  }
  .option:hover .switch { filter: brightness(1.1); }
  .switch::after {
    content: ""; position: absolute; left: 2px; top: 2px; width: 15px; height: 15px; border-radius: 50%;
    background: linear-gradient(#fff, #eeeef3); box-shadow: 0 1px 3px #0004; transition: transform .2s cubic-bezier(.2,.8,.1,1);
  }
  .option[aria-checked=true] .switch { background: linear-gradient(145deg, #8789fc, #645de5); box-shadow: inset 0 1px #ffffff3d; }
  .option[aria-checked=true] .switch::after { transform: translateX(13px); }
  .row { gap: 9px; height: 52px; margin: 5px 3px 0; border-top: 1px solid #ffffff13; }
  .row span { flex: 1; }
  .configuration .interval { padding: 3px; border-radius: 10px; }
  .configuration .interval button { font-size: 11.5px; height: 23px; width: 46px; border-radius: 7px; font-variant-numeric: tabular-nums; }
  .configuration :global(select) { font: inherit; font-size: 12px; padding: 4px 7px; color: #ececee; border: 1px solid #ffffff20; border-radius: 9px; background: #ffffff09; cursor: pointer; }
  .configuration :global(option) { background: #25252d; }
  footer { margin-top: auto; height: 68px; border-top: 1px solid #ffffff12; justify-content: space-between; padding: 0 24px; background: #08080c15; }
  .reset { color: #ffffffaf; font-weight: 440; gap: 7px; padding: 7px 4px; font-size: 12px; }
  .reset:hover:enabled { background: none; color: #fff; }
  .apply { color: #17171c; font-size: 12.5px; padding: 0 15px 0 17px; height: 34px; font-weight: 600; gap: 12px; border-radius: 18px;
    background: linear-gradient(#fff, #e7e8ed); box-shadow: inset 0 -1px 1px #bbbcc4, 0 1px 6px #0003; }
  .apply :global(svg) { opacity: .65; }
  .apply:hover:enabled { background: white; }
  .apply:active:enabled { transform: scale(.98); }
  @media (prefers-reduced-transparency: reduce) { main { background-color: #19202c; } }
  @media (prefers-reduced-motion: reduce) { .switch, .switch::after, .configuration :global(.strip button) { transition: none; } }
</style>
