<p align="center"><img src="assets/ozil-512.png" width="112" alt="Özil logo"></p>

<h1 align="center">Özil</h1>

<p align="center"><b>A lightweight web browser for Windows, written in Rust and rendered by Microsoft Edge WebView2.</b></p>

<p align="center">
  <a href="https://github.com/StariX37/Ozil/releases">Releases</a>
  &nbsp;·&nbsp; <a href="https://github.com/StariX37/Ozil/issues">Issues</a>
  &nbsp;·&nbsp; <a href="#building-from-source">Build</a>
  &nbsp;·&nbsp; <a href="CONTRIBUTING.md">Contributing</a>
  &nbsp;·&nbsp; <a href="#licence">Licence</a>
</p>

Özil is a native desktop web browser for Windows. The whole browser shell — window frame, tabs, toolbar, menus, dialogs, settings, the start page, and the internal pages — is drawn natively in Rust with the Win32 and GDI+ APIs; web pages are rendered by Microsoft's WebView2 (Chromium) engine. Özil is maintained by **StariX37** and carries the product identity of **11Dowski**. It is a modified continuation of [Madify](https://github.com/madriztra/Madify-Source), originally created by **madriztra**, under the MIT License (see [Acknowledgements](#acknowledgements)).

This is the current version, **Özil 1.0.1**. Published binaries appear on the [releases page](https://github.com/StariX37/Ozil/releases) after the workflow has built a version tag successfully; see [Download and installation](#download-and-installation).

---

## Contents

- [Overview](#overview)
- [Features](#features)
- [Memory management](#memory-management)
- [Themes and wallpapers](#themes-and-wallpapers)
- [Screenshots](#screenshots)
- [Technology stack](#technology-stack)
- [System requirements](#system-requirements)
- [Download and installation](#download-and-installation)
- [Building from source](#building-from-source)
- [Repository structure](#repository-structure)
- [Data storage and privacy](#data-storage-and-privacy)
- [Updates](#updates)
- [Known limitations](#known-limitations)
- [Acknowledgements](#acknowledgements)
- [Licence](#licence)
- [Issues and contributions](#issues-and-contributions)

---

## Overview

Özil wraps the Chromium-based WebView2 engine in a small, self-drawn native shell. It is not an Electron application and does not bundle its own Chromium copy: pages run in the Microsoft Edge WebView2 Runtime that is already part of Windows, and the web engine starts on demand when you first open a website. The start page, history, bookmarks, settings, downloads, extensions, and memory pages are drawn by Özil itself, not by HTML.

The shell is built around a few ideas:

- **Native and small.** The browser UI uses Rust, Win32 window APIs, DWM, GDI, GDI+, WIC, and WinHTTP directly. The address bar is the only conventional native edit control; everything else is custom-drawn.
- **Tabs that cost less over time.** Tabs can be put to sleep, unloaded from memory, or kept awake per site, with an optional memory limit and a live per-process memory view (see [Memory management](#memory-management)).
- **Short-lived privacy.** Private windows and Burner Tabs render with WebView2's InPrivate mode and leave no history behind; Burner Tabs also close themselves after a chosen time.
- **A look of its own.** Eight accent themes, automatic/dark/light/AMOLED color modes, built-in wallpapers and a custom start-page image, configurable toolbar buttons, and a compact layout (see [Themes and wallpapers](#themes-and-wallpapers)).
- **Extensions from the Chrome Web Store.** Chrome-compatible extensions (Manifest V3) can be installed from the Chrome Web Store page, from a `.crx` file, or from an unpacked folder.

Some legacy technical identifiers from the upstream project are kept on purpose so existing profiles and Windows integrations continue to work: the data folder `%LOCALAPPDATA%\Madify`, the `madify://` internal-URL alias, the `MADIFY_DATA` environment variable, the `madify-sync.json` Drive file name, and the internal window classes and IPC identifiers. They are compatibility details; the user-facing name everywhere is **Özil**.

---

## Features

All feature descriptions below reflect the current source code. UI labels are quoted in their English form; the interface is translated into six languages and the same strings appear translated there.

### Browsing and tabs

- A single native window with a tab strip (horizontal or vertical), address bar with suggestions from history and bookmarks, and back/forward/reload/home controls.
- **Tabs:** new tab, close, reopen closed tab, duplicate tab, close other tabs, mute/unmute a tab, pin/unpin tabs, drag tabs, and middle-click closing.
- **Tab groups:** color groups with six colors (Red, Orange, Yellow, Green, Blue, Purple), custom names, collapse/expand, rename, and remove from group. Pinned state, groups, and open tabs survive a restart when session restore is on.
- **Vertical tabs:** a left-side tab rail, optionally compact (icons only, expanding on hover). Toggle from **Settings → Appearance** or with `Ctrl+Shift+,`.
- **Start page:** `ozil://home` shows a clock, optional 12-hour format, greeting and date, a bookmark grid, and bottom shortcut buttons. Its parts can be toggled in **Settings → Appearance → Start page**, and an extension can replace the new-tab page.
- **Search:** type anything that is not an address to search with the chosen engine: Google, DuckDuckGo, Bing, Brave, or Ecosia.
- **Per-site zoom** (30%–400%, stored per site in `zoom.json`), full screen (`F11`, exit with `Esc`), reopen closed tabs, and a right-click page menu with "Search the web for …" and "Open link in background tab".
- **Internal pages:** `ozil://home`, `ozil://history`, `ozil://bookmarks`, `ozil://settings`, `ozil://memory`, `ozil://downloads`, and `ozil://extensions`. The old `madify://` prefix is accepted as an alias for compatibility.

### Privacy and security

- **Private window** (`Ctrl+Shift+N`, or **Anonymous** in the main menu): opens in its own process, renders pages with WebView2 InPrivate mode, does not load or save history, does not restore sessions, skips the welcome tour, does not run extensions, does not sync, does not import passwords, and does not check for updates.
- **Burner Tab** (Indonesian "Tab Bara", `Ctrl+Shift+E`, or **Only in Özil → Open a Burner Tab**): a private tab with a countdown. It keeps no history and closes itself when the timer runs out ("History and cookies burn with it"); a Burner Tab that is downloading waits for the download to finish before closing. The burn time is configurable in **Settings → Only in Özil → Burner Tab: burn time** (5 min, 10 min, 30 min, or 1 hour; default 10 min), and the tab's context menu has **Refill burn time**.
- **Clear history** and **Clear data**: **Settings → Privacy** can delete the local history list (with confirmation), and **Clear data** deletes cookies, cache, site data, and saved passwords through WebView2 and signs you out of every site. Clearing site data does not delete bookmarks or settings.
- **Stop autoplay**: **Settings → Privacy → Stop autoplay** makes video and sound wait until you click the page.
- **DNS over HTTPS (DoH)**: choose System (follow Windows), Google, Cloudflare, Quad9, AdGuard, OpenDNS, CleanBrowsing, or a custom DoH URL typed in the address bar as `dns:https://…`. The setting is written into Özil's own WebView2 profile; Windows DNS settings are not changed, and the choice applies only to Özil. Applying a changed DNS reloads open pages.
- **Saved passwords** are held by WebView2's password store, encrypted with Windows DPAPI for your Windows account. Private windows and Burner Tabs store nothing.
- **Site logos** are fetched directly from the website itself (`/favicon.ico` or the page's declared icon) and cached locally; no third-party favicon service is involved.
- Websites are rendered with the sandbox and security model of Microsoft's WebView2 engine; certificate errors are not bypassed (Özil shows a native error page with Try again / Choose DNS).

### Ad and tracker blocking

- **Settings → Privacy → Block ads and trackers** (on by default) shows a live counter of requests blocked since Özil started.
- The blocker is a static, compiled-in list of 124 ad, tracker, and analytics domains. A host matches when it equals a listed domain or is a subdomain of one. Matching requests other than top-level document navigations receive HTTP 403 ("Blocked"); the document itself is not blocked.
- An injected content script hides common ad slots, skips YouTube player ads, and blocks Spotify's ad-fetch endpoints where possible. Some ads — for example audio ads inside Spotify — may still play.
- There is no user-managed filter list, no allowlist, and no online filter update: the list changes only with a new build. Blocking is best-effort and can occasionally break a site; the toggle turns it off globally.

### Memory and resource management

Özil offers several independent controls, all under **Settings → Performance** unless noted:

- **Memory limit** — Off, 500 MB, 800 MB, 1.5 GB, 2 GB, or 2.5 GB (default 800 MB). See the dedicated [Memory management](#memory-management) section for exact behavior.
- **Put tabs to sleep** — 15 s, 30 s, 1 min, or 5 min (default 30 s) of inactivity before a background tab is suspended. The tab stays open and wakes when clicked.
- **Unload from memory** — Never, 5 min, 15 min, or 30 min (default Never): after this idle time the tab's page is dropped completely and reloads on the next click; unsaved form input is lost.
- **Sites that never sleep** — a list of up to 100 domains (also reachable from a tab's context menu as **Never put this site to sleep**) that are exempt from sleeping and unloading.
- **Douse** — a button in **Settings → Only in Özil**, the memory meter menu, and the memory card that puts every eligible tab to sleep immediately without closing anything.
- **Reduce SSD writes** — keeps the web cache in memory only (`--disk-cache-size=1`, media cache disabled, GPU shader disk cache disabled). Takes effect after the web engine restarts, which reloads all tabs.
- **Hardware acceleration** — **Settings → General → Hardware acceleration**; turn it off if videos look blurry or sites render incorrectly. Also applied when the web engine restarts.
- **Memory usage pages** — the memory meter menu and **Settings → Performance → Details** open `ozil://memory`, which lists the Özil app process and each WebView2 process (main, page, graphics/GPU, network/audio/storage, other) with their private memory and a proportional bar, refreshed automatically.

### Appearance and personalization

- **Accent themes**: Obsidian, Midnight, Emerald, Phantom, Cinder, Ivory, Arctic, and Inferno. The accent colors the browser chrome, controls, and highlights.
- **Color mode**: Automatic (follows Windows), Dark, Light, or AMOLED (pure black).
- **Darken websites**: renders sites that lack their own dark mode dark while Özil uses a dark color scheme.
- **Wallpapers**: three built-in start-page wallpapers (Desert, DRWT, BBG) or your own JPG/PNG/BMP image. See [Themes and wallpapers](#themes-and-wallpapers).
- **Interface size**: 90%, 100%, 110%, 125%, or 150% — scales tabs, toolbar, and menus, not web pages.
- **Compact layout**, **Single-color menu icons**, and **Bookmarks bar** (shown under the address bar; options to show it only on new tabs and to show icons without names).
- **Toolbar buttons**: any combination of Forward, Reload, Home page, Translate page, Add bookmark, Memory usage, Extensions, History, Bookmarks page, Downloads, Copy link, and Download media. By default Forward, Reload, Home page, Translate page, Add bookmark, Memory usage, Extensions, and Download media are shown; the same menu opens by right-clicking the toolbar, with **Restore defaults**.
- **Start page**: toggle Clock, 12-hour format, Greeting and date, Bookmarks, and Bottom buttons.

### Extensions

- Install Chrome-compatible extensions (Manifest V3) in three ways:
  1. Open a Chrome Web Store page and click the **Add to Özil** pill in the address bar (the extension page in Özil also has a Chrome Web Store button).
  2. **Extensions → Load extension → Load from .crx file**; downloads of `.crx` files are intercepted and offered for installation.
  3. **Extensions → Load extension → Load from folder** for an unpacked extension. Unpacked extensions get a reload button for development.
- Before installation Özil shows the extension's name and a plain-language summary of the permissions its manifest requests (all sites or specific sites, browsing addresses, downloads, clipboard, connection/pages, native apps, managing extensions, extra user scripts).
- Manage installed extensions on `ozil://extensions`: enable/disable, remove (with confirmation), open the options page if the extension has one, pin to the toolbar, reload unpacked ones, and open the popup window. Popups open in a small Özil window (360×420 by default, resizable within 240–800 × 80–600).
- Installed extensions from the Chrome Web Store are checked for updates at most once a day while **Tell me about new versions** is enabled; unpacked extensions are not auto-updated.
- Extension limitations from the engine and store are reported in plain language: Manifest V2 extensions are rejected (the Chromium engine no longer supports them), Chrome themes/apps are not installed as extensions, and the Chrome Web Store can decline to serve some extensions to Özil ("Chrome Web Store does not offer this extension to Özil"). Extensions do not run in private windows; an extension that captures tab audio asks to restart the web engine first. The extension list is stored in `ekstensi.json`; extension files live in the browser data folder.

### Downloads and media

- Downloads triggered by pages are handled by Özil's own download list (`ozil://downloads`, `Ctrl+J`) rather than the engine's built-in shelf. The list shows name, size, progress, speed, time remaining, and state.
- Supported actions: **Open**, **Folder**, **Pause**, **Resume**, and **Review** (when a download is held by the security check). States include Done, Paused, Canceled, Held by the security check, Not enough disk space, Connection lost, The server refused this download, and The file could not be written.
- The download folder defaults to the Windows Downloads folder and can be changed in **Settings → General → Download folder**. **Ask where to save each file** opens a Save As dialog before each download.
- Closing a tab or exiting while downloads are running asks for confirmation first, and the built-in updater refuses to start while downloads are active.
- **Media download** (`Download media` in the toolbar or main menu, or the page context menu) finds video and audio on the current page: plain files and HLS playlists (MP4, WEBM, MKV, MOV, M4V, MP3, M4A, AAC, OGG, FLAC, WAV, TS, HLS), listed with type badges. Nothing is requested from a site until you open the media menu; at most 24 items are listed, and HLS playlists are limited to 8 MB.
- Media limits: DRM-protected or encrypted media is never touched; live streams cannot be downloaded; separate audio and video streams cannot be merged; and **YouTube is deliberately excluded** because YouTube's terms do not allow downloads ("YouTube does not allow downloads, so Özil does not offer them here"). Unfinished media files are removed when Özil exits.

### Passwords, accounts, and sync

- WebView2's password manager saves and autofills website passwords inside Özil; private windows and Burner Tabs store nothing. There is no built-in password export.
- **Import passwords** (**Settings → General**, hidden in private windows): imports a CSV file exported from another browser or password manager into WebView2's encrypted store. A confirmation shows how many passwords will be imported; the web engine restarts and all tabs reload. Rows that are not website entries or have no password are skipped, existing entries are not changed, and the dialog reminds you to delete the CSV file afterwards. Import is refused while the web engine is still in use by a private window.
- **Google account (optional)**: signing in uses OAuth 2.0 for desktop apps with PKCE in your default browser; the access token is used once and discarded, the refresh token is stored encrypted with DPAPI (`akun-token`). Only your name, email, and profile photo are stored, locally on this computer. Signing out removes the local token and sync marker.
- Google sign-in requires an OAuth client file (`google.json`) supplied at build time or placed beside the executable or in the data folder. It is git-ignored. Builds without it disable sign-in with the message "This version can't sign in with Google yet. Everything else works without an account."
- **Sync across devices (optional)**: when signed in (with the Drive permission), Özil copies bookmarks, history, and settings to a single file, `madify-sync.json`, in the hidden `appDataFolder` of your own Google Drive. A newer copy on Drive wins, but local bookmarks and history not yet pushed are merged first. Turning the option off forgets the token locally and leaves the Drive file alone. The toggle is only shown when an account is signed in or a `google.json` configuration is present.

### History, bookmarks, sessions, and profiles

- **History** (`ozil://history`, `Ctrl+H`): the latest 5,000 visits are kept locally; entries can be removed individually or all at once with confirmation. History and bookmarks feed the address-bar suggestions.
- **Bookmarks** (`ozil://bookmarks`, `Ctrl+Shift+O`): add with the star (`Ctrl+D`) or the Add button (name and address), rename, delete, move between folders, create/rename/delete folders (deleting a folder deletes its bookmarks after confirmation), open all bookmarks in a folder in new tabs, and a bookmark bar with optional icon-only display.
- **Import bookmarks and history** from profiles of other browsers installed on the computer (Chrome, Edge, Firefox, and others detected by the profile importer) or from an HTML bookmarks file. Existing entries are not duplicated. **Export bookmarks** writes a standard HTML bookmarks file.
- **Session restore**: with **Restore tabs when Özil opens** enabled (default), the previous tabs, their pinned state, and their color groups are restored; restored tabs load only when clicked. A crash is not treated as a normal session. Private windows never restore sessions.
- **Profiles**: **Main** plus user-named profiles, each with its own bookmarks, history, settings, extensions, account, and web-engine data (stored as separate folders under `profiles/`). The profile name is cleaned to letters, digits, spaces, `-`, and `_` (maximum 40 characters).

### Settings, languages, and tools

The settings page has nine sections: **Appearance, Only in Özil, Performance, Privacy, General, Shortcuts, Account, DNS, About**.

- **Languages**: English, Indonesia, Español, 中文, العربية (right-to-left layout), and Tiếng Việt. Changing the language updates Özil's interface; websites' language preference follows after Özil restarts.
- **General**: default browser (opens Windows Settings to choose Özil; hidden in packaged builds), download folder, ask-where-to-save, hardware acceleration, bookmark/history import, password import, bookmark export, and **Data folder → Open folder**.
- **Shortcuts page**: New tab `Ctrl+T`, Burner Tab `Ctrl+Shift+E`, Close tab `Ctrl+W`, Reopen closed tab `Ctrl+Shift+T`, Switch tab `Ctrl+Tab`, Address bar `Ctrl+L`, Bookmark this page `Ctrl+D`, History `Ctrl+H`, Downloads `Ctrl+J`, Find in page `Ctrl+F`, Private window `Ctrl+Shift+N`, Reload `F5`, Full screen `F11`, Home page `Alt+Home`, Picture-in-picture `Alt+P`, Vertical tabs `Ctrl+Shift+,`.
- Further key bindings handled by the browser shell include `Ctrl+N` (new tab), `Ctrl+F4` (close tab), `Ctrl+K` (address bar), `Ctrl+R` (reload), `Ctrl+PgDn`/`Ctrl+PgUp` and `Ctrl+Shift+Tab` (next/previous tab), `Ctrl+1`…`Ctrl+9` (select tab), `Ctrl+Shift+B` (toggle bookmark bar), `Ctrl+Shift+O` (bookmarks), `Alt+Left`/`Alt+Right` (back/forward), `Alt+D` and `F6` (address bar), `Alt+T` (translate), and `Esc` to leave full screen. The main menu shows `Ctrl+P` for Print.
- **Page translation**: translate a whole page from the main menu or `Alt+T` (toggle back with Show original), and optionally **Quick translate on selection**. Target languages can be chosen in the translation menu (22 languages). Text is sent to Google Translate only when you request a translation, or when quick translate is enabled.
- **Reader mode**, **Picture-in-picture**, **Print**, per-site zoom, copy link, and **Find in page** are available from the toolbar and menus.
- **Developer tools**: pressing `F12` opens WebView2's own DevTools window (styled with Özil's icon and theme; the DevTools UI itself is English-only).
- **Welcome tour**: the first run shows a short welcome inside Özil where you can choose a mood/theme and optional Google sign-in; it can be replayed from **Settings → About → Replay the welcome tour**.
- **About**: product name, version, WebView2 engine version, "App written in Rust", "Creator: 11Dowski", the **Tell me about new versions** toggle, and the welcome replay button.

---

## Memory management

Özil's memory controls are preferences and policies applied by the browser shell; they are not an operating-system memory cap. Understanding what each control does helps you choose useful values.

### Where to find the controls

- **Settings → Performance** (third item in the settings sidebar) contains the memory card and every memory-related control. You can also reach it from the main menu: open the memory meter menu and choose **Set the memory limit**.
- **Main menu → Memory usage**, the memory card's **Details** button, or the meter menu's **Memory details** open `ozil://memory`, which lists each process of Özil and its WebView2 engine with private memory usage and a bar. The list is refreshed automatically while the window is not minimized.
- **Douse** sleeps every eligible tab right away. It is available in **Settings → Only in Özil**, in the memory card/ meter menu ("Douse other tabs"), and appears as a quick action after minimizing.

### Memory limit

**Settings → Performance → Memory limit** offers exactly these choices:

| Choice | Value | Meaning |
| --- | --- | --- |
| Off (`Mati`) | 0 | No limit is enforced. The memory ring still uses 800 MB as a visual reference. |
| 500 MB | 500 | Limit at 500 MB |
| 800 MB | 800 | Default |
| 1.5 GB | 1500 | Limit at 1.5 GB |
| 2 GB | 2048 | Limit at 2 GB |
| 2.5 GB | 2560 | Limit at 2.5 GB |

The limit is stored per profile in `pengaturan.json` as `mem_limit` (0 means Off) and is applied again on the next launch.

### What the number means and what happens at the limit

- **Measured value.** Özil sums the private working-set memory of its own Rust process and every WebView2 process that belongs to its web-engine environment (main, page/renderer, GPU, network/audio/storage, other). This is the same kind of number as Task Manager's "Memory" column. The memory card shows the total in MB, the Özil app's share ("Özil app X MB, the rest is the web engine"), and counts of sleeping and not-yet-loaded tabs; the ring shows use relative to the limit.
- **Soft policy, not a hard cap.** The limit is a threshold that changes scheduling; Özil cannot force Windows or WebView2 to keep total memory under the chosen value. The memory of the active page, pages that are playing audio, downloading, in picture-in-picture, pinned, loading, or on the never-sleep list cannot be reclaimed by sleeping them, so actual use can stay above the limit. The limit is not total system RAM and does not reserve memory.
- **When total use exceeds the limit**, the idle time required before an inactive tab is put to sleep is reduced to at most **5 seconds** (instead of the configured "Put tabs to sleep" value). Inactive tabs that have been idle at least that long are suspended. The active/visible tab is never put to sleep.
- **When the limit is Off**, only the normal "Put tabs to sleep" timer applies.

### Related controls (separate from the limit)

- **Put tabs to sleep** — 15 s, 30 s, 1 min, or 5 min (default 30 s). A tab becomes eligible when it is not the visible tab and is not pinned, playing audio, in picture-in-picture, downloading, loading, or on the never-sleep list. Sleeping freezes the page's scripts and timers and asks WebView2 to lower the page's memory use; the tab stays in the tab strip and wakes when selected. Minimizing the window puts every eligible tab to sleep.
- **Unload from memory** — Never, 5 min, 15 min, or 30 min (default Never). After this much idle time (and for non-active tabs), the page's WebView2 view is discarded entirely; clicking the tab reloads the page from scratch and loses unsaved form input. This is the most memory-saving option.
- **Sites that never sleep** — up to 100 domains that are exempt from sleeping and unloading, for example music or chat sites that must keep running in the background. Add them with **Add** in **Settings → Performance**, or with **Never put this site to sleep** in a tab's context menu (web tabs only; never offered for Burner Tabs or in private windows). Entries can be removed with the delete button.
- **Douse** — sleeps all eligible tabs immediately without closing them.
- **Reduce SSD writes** — puts the web cache in memory only; pages you visited before may load more slowly. It and **Hardware acceleration** are web-engine settings, so changing either restarts the engine and reloads all tabs (and is refused while a private window still shares the engine).

### Persistence and scope

All these preferences (limit, sleep timer, unload timer, never-sleep sites, memory-related engine options) are saved in the active profile's `pengaturan.json` as soon as they change, so they survive restarts and apply to normal and private windows of that profile. A new profile starts with the defaults (800 MB limit, 30 s sleep, never unload, no never-sleep sites).

---

## Themes and wallpapers

Özil keeps three appearance concepts separate:

1. **Accent theme** — one of eight presets that color the browser chrome and highlights: **Obsidian, Midnight, Emerald, Phantom, Cinder, Ivory, Arctic, Inferno**. Pick it from the theme cards in **Settings → Appearance → Theme** or from the main menu's **Theme** entry.
2. **Color mode** — **Automatic** (follows the Windows light/dark setting), **Dark**, **Light**, or **AMOLED** (pure black). **Darken websites** additionally forces dark rendering for websites that do not have their own dark mode while Özil is in a dark mode. These are independent of the accent theme.
3. **Wallpaper** — the image behind the start page. `ozil://home` and the Settings start-page gallery offer:
   - **Desert** (Indonesian "Gurun") — built-in
   - **DRWT** — built-in
   - **BBG** — built-in
   - **Your own image** — choose a JPG, PNG, or BMP file; Özil copies it into the profile's data folder (`wallpaper-…`) and uses it as the start page background. Unreadable files show an error and change nothing.

The three built-in wallpapers are stored as JPEG files with thumbnails in `assets/wall/` and embedded into the executable (see `src/wall.rs`). The original higher-resolution artwork supplied for Özil is kept in `Ozil_backgrounds/` as WebP files, including the installer background source.

Other appearance settings live in **Settings → Appearance**: interface size (90/100/110/125/150%), compact layout, single-color menu icons, toolbar buttons, start page parts, bookmark bar options, darken websites, and vertical/compact vertical tabs. The wallpaper picker on the start page also has shortcuts to **Choose your own image** and **Appearance settings**.

---

## Screenshots

**No screenshots are included in this repository at this time.** The old upstream Madify screenshots were removed during repository preparation because they showed a different product. No Özil screenshot has been fabricated or reused from Madify; the README therefore contains no screenshot images.

When genuine images are captured, recommended shots are:

1. Start page with one of the built-in wallpapers in a dark theme (no personal bookmarks).
2. Main menu with the memory meter, and the memory usage page (`ozil://memory`).
3. Settings → Appearance (theme cards and wallpaper gallery).
4. Settings → Performance (memory card, memory limit, sleep controls).
5. Settings → Only in Özil (Burner Tab controls).
6. History/bookmarks or downloads page populated with sample data only.
7. Settings → DNS or Shortcuts.

Use a throwaway profile or a temporary data folder (set `MADIFY_DATA` to an empty folder) so no personal history, bookmarks, account name, or email appears in the captures, and save the images under a documented folder such as `docs/screenshots/` before linking them here.

---

## Technology stack

- **Rust** (edition 2021, stable toolchain, MSVC target). Release profile: `opt-level = "s"`, thin LTO, 4 codegen units, `panic = "abort"`, symbols stripped. The binaries are built with the static C runtime and a bundled vcruntime (`build.ps1` sets `RUSTFLAGS` for `+crt-static` and `ucrt`).
- **Microsoft Edge WebView2** through the `webview2-com` 0.39 crate for pages, engine settings, downloads, extensions, DevTools plumbing, and memory reporting.
- **Win32 APIs** through the `windows` 0.62 crate: windowing and input, DWM frame customization, GDI and GDI+ drawing, WIC image decoding, WinHTTP networking, DPAPI (`Cryptography`), file dialogs, shell links, registry, process status, and AppX/package detection.
- **serde / serde_json** for local JSON files (settings, bookmarks, history, session, extensions, downloads, zoom, account/sync metadata) and for DevTools protocol messages.
- **winresource** (build dependency) for embedding icons, version metadata, and the application manifest into the executables.
- **Installer crate** `ozil-setup` (same `windows` crate, GDI/GDI+ drawing): a self-drawn installer/uninstaller with its own embedded background JPEG, the browser executable stored as a resource, shortcuts, `ozil://` registration, and per-user uninstall registration.

There is no HTML/CSS/JS framework for the browser UI, no Electron, no bundled Chromium, and no Node.js component; the JavaScript files in `assets/` are the small scripts Özil injects into pages for reader mode, autoplay control, translation, ad cleanup, and userscripts.

Internal pages use the custom `ozil://` scheme, and `madify://` remains as a legacy alias.

---

## System requirements

**To run Özil:**

- **Windows 10 or Windows 11, 64-bit.**
- **Microsoft Edge WebView2 Runtime (Evergreen)** installed. Windows 11 includes it, and Windows 10 usually has it through Microsoft Edge; if it is missing, the browser cannot display websites ("Opening websites needs Microsoft's WebView2 Runtime") and the installer warns about it. The runtime can be installed from Microsoft's WebView2 page.
- A writable user data location: `%LOCALAPPDATA%\Madify` or, for the portable package, the `data` folder beside `Ozil.exe`. The installer is per-user and does not require administrator rights.
- The installer and uninstaller are custom-drawn and run as `asInvoker` (no elevation prompt).

**To build from source:**

- 64-bit Windows with PowerShell.
- Rust stable toolchain with the MSVC target (`rustup` default on Windows gives `x86_64-pc-windows-msvc`).
- Visual Studio Build Tools with the MSVC linker and the Windows SDK (needed by Rust's MSVC toolchain).
- Git (used by `build.ps1` to decide which files go into the portable package's source copy; a copy without `.git` uses a file-walk fallback).

No specific RAM or disk figures are documented; a normal Rust release build and the WebView2 Runtime determine the practical requirements.

---

## Download and installation

Releases are built by the [`.github/workflows/build.yml`](.github/workflows/build.yml) workflow when a version tag is pushed, and that workflow publishes the release itself (see [Updates](#updates)). Each release carries these assets, named by `build.ps1` from the version in `Cargo.toml`:

| File | What it is |
| --- | --- |
| `Ozil_v<version>.exe` | The installer and uninstaller (name follows the release version, e.g. `Ozil_v1.0.1.exe`) |
| `Ozil.exe` | The browser executable on its own (can be run directly) |
| `Ozil-Portable.zip` | Portable folder: `Ozil.exe`, a `data` folder with `README.txt` and `LICENSE.txt`, and the matching source code under `source\` |
| `SHA256SUMS.txt` | Lowercase SHA-256 of the three files above |

The built-in updater looks for the asset named exactly `Ozil_v<version>.exe` of the newest release, so releasing `1.0.2` only means setting that version in `Cargo.toml` and tagging `v1.0.2` — no code or script change is needed (see [Updates](#updates)).

### Installer

Run `Ozil_v<version>.exe` (the display name is **Install Özil**). The installer:

- installs per user into `%LOCALAPPDATA%\Programs\Ozil\Ozil.exe`, copies itself as `Uninstall.exe`, and creates **Özil** shortcuts on the desktop and in the Start menu;
- registers the `ozil://` URL scheme for the current user, and registers `madify://` only if no other program (such as upstream Madify) already owns it;
- registers **Özil** in Windows "Apps & features" (Publisher: 11Dowski; per-user uninstall entry) with an uninstaller and quiet uninstaller;
- checks for the WebView2 Runtime and warns if it is missing;
- writes the chosen language into `%LOCALAPPDATA%\Madify\pengaturan.json` if no settings exist there yet;
- detects an existing installation and offers to update or reinstall when appropriate.

Silent switches: `--silent` or `/S`. Uninstall with `Uninstall.exe --uninstall` (quiet: `--uninstall --silent`), or from Windows "Apps & features". During a normal uninstall you can tick **Also delete bookmarks, history, and settings**; it is off by default, so your data in `%LOCALAPPDATA%\Madify` is kept unless you ask to remove it and no upstream Madify installation still uses that folder.

### Portable package

Unzip `Ozil-Portable.zip` to any writable folder (not `Program Files`) and run `Ozil.exe`. As long as a `data` folder sits next to `Ozil.exe`, Özil stores bookmarks, history, settings, extensions, and website data there instead of in your Windows account folder. Move the whole folder to move the browser; delete the `data` folder to return to the standard location. The `source` folder is a copy of the source code and can be deleted. The portable copy still needs the WebView2 Runtime, and website sign-ins are encrypted by Windows for the current Windows account, so you will need to sign in again on another computer or account.

### Code signing

The build scripts in this repository do not sign the executables. Unsigned builds may show a Windows SmartScreen or antivirus prompt. Signing would need to be added to the release process separately.

---

## Building from source

Requirements are listed under [System requirements](#system-requirements). From the repository root:

```powershell
.\build.ps1 -Test
```

`build.ps1`:

1. reads the version from `Cargo.toml` (and checks that `setup\Cargo.toml` carries the same one) to name the installer `Ozil_v<version>.exe`;
2. sets `RUSTFLAGS` for a static CRT and path remapping (so local folder names do not leak into binaries);
3. runs `cargo test -p ozil-browser` when `-Test` is given;
4. builds the browser in release mode (`cargo build --release -p ozil-browser`) and copies `Ozil.exe` to `dist\`;
5. builds the installer (`cargo build --release -p ozil-setup`) and copies it to `dist\Ozil_v<version>.exe` (the installer embeds `dist\Ozil.exe`, so it must be built second);
6. assembles the portable folder with `Ozil.exe`, `assets\portable.txt` as `data\README.txt`, `LICENSE` as `LICENSE.txt`, and the source files reported by `git ls-files` under `source\`, then zips it as `dist\Ozil-Portable.zip`;
7. checks that the three files exist and are not empty, copies them into `release\` and prints their sizes and SHA-256 hashes.

Omit `-Test` to skip the unit tests. To build only the browser:

```powershell
cargo build --release -p ozil-browser
```

To build the installer alone, `dist\Ozil.exe` must exist first because `setup\build.rs` embeds it:

```powershell
cargo build --release -p ozil-setup
```

The workspace has two crates: `ozil-browser` (browser executable `Ozil.exe`) and `ozil-setup` (installer). `Cargo.lock` is committed for reproducible builds.

### Optional Google sign-in configuration

Google sign-in and Drive sync are disabled unless a `google.json` OAuth client file for a Google Cloud desktop application exists. It is read at build time from the repository root (embedded into the executable) and at runtime from beside `Ozil.exe` or from the data folder; the expected structure is defined by `src/google.rs`. The file is **git-ignored** and must never be committed. Without it, the browser builds and runs normally and shows "This version can't sign in with Google yet. Everything else works without an account."

### Tests

`cargo test -p ozil-browser` runs the Rust unit tests that accompany the source modules (for example the six-language string table checks in `src/lang.rs`, wallpaper definitions in `src/wall.rs`, memory limit choices in `src/ui.rs`, updater source/version logic in `src/update_test.rs`, and engine/extension helpers). No test requires network access or a live profile.

---

## Repository structure

| Path | Contents |
| --- | --- |
| `src/main.rs` | Entry point, command line (`--private`, `--profile=`, URLs), single-instance mutex and window hand-over, Win32 windows and dialogs, native file pickers, keyboard preprocessing |
| `src/app.rs` | Application state, tab model, event handling, key bindings, downloads/media/extensions/sync coordination, memory polling and sleeping policy |
| `src/ui.rs` | All custom-drawn UI: toolbar, tab strip, start page, history/bookmarks/memory lists, settings sections, menus, dialogs, themes |
| `src/engine.rs` | WebView2 integration: environment and views, request filtering and ad cleanup script, downloads, DNS write, memory report, reader/PiP/print/autoplay/translate/user scripts |
| `src/store.rs` | Data folder resolution, JSON storage, profiles, settings schema, block list, search engines, URL helpers |
| `src/gfx.rs` | GDI/GDI+ drawing and image surfaces |
| `src/wall.rs` | Embedded wallpapers and thumbnails |
| `src/icon.rs` | Direct-from-site favicon fetching and cache |
| `src/ext.rs`, `src/crx.rs` | Extension management (Web Store, `.crx`, unpacked) and CRX parsing/verification |
| `src/dl.rs` | Download list, pause/resume, state text |
| `src/media.rs` | Page media discovery and media/HLS downloading |
| `src/translate.rs` | Page translator and quick translate (credited to PhamTriHien) |
| `src/google.rs`, `src/sync.rs` | Google OAuth (PKCE), HTTP/DPAPI helpers, Google Drive app-data sync |
| `src/passwords.rs` | CSV password import into WebView2's store |
| `src/intro.rs` | First-run welcome tour |
| `src/inspeksi.rs` | DevTools window styling and WebView2 DevTools preferences |
| `src/shell.rs` | Other-browser profile detection/import, system idle time |
| `src/lang.rs`, `assets/lang.txt` | Six-language string table (`id|en|es|zh|ar|vi`) |
| `src/scene.rs` | Legacy upstream module kept in the tree but not compiled or referenced by the current browser; the painted wallpapers it belonged to are no longer offered |
| `assets/` | `lang.txt`, injected scripts (`skrip.js`, `kode.js`, `ekstensi.js`), `ozil.ico`, `ozil-512.png`, `wall/` (embedded JPEG wallpapers), `branding/` (logo and icon sizes, `make-ozil-assets.py`), `portable.txt` |
| `Ozil_backgrounds/` | Original wallpaper and installer background artwork (WebP) |
| `setup/` | Installer crate: `src/main.rs` (UI), `src/work.rs` (install/update/uninstall logic, shortcuts, registry, WebView2 check), `assets/bg.jpg`, `build.rs` (resources, manifest) |
| `build.rs` | Browser resources: icon, PE version metadata, manifest (`com.11dowski.ozil`), optional `google.json` embedding |
| `build.ps1` | Test + release build script producing `dist\` and `release\` |
| `.github/workflows/build.yml` | CI: on a `v*` tag, test, build, attest, and publish a GitHub Release with the binaries and `SHA256SUMS.txt`; branch pushes and manual runs only build |
| `Cargo.toml`, `Cargo.lock` | Workspace manifest and locked dependency versions |
| `README.md`, `CONTRIBUTING.md`, `LICENSE` | Documentation, contribution guide, MIT licence with original Madify notice |
| `.github/PULL_REQUEST_TEMPLATE.md` | Pull request checklist |

Interface strings are keyed in Indonesian in the source and translated in `assets/lang.txt` with columns `id|en|es|zh|ar|vi`; the tests check that every key exists in all six columns and that `{}` placeholders match.

---

## Data storage and privacy

### Where your data lives

Özil chooses its data folder in this order (see `src/store.rs`):

1. the folder named by the `MADIFY_DATA` environment variable, if set;
2. the package's `LocalState` folder when running as an MSIX/Store package (no Store package is built from this repository);
3. a `data` folder next to `Ozil.exe` (portable mode);
4. otherwise `%LOCALAPPDATA%\Madify` — the legacy folder name is kept so existing profiles continue to work and so Özil and the upstream browser do not fight over the same files by accident.

Profiles are stored under `profiles\<name>\` (the main profile is the folder root). A profile can contain:

| Item | File or folder |
| --- | --- |
| Settings (including memory limit, theme, wallpaper choice, DNS, language, toggles) | `pengaturan.json` |
| Bookmarks | `bookmark.json` |
| History (up to 5,000 entries) | `riwayat.json` |
| Session (open tabs, pinned state, groups) | `sesi.json` |
| Extension list | `ekstensi.json` |
| Per-site zoom | `zoom.json` |
| Download list | `unduhan.json` |
| Account profile and encrypted refresh token | `akun.json` (name/email/photo) and `akun-token` (DPAPI) |
| Sync state | `sync.json` |
| Cached favicons | `ikon\` |
| Custom start-page image | `wallpaper-*` |
| Window placement/state and other small markers | files in the same folder |
| Web engine profile (cookies, cache, site data, saved passwords, extensions' engine data) | `mesin\EBWebView\` |
| Optional OAuth client | `google.json` (not committed) |

Corrupt JSON files are renamed with a `.rusak` suffix and replaced with defaults instead of being deleted silently; settings are written through a temporary file and a rename.

The folder name `%LOCALAPPDATA%\Madify`, the `MADIFY_DATA` variable, the profile folder scheme, `mesin\EBWebView`, `madify://`, `madify-sync.json`, and internal window/class/mutex identifiers are intentionally unchanged compatibility identifiers. They are not branding. Do not publish this folder or its contents: it contains your history, bookmarks, cookies, saved passwords, and account token.

### Private windows and Burner Tabs

Private windows and Burner Tabs create their page views with WebView2's InPrivate mode enabled. Private windows do not load or save history, do not restore sessions, do not show the welcome tour, do not run extensions, do not sync, do not import passwords, and skip update checks. Burner Tabs keep no history either; when the burn timer expires they close themselves, and their in-private cookies/site data go with them. Settings changes still use the normal settings file, and opening a private window starts a second Özil process that shares the same web engine environment as a normal window already running (`--private`, `--profile=<name>`).

### What is sent over the network

The source contains no analytics, telemetry, crash-reporting, or advertising SDK. Network traffic comes from:

- **Websites you visit** and the resources they load, through WebView2, subject to the chosen DNS-over-HTTPS setting.
- **Search queries** sent to the default search engine you selected when the text you type is not an address.
- **Address lookups (DNS)** through the system resolver, or through the DoH server you selected in **Settings → DNS**. The choice is stored in Özil's own WebView2 profile only.
- **Translation**: when you translate a page or selected text (or enable quick translate), the text is sent to `translate.googleapis.com` (Google Translate). Nothing is translated until you ask for it, unless quick translate is enabled.
- **Site logos**: favicons are requested directly from the website itself and cached locally for up to 30 days.
- **Update checks**: Özil periodically asks the GitHub API for the latest release of the repository configured at build time (see [Updates](#updates)). No identifier is attached beyond what an ordinary GitHub API request contains.
- **Google sign-in and Drive sync** only if you start them and the build has a `google.json` client: OAuth runs in your default browser through a local loopback redirect; profile fetching uses Google userinfo; Drive upload/download happens only when **Sync across devices** is on. The refresh token is stored encrypted with DPAPI for your Windows account; the sync file is a single `madify-sync.json` in your Drive's hidden app-data folder.
- **Extensions** you install may make their own network requests according to their permissions; those are governed by the extension and Chrome Web Store, not by Özil.

Özil makes no absolute privacy guarantees: websites can track you through cookies and sign-ins, the ad/tracker list is static and incomplete, and data stored on your Windows account is only as protected as that account. Use private windows and **Clear data** when you need a clean slate.

---

## Updates

### The built-in updater

- **Settings → About → Tell me about new versions** (default on; hidden in packaged builds) controls the check. Private windows never check, and a check is skipped while an update is already being fetched.
- Shortly after opening, and then at most every six hours, Özil asks `https://api.github.com/repos/StariX37/Ozil/releases/latest`. Both that address and the trusted download prefix `https://github.com/StariX37/Ozil/releases/download/` come from the `repository` field in `Cargo.toml` at build time (see `source()` in `src/update.rs`).
- A release is accepted only when **all** of the following hold (`check()` in `src/update.rs`):
  1. its `tag_name` is a valid version higher than the running one — an equal, older or unreadable tag is ignored;
  2. it has an asset named exactly `Ozil_v<version>.exe`, where `<version>` is the tag without its leading `v` (tag `v1.0.2` → `Ozil_v1.0.2.exe`); any other name, or none, is rejected;
  3. that asset carries a GitHub digest of the form `sha256:` followed by 64 hex digits — a missing or malformed digest is rejected;
  4. its `browser_download_url` starts with the trusted release-download prefix of this repository — foreign hosts are rejected before anything is downloaded.
- When such a release exists, a notice card appears inside Özil: **Özil <version> is available**, with an **Update** button. Nothing is downloaded until you click it, and the click is refused while media downloads are running.
- `fetch()` downloads the installer, computes the SHA-256 of the received bytes and compares it with the digest from the release API. Only a matching download is written, and it is written under its version-specific name: `%TEMP%\Ozil-Update\Ozil_v<version>.exe`. A mismatch downloads nothing to disk.
- The installer is then launched as `Ozil_v<version>.exe --update <current exe>`. It waits for the browser to close (up to 20 seconds), replaces that executable, re-registers the `ozil://` protocol, refreshes `Uninstall.exe` and the version entry, and relaunches Özil with the tabs restored. The profile folder and everything in it are untouched: bookmarks, history, cookies, saved passwords and settings stay where they are. Failures show "The update failed. Try again later."
- The unit tests in `src/update_test.rs` cover the official endpoint and trusted prefix, version-specific installer naming, version comparison (older, equal, malformed), missing and misnamed assets, missing and malformed digests, foreign download URLs, digest verification and rejection, and the version-specific temporary path. They run against a local stand-in server and need no GitHub access.

### How a release gets published

- Push a tag named exactly `v<version>`, where `<version>` equals the `version` in `Cargo.toml` (and in `setup\Cargo.toml`).
- The [`Build` workflow](.github/workflows/build.yml) refuses to go on if the tag and the package version differ. Otherwise it runs `./build.ps1 -Test` on a Windows runner, attests build provenance for `Ozil.exe`, `Ozil_v<version>.exe` and `Ozil-Portable.zip`, uploads them, and — only after every one of those steps succeeded — publishes a **public** GitHub Release containing those three files plus `SHA256SUMS.txt`. Anyone can then confirm which commit an asset came from:

```powershell
gh attestation verify Ozil_v<version>.exe --repo StariX37/Ozil
```

- Ordinary pushes to `main` and manually dispatched runs build and upload artifacts but **never** publish a release. A release that already exists for the tag is never overwritten — the workflow stops instead.
- **Development builds are not releases.** `dist\` and `release\` produced by `.\build.ps1` on your own machine are untracked build output for local testing; what the updater serves users is the set of assets published by the workflow from the tagged commit.

---

## Known limitations

- **Windows only**, and **WebView2 required**. Özil is not a standalone rendering engine; it depends on Microsoft's WebView2 Runtime and its behavior and terms. Özil can only influence engine settings that WebView2 exposes.
- **One shared web engine.** A normal window and private windows share a single WebView2 environment per profile; changing web-engine settings (hardware acceleration, Reduce SSD writes, DNS, password import, audio-capture extension) restarts the engine and reloads tabs, and some changes are refused while a private window is open.
- **Memory limits are soft.** The memory limit only shortens the inactivity time before eligible background tabs sleep; it cannot cap total memory below WebView2's actual usage, and exempt/active tabs may keep total use above the limit. It is unrelated to total system RAM.
- **Ad blocking is static and best-effort.** The compiled-in list (124 domains) and cosmetic script have no user lists, allowlist, or updates; some ads (for example Spotify audio ads) remain, and blocking can break sites.
- **Extensions:** Manifest V2 is rejected; Chrome themes/apps are not extensions; some Chrome Web Store extensions are not offered to third-party browsers; extensions do not run in private windows; new extensions require reloading already-open pages; audio-capturing extensions need an engine restart.
- **Media download:** YouTube is excluded by design; DRM-protected media is never handled; live streams are not supported; separate audio and video streams cannot be merged; at most 24 items are listed and HLS playlists are capped at 8 MB.
- **Passwords:** no export; CSV import is unavailable in private windows and needs an engine restart; existing entries are not overwritten.
- **Google sign-in and sync** are disabled unless a `google.json` OAuth client is supplied; sign-in and sync depend on Google's services and the user's own Drive.
- **Translation** depends on Google Translate and requires a network connection; translations fail gracefully with a message.
- **History** is capped at 5,000 entries. **Unload from memory** discards form input. Sleeping tabs replay page state only after waking, and long-running background work is paused unless the site is on the never-sleep list.
- **Interface languages** cover six languages; website language preference updates after a restart; DevTools stays English-only.
- **Legacy identifiers** (`%LOCALAPPDATA%\Madify`, `madify://`, `MADIFY_DATA`, `madify-sync.json`, window classes, mutex names, `pengaturan.json` and other storage file names) are retained for compatibility; `src/scene.rs` and some old wallpaper strings remain in the tree even though those wallpapers are no longer offered.
- **Updater:** Özil checks `StariX37/Ozil` releases, so only builds made from this source onward receive in-app updates; a copy built earlier still looked at the old fork. Because an update must be a higher version, the running version is never offered its own release.
- **No Store/MSIX packaging** is built from this repository (the old upstream packaging was removed), and **binaries are not code-signed**.
- **Single instance per data folder:** launching Özil again with the same data folder hands the URL to the existing window instead of opening a second normal window; private windows are separate processes.

---

## Acknowledgements

Özil is derived from [Madify](https://github.com/madriztra/Madify-Source), originally created by **madriztra**. Madify is distributed under the MIT License. Özil builds upon the original project with additional modifications, features, improvements, and its own branding. We acknowledge and thank the original developer for making the project open source.

Additional credits:

- **PhamTriHien** — page translation/quick translate and the media-finding work are based on contributions credited in `src/translate.rs` and `src/media.rs` ("Based on work by PhamTriHien").
- **Microsoft** — web pages are rendered by Microsoft Edge WebView2, which is Microsoft software governed by Microsoft's own terms; the interface uses Windows' Segoe Fluent/MDL2 icon glyphs.
- **11Dowski** — Özil product identity and the original Özil artwork and wallpapers kept in `Ozil_backgrounds/` and generated into `assets/branding/`.

Third-party Rust crates listed in `Cargo.lock` remain under their respective licenses.

---

## Licence

Özil is released under the **MIT License**; see [LICENSE](LICENSE) for the full text.

- The original Madify copyright notice, `Copyright (c) 2026 madriztra`, is preserved in full, together with the complete MIT permission and warranty notice. It must not be removed.
- The LICENSE file additionally carries `Copyright (c) 2026 Amitabh Singh (StariX37)` for the modifications and additions made for Özil. StariX37 is the maintainer of this repository, not the creator of Madify.
- The README's acknowledgement above supplements the LICENSE; it does not replace or modify any licence term.
- Microsoft Edge WebView2 is not distributed with this source and is governed by Microsoft's terms. The Rust dependencies are governed by their own licenses as listed in `Cargo.lock`.

---

## Issues and contributions

- **Bugs and feature requests:** open an issue at https://github.com/StariX37/Ozil/issues. Include what you expected, what happened, your Windows version, the WebView2 version shown in **Settings → About**, and steps to reproduce.
- **Pull requests:** read [CONTRIBUTING.md](CONTRIBUTING.md) and use the [pull request template](.github/PULL_REQUEST_TEMPLATE.md). Run `.\build.ps1 -Test` and keep changes focused and in the style of the surrounding code. No contributor licence agreement is required; contributions are accepted under the repository's MIT License.
- **Security:** please do not open a public issue for a security vulnerability. Use GitHub's private vulnerability reporting for this repository if it is enabled, or contact the maintainer privately.
- **License and attribution of contributed work:** if you add code, text, images, or translations that are not your own, name their source and license in the pull request and keep existing copyright and license notices intact.
