<script>
  let { icon, size = 16, seconds = 30 } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
  {#if icon === "play"}
    <path fill="currentColor" stroke="none" d="M6 3 21 12 6 21Z" />
  {:else if icon === "pause"}
    <path fill="currentColor" stroke="none" d="M6 4h4v16H6zm8 0h4v16h-4z"/>
  {:else if icon === "back" || icon === "forward"}
    <path d={icon === "forward" ? "M13 5l7 7-7 7" : "M11 5l-7 7 7 7"}/>
    <text x={icon === "forward" ? 7 : 17} y="15" text-anchor="middle" font-size="9" font-weight="600" fill="currentColor" stroke="none">{seconds}</text>
  {:else if icon === "previous" || icon === "next"}
    <g transform={icon === "previous" ? "translate(24 0) scale(-1 1)" : undefined}>
      <path d="M5 5l11 7L5 19z" fill="currentColor" stroke-width="1.3"/><path d="M19 5v14" stroke-width="2.5"/>
    </g>
  {:else if icon === "all"}
    <path d="M2 10v4m5-9v14m5-17v20m5-15v10m5-8v6"/>
  {:else if icon === "spotify"}
    <path d="M9 17V6l12-3v12M9 10l12-3" />
    <ellipse cx="5.5" cy="18" rx="3.5" ry="3" fill="currentColor" /><ellipse cx="17.5" cy="16" rx="3.5" ry="3" fill="currentColor"/>
  {:else if icon === "browser"}
    <path d="M12 6C9 4 5 4 2 5v14c3-1 7-1 10 1 3-2 7-2 10-1V5c-3-1-7-1-10 1Zm0 0v14" stroke-width="1.7" />
  {:else if icon === "spoken"}
    <rect x="8" y="2" width="8" height="14" rx="4"/><path d="M5 11v1a7 7 0 0 0 14 0v-1m-7 7v4"/>
  {:else if icon === "locate"}
    <circle cx="12" cy="12" r="8"/><path d="M12 1v5m0 12v5M1 12h5m12 0h5M9 12h6M12 9v6"/>
  {:else if icon === "center"}
    <path d="M3 5h18M7 10h10M3 15h18M7 20h10"/>
  {:else if icon === "contrast"}
    <circle cx="12" cy="12" r="9"/><path d="M12 3a9 9 0 0 0 0 18z" fill="currentColor"/>
  {:else if icon === "settings"}
    <path d="M3 7h7m4 0h7M3 17h3m4 0h11"/><circle cx="12" cy="7" r="2.5"/><circle cx="8" cy="17" r="2.5"/>
  {:else if icon === "source"}
    <rect x="2" y="4" width="20" height="14" rx="2" /><path d="m7 22 5-6 5 6z" fill="currentColor" />
  {:else if icon === "close"}
    <path d="M5 5l14 14M5 19 19 5" />
  {:else if icon === "check"}
    <path d="m5 12 4 4 10-10" stroke-width="2.6" />
  {:else if icon === "hide"}
    <path d="M5 12h14" />
  {:else if icon === "grid"}
    <path d="M3 3h7v7H3zm11 0h7v7h-7zM3 14h7v7H3zm11 0h7v7h-7z" />
  {:else if icon === "reset"}
    <path d="M3 11a9 9 0 1 1 2 7M3 5v6h6" />
  {:else if icon === "enter"}
    <path d="M20 5v7a3 3 0 0 1-3 3H4m5-5-5 5 5 5" />
  {:else if icon === "artwork"}
    <rect x="3" y="3" width="18" height="18" rx="4"/><circle cx="9" cy="9" r="1"/><path d="m4 18 5-5 3 3 5-6 4 5"/>
  {:else if icon === "time"}
    <circle cx="12" cy="12" r="9"/><path d="M12 6v6l4 2"/>
  {:else if icon === "progress"}
    <path d="M2 12h5m5 0h10"/><circle cx="9" cy="12" r="2.5"/>
  {:else if icon === "speed"}
    <path d="M3 18a10 10 0 1 1 18 0M12 14l5-5M6 13h1m0-5 1 1m4-4v1"/><circle cx="12" cy="14" r="1"/>
  {:else if icon === "skip"}
    <path d="M3 13a9 9 0 1 0 9-9H8m4-3L8 4l4 4m0 2v4l3 1" />
  {:else if icon === "arrow"}
    <path d="M3 12h17m-6-6 6 6-6 6" />
  {/if}
</svg>
