# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- **Saved replies.** Save your bank details, address or usual greeting once in Settings › Saved replies, then
  type `;bank` (or whatever you called it) and Space in any chat, and Cloister swaps in the text. One set works
  in WhatsApp, Messenger, Gmail, Discord and every other service. Pages only ever learn the shortcut words;
  a page gets a reply's text only at the moment you type its shortcut.
- **Waiting on you.** A new button in the title bar shows how many people messaged you since you last opened
  that app, across every service. Opening the app clears them; you can also mark one done, or snooze it for an
  hour, three hours or until tomorrow morning, when it comes back with a reminder. The list survives restarts
  and keeps only who, which app and when, never the message. Also in the command palette.

- **Drop files on a service.** Drag a file from your desktop onto a service in the sidebar: the tile lights
  up, the service opens, and the file lands in it ready to send, as if you had dropped it on the chat
  (WhatsApp opens its send preview, Discord its upload dialog). Up to 10 files and 200 MB at a time. If the
  page doesn't take the drop, Cloister tries the page's own file picker, and tells you either way. Only the
  files you dropped are ever read, straight from the system's drop event.
- **Dropping files straight onto a page works on Windows.** Cloister's own drag handler used to swallow files
  dropped on a service page, so dragging a photo into a WhatsApp chat did nothing. Pages now get those drops
  themselves.

## [0.5.2] - 2027-01-01

### Fixed

- **Discord downloads.** Clicking a Discord attachment, or its download button, did nothing. Discord opens
  files from `cdn.discordapp.com` in a new window, and Cloister let the engine open its own popup there, where
  the download was lost. Cloister now saves these files itself: they go to your Downloads folder and show in
  the title bar and the downloads list like any other. If the server refuses, the link opens in your browser
  instead. Thanks to rifatpriyo for the detailed report (#8).
- **Discord freezing when you switch to it.** Pages you switched away from were told to give memory back to
  Windows straight away, so a large page like Discord could freeze for a few seconds when you came back while
  Windows read it back from disk. Pages now give memory back only after 10 minutes out of sight, and get it
  back before they are shown.

## [0.5.1] - 2026-12-05

### Changed

- **Update checks are now opt-in.** Cloister no longer checks GitHub for new versions unless you turn it on.
  New installs choose in the welcome guide; people upgrading from an earlier version have checks turned off
  and get one question in the title bar ("Check for updates?"). "Check for updates" in Settings ›
  About still works any time. SECURITY.md, the README and the website now describe this request correctly;
  they previously said Cloister made no update checks. Thanks to James-Burgess for reporting it (#5).

### Fixed

- The full update manifest no longer appears in the log at startup; the updater now logs only problems.

## [0.5.0] - 2026-11-27

### Added

- **Presenting mode: invisible on screen share.** Press `Ctrl Shift S` (or use the tray or `Ctrl K`)
  before a call. People watching your screen on Zoom, Meet, Teams or a recording see a blank window where
  Cloister is, while you still see your chats, and every notification waits, VIPs included, because a
  system toast would show up in the share. Ending it tells you how many came in; they are in the
  notification list. Settings › Screen sharing can keep Cloister hidden from capture all the time. Works
  on Windows 10 (version 2004) and later and on macOS, where some newer capture apps may ignore it; not
  available on Linux.
- **A proper first run.** Pick several services at once, then a short guide shows the three keys that
  matter (Veil, Presenting and Focus) and ticks each one off as you try it, and offers a PIN for shared
  computers. It shows once and can be skipped; people updating from an earlier version see it once too.
- **Downloads.** Files you save in any service (a PDF in WhatsApp, an attachment in Gmail) now go straight
  to your Downloads folder, on every platform. The title bar shows the file while it saves and for a few
  seconds after: click its name to open it, or the folder to show it. The download button next to the bell
  lists everything saved since Cloister started, and the command palette has "Show downloads". The list is
  kept in memory only; the files stay. Programs and scripts (`.exe`, `.msi`, `.sh` and similar) are only
  shown in their folder, so one click never runs anything. File names are hidden while Veil is on.
- **Next unread: `Ctrl J`** (`⌘ J` on macOS) jumps to the next service with unread messages, in sidebar
  order. When nothing is waiting, Cloister says "All caught up". Also in the command palette.
- **Back to the previous service: `Ctrl Tab`** flips between the two services you used last, like Alt+Tab
  for your chats. Press it again to flip back.

## [0.4.3] - 2026-11-13

### Fixed

- **macOS: Cloister would not open.** The Mac app was not signed at all, so macOS on Apple Silicon called it
  "damaged and can't be opened" and offered no way past it. It is now signed (ad hoc). It is still not
  notarised by Apple, so the first launch asks once: open it, then click **Open Anyway** in System Settings ›
  Privacy & Security.
- **Links open in your browser again.** Clicking a link in WhatsApp, Discord and other services did nothing on
  Windows. Links that lead outside the service now open in your default browser as a new tab, including
  links opened by Ctrl or middle click and links the site opens itself. Wrapped links (such as Gmail's
  `google.com/url?q=…` or Messenger's `l.facebook.com/…`) open at their real destination instead of staying
  inside Cloister.
- Release builds on Linux no longer hang for hours when Ubuntu's package mirrors are unreachable.

### Added

- A [changelog page](https://muntahi-safwan.github.io/Cloister/changelog.html) and a
  [code signing policy](https://muntahi-safwan.github.io/Cloister/code-signing.html) on the website.

## [0.4.2] - 2026-11-11

### Added

- **Find in page.** `Ctrl F` (`⌘ F` on macOS) opens a search bar inside the current service. Every match is
  highlighted, `Enter` and `Shift Enter` (or `F3`) move between them, and `Esc` closes it. It also works from
  the sidebar and the command palette. It finds text the page has loaded; chat apps load older messages as
  you scroll up.
- **Hide message previews per service.** Right-click a service and turn on "Hide message previews": its
  notifications then show only the service name and "New message", while other services keep showing the
  sender and text. Those notifications are kept in the history without their text too. Also available when
  adding a custom website.

### Fixed

- Shortcut labels in Settings and the command palette show `⌘` on macOS.
- Settings no longer label app lock as Windows Hello only.

## [0.4.1] - 2026-11-10

### Changed

- **App lock now uses a Cloister PIN.** You choose a PIN (four or more characters) in Settings › Lock, and
  it always unlocks Cloister. Windows Hello is now an optional quicker way in. Before, the lock relied on
  Windows Hello alone, so when Hello failed (for example error `0xD000A002` from a damaged Windows PIN) there
  was no way to unlock. If you had the lock on, Cloister now starts unlocked; set a PIN in Settings › Lock and
  the lock is back on.
- App lock now works on macOS and Linux too.

### Security

- The PIN is stored only as an Argon2id hash in `lock.json`, never in `settings.json`. After five wrong
  guesses in a row, Cloister makes you wait 30 seconds, doubling up to five minutes.

## [0.4.0] - 2026-11-10

### Changed

- **Windows: one shared browser engine.** Every service now runs as a separate WebView2 profile inside the
  same browser process group as Cloister's window, instead of starting its own browser, GPU and network
  processes. Logins stay separate per service. **Upgrading signs you out of every service once**: the old
  per-service browser folders cannot be carried over (each encrypted its cookies with its own key) and are
  removed to free disk space.
- Memory in Settings › Services is now measured per renderer process, and the shared part is shown on its own
  line.

### Added

- **Pause in background** (Windows): a hidden service is suspended so the system can reclaim its memory, and is
  woken every few minutes (configurable) to catch up on messages. Opening it wakes it instantly. Choose it per
  service from the right-click menu under "In the background".
- **Refresh pages that grow too large**: a page hidden for 10 minutes that passes a size limit (800 MB by
  default) is reloaded quietly to undo slow memory leaks.
- "In the background" submenu to change a service's background mode at any time.
- **Automatic updates.** Cloister checks GitHub on start and every six hours (can be turned off in Settings ›
  About) and shows an "Update to x.y.z" button in the title bar. Updates are signed and only install when you
  click; on Windows the installer runs in passive mode and reopens Cloister.

## [0.3.0] - 2026-11-09

### Added

- App lock with Windows Hello (PIN, face or fingerprint): on start, after a chosen time away, or on demand
  with `Ctrl Shift L`, the title bar or the tray. While locked, service pages are hidden and notifications
  hide their text.
- Automatic Veil: when another window takes focus, or after a chosen time away.
- Clicking a notification opens Cloister on the service it came from.
- Recent notifications panel (bell in the title bar): the last 50, including held and silenced ones. Kept in
  memory only and forgotten when Cloister quits; hidden while Veil is on.
- Memory use per service in Settings › Services.
- "Sign out and clear data" for one service (right-click menu or Settings) or for every service at once.
- Installers for every platform from one tag: Windows (`.exe`, `.msi`), macOS (universal `.dmg`) and Linux
  (`.AppImage`, `.deb`, `.rpm`), built and published by the release workflow.
- A landing page with downloads that match the visitor's system (`site/`, deployed to GitHub Pages).
- macOS support: Cmd shortcuts and a separate sign in per service on macOS 14 and later.
- Branded Windows installer.

### Changed

- Linux: service pages now sit beside the sidebar instead of taking half the window.
- CI checks the backend on Windows, macOS and Linux.
- The background sweep runs every 30 seconds instead of every minute so away actions apply promptly.

## [0.2.0] - 2026-11-09

### Added

- Native right-click menu on sidebar services: open, mute (1 hour, until 08:00 tomorrow, until unmuted),
  rename, reload, sleep now, open in browser, copy link, remove.
- Multiple accounts: add the same catalog service again ("Add another"); each copy has its own profile.
- Quiet hours: a daily window when notifications are silenced (VIPs still get through).
- System-wide shortcuts: Ctrl+Alt+Space shows or hides Cloister; Ctrl+Alt+H turns on Veil and hides it.
- Start with Windows, minimised to the tray.
- Per-service zoom with Ctrl+Plus, Ctrl+Minus and Ctrl+0, remembered per service.
- "Asleep" state with a wake button when the open service has been put to sleep.
- Command palette actions for the current service: mute, rename, sleep.

## [0.1.0] - 2026-11-09

The first release.

### Added

- Main window with a service rail, custom title bar and command palette.
- Built-in recipes for WhatsApp, Messenger, Discord, Gmail, Outlook, Telegram, Slack, Microsoft Teams,
  Facebook, LinkedIn and Proton Mail.
- Custom websites with initials or site icons, tile colours and per-service behaviour.
- Isolated browser profile per service; lazy loading; optional unloading of idle services.
- Native notifications, unread counts from page titles, taskbar overlay badge and tray tooltip.
- Veil privacy mode with per-recipe blur regions and redacted notifications.
- Focus sessions with held notifications, a VIP list and an end-of-session summary.
- Settings for Veil, focus, tray behaviour and services.
- Theme picker with six themes (Quiet Room, Midnight, Forest, Mono, Paper, Daylight) and a "Match Windows"
  option. Previews are drawn with each theme's real colours; tests check WCAG AA contrast for every theme.
- Catalog entries show service icons before they are added (via DuckDuckGo's favicon service), with the
  site's own icon used once a service is opened.
- Site icons in the sidebar, reported by each page; switch between site icon and initials in Settings.
- Drag to reorder services in the sidebar, with Alt+Up/Down as a keyboard alternative.
- Low-memory mode for background pages using WebView2's memory target level (on by default).
- "Send test" notification button in Settings, and logging of how each notification was routed.
- About section crediting the author.

### Fixed

- The service bridge did not run after formatting changed how `bridge.js` ended, which disabled
  notifications and Veil inside service pages. The bridge now calls itself and is covered by tests.
- Veil blurs chats, messages and other list rows individually, so hovering reveals only the row under the
  pointer (after a short delay). The open WhatsApp chat's header is blurred too.
- Veil now uses constructable stylesheets so a site's Content Security Policy cannot block it, and blurs
  the whole page if a recipe's regions are no longer found.

[Unreleased]: https://github.com/Muntahi-Safwan/Cloister/compare/v0.5.2...HEAD
[0.5.2]: https://github.com/Muntahi-Safwan/Cloister/releases/tag/v0.5.2
[0.5.1]: https://github.com/Muntahi-Safwan/Cloister/releases/tag/v0.5.1
[0.5.0]: https://github.com/Muntahi-Safwan/Cloister/releases/tag/v0.5.0
[0.4.3]: https://github.com/Muntahi-Safwan/Cloister/releases/tag/v0.4.3
[0.4.2]: https://github.com/Muntahi-Safwan/Cloister/releases/tag/v0.4.2
[0.4.1]: https://github.com/Muntahi-Safwan/Cloister/releases/tag/v0.4.1
[0.4.0]: https://github.com/Muntahi-Safwan/Cloister/releases/tag/v0.4.0
