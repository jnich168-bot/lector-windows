<script>
  import { onMount, tick } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import Icons from "./Icons.svelte";

  let rows = $state([]);
  let selected = $state("");
  let cursor = $state(0);
  let list;
  let serial = 0;
  let done = false;

  async function highlight(index) {
    cursor = index;
    await tick();
    list?.children[index]?.focus({ preventScroll: true });
    list?.children[index]?.scrollIntoView({ block: "nearest" });
  }

  function finish(id) {
    if (done) return;
    done = true;
    invoke("picker_done", {id}).catch(() => { done = false; });
  }

  async function refresh() {
    const ticket = ++serial;
    const data = await invoke("picker_data");
    if (ticket !== serial || !data) return;
    done = false;
    rows = data.choices;
    selected = data.selected;
    await highlight(Math.max(0, rows.findIndex(row => row.id === selected)));
  }

  function navigate(event) {
    const n = rows.length;
    if (event.key === "Escape" || event.key === "Tab") finish(null);
    else if (!n) return;
    else if (event.key === "Home") highlight(0);
    else if (event.key === "End") highlight(n - 1);
    else if (event.key === "ArrowUp") highlight((cursor + n - 1) % n);
    else if (event.key === "ArrowDown") highlight((cursor + 1) % n);
    else if (event.key === "Enter" || event.key === " ") finish(rows[cursor].id);
    else return;
    event.preventDefault();
  }

  onMount(() => {
    const sub = listen("refresh-picker", refresh, { target: "picker" });
    sub.then(refresh).catch(() => finish(null));
    return () => sub.then(unlisten => unlisten());
  });
</script>

<svelte:window onkeydown={navigate}/>
<div class="surface">
  <div role="menu" aria-label="Choose player" bind:this={list}>
    {#each rows as row, i (row.id)}
      <button role="menuitemradio" aria-checked={selected === row.id} title={row.label}
        tabindex={i === cursor ? 0 : -1} onfocus={() => cursor = i} onclick={() => finish(row.id)}>
        <Icons icon={row.id ? "play" : "source"} size={14}/>
        <span>{row.label}</span>
        {#if selected === row.id}<Icons icon="check" size={15}/>{/if}
      </button>
    {/each}
  </div>
</div>

<style>
  .surface {
    height: 100%; padding: 7px; border: 1px solid #ffffff32; border-radius: 13px;
    background: linear-gradient(155deg, #262831, #15161d);
  }
  [role=menu] { height: 100%; overflow-y: auto; scrollbar-width: thin; scrollbar-color: #ffffff44 transparent; }
  button {
    width: 100%; height: 36px; gap: 10px; padding: 0 10px; font-size: 12px;
    color: #f3f3f7; filter: none; justify-content: flex-start; border-radius: 7px;
  }
  button[aria-checked=true] { color: #aaf1d5; background: #75e6b810; }
  button:focus-visible { outline-offset: -2px; outline: 1px solid #ffffff83; }
  button:hover:enabled { background: #ffffff19; }
  button :global(svg) { flex-shrink: 0; }
  span { flex: 1; text-align: left; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
