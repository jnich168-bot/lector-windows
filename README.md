# Lector Media Dock

Skip a track, rewind a podcast or speed up an audiobook without switching windows. Lector puts media controls on your Windows 11 taskbar or anywhere on your desktop. Audio stays in your usual app.

<!-- microsoft-store -->

**[Download Lector 3.1.3 beta for Windows 11 x64](https://github.com/jnich168-bot/lector-windows/releases/download/v3.1.3-beta/Lector-Setup.exe)** · [Release notes and checksums](https://github.com/jnich168-bot/lector-windows/releases/tag/v3.1.3-beta)

This beta is unsigned. Windows cannot verify the publisher and may warn you or block installation. Keep Windows security enabled.

**[Try the interactive demo](https://lectordock.com/)** &nbsp; · &nbsp; [Get help](https://lectordock.com/support) &nbsp; · &nbsp; [Report a bug](https://github.com/jnich168-bot/lector-windows/issues) &nbsp; · &nbsp; [Support on Ko-fi](https://ko-fi.com/jacknicholson)

<p align="center">
  <a href="https://lectordock.com/">
    <picture>
      <source media="(prefers-reduced-motion: reduce)" srcset="https://lectordock.com/screenshots/lector-social.png">
      <img src="https://lectordock.com/screenshots/lector-demo.gif" width="100%" alt="Try Lector’s interactive demo. The dock skips a song, rewinds a podcast from 12:34 to 12:04 and sets an audiobook to 1.5× speed.">
    </picture>
  </a>
</p>

Enjoyed the demo? **Star Lector** at the top of this page to save it for later and help other people find it.

## Using Lector

- **Follow the music.** Pick All media to follow the active Windows session. Use the monitor icon to pin a player. The Spotify profile follows the desktop app.
- **Skip back a sentence.** Books & podcasts offers 10, 15 and 30 second jumps and playback speed controls when the player supports them.
- **Listen with Audible Australia.** Choose the Audible profile and click the book icon to open your library in Chrome or your default browser. Start a book, then pick it with the monitor icon. The four squares minimize or restore the Cloud Player window. Lector is independent of Audible and Amazon.
- **Make room on your desktop.** Choose the controls you use, adjust the tint and opacity, then save a position for each display.

| Books & podcasts | Appearance | Display and position |
| :---: | :---: | :---: |
| [![Playback settings with 30 second skips](https://lectordock.com/screenshots/02-podcasts.png)](https://lectordock.com/screenshots/02-podcasts.png) | [![Style controls with a tinted background](https://lectordock.com/screenshots/03-style.png)](https://lectordock.com/screenshots/03-style.png) | [![Dock position and display settings](https://lectordock.com/screenshots/04-position.png)](https://lectordock.com/screenshots/04-position.png) |

Select a screenshot for the full view. The examples use sample media.

## Get Lector

The [browser demo](https://lectordock.com/) works without installation. The Microsoft Store release is pending. You can [build from source](#build-from-source) today. The app needs Windows 11 x64, Microsoft Edge WebView2 and a player that shares a Windows media session.

<details>
<summary>Direct downloads and setup</summary>

Download `Lector-Setup.exe` from [official releases](https://github.com/jnich168-bot/lector-windows/releases). Run the installer to add Lector to the Start menu for your Windows account. Setup may fetch WebView2 from Microsoft. Lector verifies in-app updates with a separate signing key.

</details>

Open Lector from Start, choose a player and select **Show my dock**. Start playback in your usual app. The settings preview is silent. Right-click the tray icon to open settings, return the dock to the taskbar or quit.

<details>
<summary>Updates, privacy and removal</summary>

The direct download checks for updates on startup and daily. Use the tray to disable automatic checks or check manually. Betas can upgrade to newer betas or a later stable version. Stable builds only offer stable updates. Lector asks before downloading and verifies updates with its own signing key. Microsoft Store builds leave updates and startup to Windows.

Lector works locally without a Lector account and keeps no listening history. Remove the app from Windows Settings → Apps → Installed apps. See [privacy and data removal](PRIVACY.md) or [support](SUPPORT.md) for details.

</details>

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

## Licence

The project code is [MIT licensed](LICENSE). See [branding](BRANDING.md) and [third-party notices](THIRD-PARTY-NOTICES.txt). Website artwork and screenshots are outside the code licence. This is an independent project. Other product names belong to their owners.
