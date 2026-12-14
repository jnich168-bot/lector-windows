<script>
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { invoke } from "@tauri-apps/api/core";
  import Icons from "./Icons.svelte";

  let error = $state(false);
  let closing = false;
  async function finish(accept) {
    if (closing) return;
    closing = true;
    try { await invoke("finish_marker", { accept }); }
    catch { closing = false; error = true; }
  }
  function key(event) {
    if (event.key === "Escape") finish(false);
    if (event.key === "Enter" && !event.target.closest("button")) finish(true);
  }
</script>

<svelte:window onkeydown={key}/>
<div class="marker">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="grip" onmousedown={event => { if (!event.button) getCurrentWindow().startDragging(); }}>
    <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
      <path stroke-width="2.7" d="M5 3h.1M5 8h.1M5 13h.1M11 3h.1M11 8h.1M11 13h.1"/>
    </svg>
    {error ? "Try placing the marker again" : "Drag to position your dock"}
  </div>
  <button class="confirm" onclick={() => finish(true)}><Icons icon="check" size={13}/>Use this spot</button>
  <button aria-label="Cancel placement" title="Cancel (Esc)" onclick={() => finish(false)}><Icons icon="close" size={14}/></button>
</div>

<style>
  .marker {
    height: 100%; display: flex; align-items: center; gap: 6px; padding: 0 7px 0 12px;
    border-radius: 11px; border: 1px solid #c6c4ff; color: white; background: #21222ffc;
    box-shadow: inset 0 0 14px #8885ef32; font-size: 12px;
  }
  .grip { display: flex; align-items: center; flex: 1; height: 100%; gap: 10px; cursor: grab; }
  .grip:active { cursor: grabbing; }
  svg { color: #c2bfff; }
  button { filter: none; }
  .confirm, .confirm:hover:enabled {
    width: auto; background: #eeecff; color: #191a22; font-weight: 600; border-radius: 7px;
    padding: 0 10px; gap: 5px; font-size: 11.5px;
  }
</style>
