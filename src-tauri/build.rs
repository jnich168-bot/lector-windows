fn main() {
    let commands = tauri_build::AppManifest::new().commands(&[
        "open_settings",
        "set_mode",
        "placement_info",
        "set_placement",
        "show_marker",
        "finish_marker",
        "media_sessions",
        "media_control",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands))
        .expect("could not build Lector");
}
