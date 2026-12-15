<script>
  import Icons from "./Icons.svelte";
  import { formatTime } from "./stores/player.js";

  import { useTint } from "./stores/preferences.js";

  let { profile, layout, position } = $props();
  let longForm = $derived(profile.id === "spoken" || profile.id === "browser");
  let length = $derived(longForm ? 11320 : 228);
  let elapsed = $derived(longForm ? 4321 : 88);
  let playing = $state(false);
  let alternate = $state(false);
  const rate = 1.2;
  let skip = $derived(layout.buttons === "skip");

  $effect(() => {
    if (!playing) return;
    const timer = setInterval(() => {
      elapsed = Math.min(elapsed + (layout.speed ? rate : 1), length);
      if (elapsed >= length) playing = false;
    }, 1000);
    return () => clearInterval(timer);
  });

  function step(direction) {
    if (skip) elapsed = Math.min(length, Math.max(0, elapsed + direction * layout.seconds));
    else {
      alternate = !alternate;
      elapsed = 0;
    }
  }
</script>

<div class="sample" class:tinted={useTint(layout, position)} class:clear={layout.backdrop === "clear"}
  style:--tint={layout.opacity / 100} role="group" aria-label="Dock preview">
  {#if layout.artwork}
    <svg class="jacket" viewBox="0 0 40 40" width="33" height="33" stroke="none" aria-hidden="true">
      <defs>
        <linearGradient id="sunset" x2="0" y2="1">
          <stop stop-color="#132943"/><stop offset=".28" stop-color="#657493"/>
          <stop offset=".56" stop-color="#fec28e"/><stop offset="1" stop-color="#f58453"/>
        </linearGradient>
      </defs>
      <g stroke="none">
        <path fill="url(#sunset)" d="M0 0h40v40H0z"/>
        <circle cx="26" cy="17" r="6" fill="#fff5c4"/>
        <path fill="#876373" d="M0 22 7 19 16 24 27 19 34 21 40 17V40H0z"/>
        <path fill="#383957" d="M0 16 8 22 14 23 26 28 40 23V40H0z"/>
        <path fill="#17263d" d="M0 33 11 29 21 28 32 24 40 21V40H0z"/>
        <path fill="#0d1725" d="M0 25 8 27 19 34 33 35 40 36V40H0z"/>
        <path fill="#ffeca8" d="m25 28-7 2 6 1-4 2 7 2-4-2 3-2-6-1z"/>
      </g>
    </svg>
  {/if}
  <div class="demo-title" class:centered={layout.centered}>
    <strong>{alternate ? "Still Harbour" : profile.track}</strong>
    <small>{layout.time ? formatTime(elapsed) + " · " : ""}{layout.source ? (profile.id === "spoken" ? "Podcasts" : profile.title) : profile.artist}</small>
  </div>
  {#if layout.progress}<div class="line"><div style:width={elapsed / length * 100 + "%"}></div></div>{/if}
  <button aria-label={skip ? "Preview rewind" : "Preview previous"} onclick={() => step(-1)}>
    <Icons icon={skip ? "back" : "previous"} seconds={layout.seconds} size={17}/>
  </button>
  <button class="play" aria-label={playing ? "Pause preview" : "Play preview"} onclick={() => {
    if (elapsed >= length) elapsed = 0;
    playing = !playing;
  }}>
    <Icons icon={playing ? "pause" : "play"} size={18}/>
  </button>
  <button aria-label={skip ? "Preview forward" : "Preview next"} onclick={() => step(1)}>
    <Icons icon={skip ? "forward" : "next"} seconds={layout.seconds} size={17}/>
  </button>
  {#if layout.speed && profile.id !== "browser"}<strong class="rate">{rate}×</strong>{/if}
  <div class="divider"></div>
  <div class="trailing">
    {#if profile.id === "browser"}
      <Icons icon="browser" size={14}/><Icons icon="grid" size={13}/>
    {/if}
    <Icons icon="source" size={15}/>
    <Icons icon="settings" size={14}/><Icons icon="hide" size={14}/>
  </div>
</div>

<style>
  .sample {
    position: relative;
    display: flex; align-items: center; gap: 5px;
    background: linear-gradient(124deg, #302d416e 2%, #12142585 65%, #3734415e);
    backdrop-filter: blur(24px) saturate(1.25);
    width: 434px; height: 58px; padding: 0 13px; margin: auto;
    border: 1px solid #ffffff40; border-radius: 19px;
    box-shadow: 0 12px 26px -9px #0508178a, 0 3px 5px #06092520, inset 0 1px #ffffff33, inset 0 -1px 4px #ffffff15;
    font-size: 11px; text-shadow: 0 1px 4px #0005;
  }
  .sample.tinted { background: rgb(17 18 23 / var(--tint)); }
  .sample.clear { background: transparent; backdrop-filter: none; border-color: transparent; box-shadow: none; }
  .jacket { border-radius: 6px; margin-right: 4px; box-shadow: 0 2px 6px #10142766; flex: none; }
  .demo-title { flex: 2 0 auto; line-height: 1.35; min-width: 0; white-space: nowrap; }
  .demo-title small, .demo-title strong { display: block; overflow: hidden; text-overflow: ellipsis; }
  .demo-title small { display: block; font-size: 9.5px; color: #ffffffbf; font-variant-numeric: tabular-nums; }
  .demo-title strong { font-size: 11.5px; font-weight: 600; }
  .line { margin: 0 3px; min-width: 16px; flex: 1 3 70px; height: 2px; border-radius: 1px; background: #ffffff42; }
  .line div { height: 100%; background: white; border-radius: inherit; transition: width .3s; }
  .play { box-shadow: 0 2px 8px #10132636; }
  .trailing { display: flex; align-items: center; gap: 9px; padding-left: 3px; }
  .rate { min-width: 30px; text-align: center; font-variant-numeric: tabular-nums; font-weight: 600; }
</style>
