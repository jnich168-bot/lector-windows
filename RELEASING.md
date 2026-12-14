# Releasing Lector

Pushes to main and pull requests run the Windows checks. They never publish an installer. The only publication job is a manual run of **Actions → Windows → Run workflow** on main with an exact version tag. Leave the field empty to test only.

## Direct download

1. Synchronise the version in package.json, package-lock.json, the Rust manifest and lockfile, and the Tauri configuration. Update the dependency notices, run the tests and push the reviewed code.
2. Build from the exact public main commit on a trusted Windows machine. Set `LECTOR_CERT_THUMBPRINT` to the SHA-1 identifier of your trusted code-signing certificate in the current user's personal certificate store. Run `npm ci` and `npm run installer`. The signing configuration uses SHA-256 and timestamping. Without a certificate the output is for local tests only.
3. Verify the Windows publisher and timestamp on both setup and the installed application. Test clean install, upgrade, desktop media sessions and uninstall. Copy the signed setup into an empty directory as `Lector-Setup.exe`. Sign that final, unchanged file with the Tauri signer and the private key matching `src-tauri/updater.pub`. Keep the key outside Git and away from CI.
4. Run `node scripts/release.mjs prepare DIRECTORY vX.Y.Z`. Verify the resulting update metadata with `node scripts/release.mjs verify DIRECTORY vX.Y.Z`. Create a GitHub draft release for that tag targeting the full commit SHA with exactly the setup EXE, its .sig, latest.json and SHA256SUMS.txt. Leave the tag uncreated until publication.
5. After approval, run the manual Windows workflow for the draft tag. It checks main, the test results, the draft assets, Windows trust, updater signature and checksums. Only then can it publish that draft. Check the website link and verify an update from an older installed version. Keep the key backed up securely. A change of trusted public key requires a migration release.

The website uses GitHub's latest stable release. The standalone app checks the matching signed installer via the update manifest. Store installs have no in-app updater. For forks, change both GitHub addresses, the signing key and application identifiers before shipping anything.

## Microsoft Store

Use `npm run store -- --test-identity` to validate packaging on Windows with the Windows SDK. Never submit that package. After registration and app name reservation, set `STORE_IDENTITY_NAME`, `STORE_PUBLISHER`, `STORE_DISPLAY_NAME` and `STORE_PUBLISHER_DISPLAY_NAME` from the Partner Center product identity. Run `npm run store` to create the unsigned x64 MSIX under `src-tauri/target/store`. Only Microsoft signs the Store distribution. No workflow submits it.

The packaged desktop app needs full trust for its native tray and window positioning. The globalMediaControl capability lets the user select and operate Windows media sessions. Startup is disabled by default and managed by Windows. Verify those features on a Store test installation. The [privacy policy](https://jnich168-bot.github.io/lector-windows/privacy.html) and [support page](https://jnich168-bot.github.io/lector-windows/support.html) are published with the web demo.
