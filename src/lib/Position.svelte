<script>
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { activePoint } from "./stores/preferences.js";
  import Icons from "./Icons.svelte";

  let { position = $bindable(), monitor = $bindable(), monitors,
    points = $bindable(), selected = $bindable(), picking = $bindable() } = $props();
  let current = $derived(points[selected]);
  let warning = $state("");

  async function place(edit) {
    if (picking) return;
    picking = true;
    warning = "";
    let unlisten;
    try {
      unlisten = await getCurrentWindow().once("marker-finished", ({ payload }) => {
        picking = false;
        if (!payload) return;
        const same = activePoint(points, payload);
        if (same >= 0 && (!edit || same !== selected)) {
          warning = "A point already exists here. Choose Move to adjust it.";
          selected = same;
          return;
        }
        if (edit) {
          points[selected] = { ...payload, name: current.name };
        } else {
          let number = points.length + 1;
          while (points.some(p => p.name === "Point " + number)) number++;
          points.push({ ...payload, name: "Point " + number });
          selected = points.length - 1;
        }
        requestAnimationFrame(() => document.querySelector(".point-name")?.select());
      });
      await invoke("show_marker", { point: edit ? current : null });
    } catch {
      unlisten?.();
      picking = false;
      warning = "Couldn’t open the marker. Try again.";
    }
  }

  function remove() {
    points.splice(selected, 1);
    warning = "";
    selected = Math.max(0, Math.min(selected, points.length - 1));
    if (!points.length) position = "free";
  }
  const anchors = [
    ["top-left", "Top left"], ["top-center", "Top centre"], ["top-right", "Top right"],
    ["bottom-left", "Bottom left"], ["bottom-center", "Bottom centre"], ["bottom-right", "Bottom right"],
  ];
  let snapped = $derived(position !== "free" && position !== "fixed" && position !== "points");
  let last = $state("bottom-right");
  $effect(() => { if (snapped) last = position; });
</script>

<div class="strip" role="group" aria-label="Position mode">
  <button disabled={picking} aria-pressed={position === "free"} onclick={() => position = "free"}>Drag freely</button>
  <button disabled={picking} aria-pressed={position === "fixed"} onclick={() => position = "fixed"}>Lock here</button>
  <button disabled={picking} aria-pressed={snapped} onclick={() => position = last}>Snap to edge</button>
  <button disabled={picking} aria-pressed={position === "points"} onclick={() => position = "points"}>Snap points</button>
</div>

{#if position === "points"}
  <p role="status">{picking ? "Drag the marker on your desktop, then choose Use this spot." :
    warning || (current ? "Select a saved spot, then snap the dock to it." : "Place a marker anywhere on your desktop to save a spot.")}</p>
  {#if current}
    <div class="point-row">
      <select aria-label="Saved snap point" disabled={picking} bind:value={selected} onchange={() => warning = ""}>
        {#each points as point, i}
          <option value={i}>{point.name || "Untitled"} · {monitors.find(m => m.id === point.monitor)?.label.split(" · ")[0] ?? "Disconnected"}</option>
        {/each}
      </select>
      <button class="action" disabled={picking} onclick={() => place(false)}>+ Add point</button>
    </div>
    <div class="point-row">
      <input class="point-name" aria-label="Point name" disabled={picking} maxlength="32" placeholder="Name this point" bind:value={current.name} />
      <button class="action" disabled={picking} onclick={() => place(true)}>Move</button>
      <button class="action remove" disabled={picking} onclick={remove}>Remove</button>
    </div>
  {:else}
    <div class="no-points">
      <button disabled={picking} onclick={() => place(false)}>
        <Icons icon="locate" size={20}/>{picking ? "Placing marker…" : "Add snap point"}
      </button>
    </div>
  {/if}
{:else}
<p>
  {#if position === "free"}Drag the dock by its title or pick a spot on the screen below.
  {:else if position === "fixed"}Keep the dock exactly where it is and prevent dragging.
  {:else if position.startsWith("bottom-")}Use a free spot on the taskbar, or sit just above it if it’s full.
  {:else}Lock the dock to the top of this display, even after a restart.{/if}
</p>
<div class="placement">
  <div class="monitor" role="group" aria-label="Snap to a screen position">
    {#each anchors as [id, label]}
      <button title={label} aria-label={label} aria-pressed={position === id} onclick={() => position = id}></button>
    {/each}
  </div>
  <div class="fields">
    <label>Display
      <select disabled={!snapped} bind:value={monitor}>
        {#each monitors as display}
          <option value={display.id}>{display.label}</option>
        {/each}
      </select>
    </label>
    <label>Anchor
      <select disabled={!snapped} bind:value={position}>
        {#if !snapped}<option value={position}>Current spot</option>{/if}
        {#each anchors as [id, label]}<option value={id}>{label}</option>{/each}
      </select>
    </label>
  </div>
</div>
{/if}

<style>
  .point-row { display: flex; gap: 9px; align-items: center; padding: 0 3px; height: 48px; }
  .point-row + .point-row { border-top: 1px solid #ffffff14; }
  .point-row select, .point-name {
    height: 34px; min-width: 0; flex: 1; border-radius: 9px; color: #f5f5fb;
    border: 1px solid #ffffff20; padding: 0 10px; font: inherit; background: #ffffff0d;
  }
  .point-name { user-select: text; background: #12121e42; }
  .point-name:focus { outline: 1px solid #ada8ec; }
  .action, .no-points button { width: auto; filter: none; background: #ffffff12; border-radius: 9px; height: 34px; padding: 0 16px; font-size: 12px; }
  .remove { color: #e0dbe3; }
  .remove:hover:enabled { color: #ffcecb; background: #fd655019; }
  .no-points { display: grid; padding: 4px 0; }
  .no-points button { gap: 10px; height: 88px; color: #e7e6fc; background: #8584f70b; border: 1px dashed #b7b5ff59; border-radius: 14px; font-size: 13px; }
  .placement { display: flex; align-items: center; gap: 29px; padding: 0 4px; height: 96px; }
  .monitor {
    display: grid; grid-template-columns: repeat(3, 1fr); align-content: space-between;
    position: relative; width: 176px; height: 86px; padding: 4px; border-radius: 12px;
    background: radial-gradient(ellipse at 20% 115%, #9984b971, transparent 65%),
      linear-gradient(140deg, #3a3b51, #222333 70%);
    box-shadow: inset 0 0 0 1px #ffffff36, 0 3px 8px #0002, inset 0 0 0 4px #11111a8a;
  }
  .monitor::after { content: ""; position: absolute; left: 30%; right: 30%; bottom: -7px;
    height: 3px; border-radius: 3px; background: #ffffff35; }
  .monitor button { width: 100%; height: 30px; }
  .monitor button::before { content: ""; border-radius: 4px; width: 30px; height: 7px; background: #ffffff47; }
  .monitor button:hover:enabled::before { background: #fffb; }
  .monitor button[aria-pressed=true]::before { background: white; box-shadow: 0 0 0 3px #8b88ff, 0 0 14px #9390ffb8; }
  .fields { flex: 1; }
  label { display: flex; justify-content: space-between; align-items: center; height: 46px; }
  label + label { border-top: 1px solid #ffffff14; }
  select { width: 180px; height: 30px; }
  select:disabled { opacity: .65; cursor: default; }
</style>
