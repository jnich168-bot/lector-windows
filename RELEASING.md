# Releasing Lector

Pushes to main and pull requests run the Windows checks. They never publish an installer. The only publication job is a manual run of **Actions → Windows → Run workflow** on main with an exact version tag. Leave the field empty to test only.

## Direct download

Use a higher numeric version for every release, including the first stable release after a beta. Windows and the updater compare the three numeric components. The beta suffix belongs to the GitHub tag. Synchronise package.json, package-lock.json, Cargo.toml, Cargo.lock and tauri.conf.json. Review dependency notices and tests. Build from the exact public main commit on a trusted Windows machine after `npm ci`.

* **Beta** — Leave `LECTOR_CERT_THUMBPRINT` unset and run `npm run installer -- --beta`. Use the file ending in `_x64-beta-setup.exe`. Check that both setup and the installed application report `NotSigned`. Use a tag such as `v3.1.1-beta`. Mark the draft as a prerelease and disclose the unsigned installer and possible Windows warnings in its notes.
* **Stable** — Set `LECTOR_CERT_THUMBPRINT` to the SHA-1 identifier of a trusted code-signing certificate in the current user's personal certificate store. Run `npm run installer`. Check the Windows publisher and timestamp on both setup and the installed application. Use a tag such as `v3.1.2` and a regular draft. An unsigned build of this channel is only for local tests.

1. Test clean install, upgrade, desktop media sessions and uninstall. Copy the final installer into an empty directory as `Lector-Setup.exe`. In both channels sign that unchanged file with the Tauri signer and the private key matching `src-tauri/updater.pub`. Keep the key outside Git and away from CI. Back it up securely. Changing keys requires a migration release.
2. Run `node scripts/release.mjs prepare DIRECTORY TAG` and `node scripts/release.mjs verify DIRECTORY TAG`. Create the appropriate GitHub draft for that tag targeting the full commit SHA with exactly the setup EXE, its .sig, latest.json and SHA256SUMS.txt. Leave the tag uncreated until publication.
3. After approval, run the manual Windows workflow for the exact draft tag. It checks main, the tests, draft assets, Windows signature status, updater signature and checksums. Betas remain prereleases. Check the website link and verify an update from an older installation.

The website prefers the latest stable release. Until one exists it can show a complete beta with an unsigned installer warning. Beta installations check the newest numeric release among published beta and stable tags. Stable installations use GitHub's latest stable release exclusively. Store installs have no in-app updater. Forks should update the GitHub addresses, signing key and application identifiers before distributing their own builds.

## Microsoft Store

Use `npm run store -- --test-identity` to validate packaging on Windows with the Windows SDK. Never submit that package. After registration and app name reservation, set `STORE_IDENTITY_NAME`, `STORE_PUBLISHER`, `STORE_DISPLAY_NAME` and `STORE_PUBLISHER_DISPLAY_NAME` from the Partner Center product identity. Run `npm run store` to create the unsigned x64 MSIX under `src-tauri/target/store`. Only Microsoft signs the Store distribution. No workflow submits it.

The packaged desktop app needs full trust for its native tray and window positioning. The globalMediaControl capability lets the user select and operate Windows media sessions. Startup is disabled by default and managed by Windows. Verify those features on a Store test installation. The [privacy policy](https://jnich168-bot.github.io/lector-windows/privacy.html) and [support page](https://jnich168-bot.github.io/lector-windows/support.html) are published with the web demo.
