import { mount } from "svelte";
import { getCurrentWindow } from "@tauri-apps/api/window";

// Each import needs its own Vite preload list, including that window's CSS.
const views = {
  main: () => import("./App.svelte"),
  settings: () => import("./lib/Settings.svelte"),
  marker: () => import("./lib/Marker.svelte"),
  picker: () => import("./lib/SourcePicker.svelte"),
};

const loadView = views[getCurrentWindow().label];
loadView().then(({ default: Component }) => mount(Component, { target: document.getElementById("app") }));
