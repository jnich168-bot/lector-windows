# Lector for Windows

A small media dock for Windows 11 x64. Keep playback controls on the taskbar or another display while the original app plays your music, podcasts or books.

## Getting started

[Try the interactive demo](https://jnich168-bot.github.io/lector-windows/) · [Releases](https://github.com/jnich168-bot/lector-windows/releases) · [Report an issue](https://github.com/jnich168-bot/lector-windows/issues)

Check Releases for available installers. **Windows betas are unsigned.** Windows cannot verify the publisher and may warn you or block installation. Keep your security settings enabled. You can try the web demo without installing anything.

For the direct download, use `Lector-Setup.exe` from the official release. Setup installs for your Windows account. It uses Microsoft Edge WebView2 and may download the runtime from Microsoft. Open Lector from Start, choose a player, then select **Show my dock**. The preview is silent.

* **All media** follows the current Windows media session. Use the monitor icon to pin a session until you switch profiles or restart.
* **Spotify** filters for the desktop player. Use All media for a browser tab.
* **Books & podcasts** uses timed skips in compatible players. The source app controls which actions, artwork and timing are available.

Right-click the tray icon to change settings, return the dock to the taskbar or quit. The direct download checks for updates on startup and daily. Use the tray to disable automatic checks or check manually. Betas can upgrade to newer betas or a later stable version. Stable builds only offer stable updates. Lector asks before downloading and verifies each update with its own signing key before installation. Store builds leave updates and startup to Windows. To remove either edition use Windows Settings → Apps → Installed apps. See [privacy](PRIVACY.md) for data removal and [support](SUPPORT.md) for help.

## Build from source

Use x64 Windows, Node 22 or newer, npm, stable MSVC Rust, Visual Studio C++ build tools, the Windows SDK and WebView2. The first build needs internet access for dependencies and NSIS.

```powershell
npm ci
npm test
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml --release
npm run installer
```

The installer is under `src-tauri/target/release/bundle/nsis`. Local builds are unsigned by default. Use `npm run tauri -- dev` for live development after closing any running copy. Forks should replace the updater key, endpoint, repository checks and app identity before distributing their own builds. Plain Cargo builds have no updater. See [release instructions](RELEASING.md).

The project code is [MIT licensed](LICENSE). See [branding](BRANDING.md) and [third-party notices](THIRD-PARTY-NOTICES.txt). This is an independent project. Other product names belong to their owners.
