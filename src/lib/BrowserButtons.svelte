<script>
  import { invoke } from "@tauri-apps/api/core";
  import Icons from "./Icons.svelte";

  let { message, session } = $props();
  let opening = $state(false);
  let toggling = $state(false);
  const libraryLabel = "Open or return to Audible Australia library";
  const playerLabel = "Show or hide Audible player";
  const windowAction = action => invoke("browser_window", { action });

  // Only minimize on a dock transport action when the selected source is
  // the browser. Windows may also offer music apps and a separate WebView.
  export async function minimize(id) {
    if (session?.id !== id || !/^(?:chrome|msedge|firefox|zen|brave|vivaldi|opera)(?:[. ]|$)/i.test(session?.appId)) return;
    try { await windowAction("minimize"); }
    catch (error) {
      if (error === "minimize") message("Couldn’t minimize player");
    }
  }

  async function openLibrary() {
    if (opening) return;
    opening = true;
    try { await invoke("browser_library"); message(""); }
    catch (error) {
      message(error === "focus" ? "Choose the library in Chrome" : "Couldn’t open library");
    } finally { opening = false; }
  }

  async function togglePlayer() {
    if (toggling) return;
    toggling = true;
    try { await windowAction("toggle"); message(""); }
    catch (error) {
      message(error === "closed" ? "Open a book in Audible" :
        error === "multiple" ? "Multiple players open" : "Check the player window");
    } finally { toggling = false; }
  }
</script>

<button class="sm" disabled={opening} title={libraryLabel} aria-label={libraryLabel} onclick={openLibrary}>
  <Icons icon="browser" size={15} />
</button>
<button class="sm" disabled={toggling} title={playerLabel} aria-label={playerLabel} onclick={togglePlayer}>
  <Icons icon="grid" size={14} />
</button>
