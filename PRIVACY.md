# Lector for Windows privacy policy

Effective 15 December 2026 · Jack Nicholson

Lector works locally without a Lector account. It has no analytics, advertising, crash uploader or developer-operated playback service. Lector does not send your listening activity to its developer.

## While you listen

Lector asks Windows which apps are sharing media sessions. It reads player identifiers, titles, artist names, cover art, playback state, position, duration, speed and available controls. Windows may report several sessions even if you choose the Spotify filter. This information is used in memory to show the dock and send your commands to the selected player. Lector does not save a listening log or record audio. Other people who can see your screen may see the current title and artwork.

The dock also uses display geometry and window positions to place the overlay. It does not capture screen contents. Closing the dock to the tray keeps the app running. Choose **Quit Lector** to stop it.

## Optional browser shortcut

Choosing the book icon in the Audible profile opens the Australian library in Chrome or your default browser. The browser handles sign-in and playback under the website’s own privacy policy. Lector does not read the page or your sign-in details.

When you use the library button, Lector checks browser window titles and, if needed, Chrome tab labels through Windows accessibility to return to the library. To show or minimize the Cloud Player, Lector matches the browser application and window title. These checks run on your PC. Lector does not save tab labels, window titles or browsing history.

## On this PC

Lector saves your selected profile, button and appearance options, display identifiers, named snap points, visibility and position under your Windows account. WebView2 manages local storage and browser cache. If you enable **Start with Windows**, Lector registers its executable path in the current user's Windows startup settings. Disable it from the tray.

The direct download checks GitHub for updates on launch and then daily while running. Beta builds check public releases for new betas and stable versions. Stable builds check only the latest stable release. GitHub receives normal web request information, including your IP address. Lector sends no media details. You can turn off **Check automatically** in the tray, or check manually. Lector asks before downloading and verifies the update signature before installation. Windows beta installers have no Windows publisher signature. The Store edition uses Microsoft Store updates and does not check GitHub. Windows manages startup for that edition.

Settings can persist across upgrades and uninstall. To erase them in the direct download, quit and uninstall Lector, then remove only these Lector folders if they remain. Paste each path into File Explorer to locate it. For a Store installation, use Windows Settings to reset or uninstall the app.

* `%APPDATA%\com.byjacknicholson.lector`
* `%LOCALAPPDATA%\com.byjacknicholson.lector`

## Other services and support

Windows, WebView2 and your media apps operate under their own policies. Setup may contact Microsoft to install WebView2. Websites you choose to visit have their own hosting and privacy practices.

For a privacy request, contact [Jack Nicholson](https://byjacknicholson.com/#contact) and mention Lector. If you contact support, the details you choose to send are used to respond. Avoid sending personal listening data, passwords or account details. The developer cannot remotely read or delete settings on your PC.
