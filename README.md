# DeskDusk

**Your Claude Code and Codex usage, as a landscape.** The fuller your limits get, the later the day becomes. The faster you burn tokens, the rougher the weather. One glance at the scene tells you where you stand, without reading numbers.

[Download](../../releases/latest) · [Website](https://jakelim17.github.io/deskdusk/) · [한국어](README.ko.md)

![The scene moves from day to dusk to night as limits fill, and snow starts when the burn rate rises](Docs/screenshots/demo.gif)

Free and open source (MIT) for macOS and Windows. It reads the log files Claude Code and Codex already write on your computer: no account, no sign-in, nothing sent anywhere by default.

- **Dashboard** with limits, reset times, tokens today, the last 7 days, per-project usage, and an API-price estimate
- **Desktop widgets** that float above your windows or sit on the desktop, in three shapes
- **Menu bar summary** on macOS ("Claude 62% · Codex 27%") and a number icon in the Windows tray
- **11 scenes**, 4 kinds of weather, Korean and English

![Dashboard](Docs/screenshots/dashboard-en.jpg)

| Widget | Near the limit |
|---|---|
| ![Desktop widget](Docs/screenshots/widget-scene-en.jpg) | ![Dashboard at night](Docs/screenshots/dashboard-night-en.jpg) |

![Number strip widget](Docs/screenshots/widget-strip-en.jpg)

Screenshots use sample numbers and project names.

## Download

Get it from the [releases page](../../releases/latest).

- **macOS (Apple Silicon and Intel)**: open `DeskDusk-1.1.0-universal.dmg`, drag DeskDusk into Applications, and open it from there (running it straight from the dmg shows a reminder). The file is notarized by Apple, so it opens right away.
- **Windows (x64)**: run `DeskDusk_1.1.0_x64-setup.exe`. It is not code-signed, so if SmartScreen warns you, choose "More info → Run anyway". It was installed and run on a clean Windows install, but has not been tested much on PCs with real usage.

On first launch one widget floats above your windows; use the menu bar (tray on Windows) icon to open the dashboard and toggle widgets.

> What has been checked: built and used daily on macOS (Apple Silicon). The Intel build ships in the same file and was run under Rosetta, not on a real Intel Mac. The macOS release is signed with an Apple Developer ID and notarized. The Windows installer is installed and run on a clean Windows machine for every release; it is unsigned, so installing it shows a warning.

## How it works

By default DeskDusk **never signs in to any service.** Claude Code and Codex write log files on your computer as you use them, and DeskDusk only reads those files.

```
Claude Code / Codex CLI ──(used as usual with your own account)──▶ Anthropic / OpenAI servers
        │
        │ writes logs on this computer every time
        ▼
  ~/.claude/projects/   ~/.codex/sessions/     ◀── DeskDusk reads only these
```

| What you want to see | Setup needed |
|---|---|
| Claude and Codex token usage, last 7 days, per project | None. Just open the app |
| Codex limits (%) | None. Codex writes its limits into the logs |
| Claude limits (%) | One-time connection, a single button under Settings → Connections. For per-model limits, the opt-in feature on the same screen (read the warning) |

Claude limits need a connection because Claude Code does not write them to its logs; it only passes them to its status line. The Connections panel opens once on first launch.

## What it shows

- **Usage limits** — Claude (5-hour and weekly) and Codex usage and reset times
- **Tokens today** — new input, cache, and output, plus the rhythm of the last hour
- **Where it went today** — top three projects (working folders) and cache share
- **Last 7 days** — a stacked bar per day for Claude and Codex
- **If billed via API** — today's and the week's tokens converted at API list price (an estimate, not your subscription fee)
- **At this pace** — an estimate of when you will hit a limit at your average pace
- **11 scenes** — City, Sea, Cherry Blossom, Lake, Neon, Palace, Observatory, and four workspaces (Developer, Designer, Writer, Café). All react to usage.
- **4 kinds of weather** — rain, snow, dust, thunderstorm. "By season" follows the month.
- **Your own layout** — drag cards, resize them from the corner, lock them, hide the ones you do not need, and choose which services to show. Everything is in Settings and is kept between launches.
- **Desktop widgets** — small borderless windows shown on every desktop. You can open several, and right-clicking a widget lets you pick its shape (scene and numbers, number strip, scene only), what it shows, which services, and which scene. By default a widget floats above other windows; turn off "Keep on top" for a widget, or "Float widgets above windows" in the menu bar menu, to keep it on the desktop behind them (it still shows on top for about 3 seconds when you turn it on or move it). Drag to move; double-click to open the dashboard. These are not macOS system widgets from the widget gallery; toggle them in Settings or from the menu bar menu.
- **Menu bar summary** — one limit per service stays visible after you close the window ("Claude 26% · Codex 3%"). By default it is the fullest one; under Settings → Menu bar shows you can pick which limit to show for each service (5-hour, weekly, or weekly per model), and the widget's big number follows the same choice. The Windows tray cannot show text, so the icon itself is drawn as the fullest limit's number (background in the service color) and hovering shows the full summary. If the icon sits in the overflow area (^), drag it onto the taskbar.
- **Limit alerts** — a notification when a limit passes 80% and 95%. Off by default; turn it on in Settings.
- **Korean and English** — switch in Settings. The first launch follows the system language.
- **Launch at login** — off by default. When enabled, it starts in the menu bar without opening the window.
- **Automatic updates** — once a day DeskDusk checks GitHub, downloads a new version, and installs it when you click "Restart to update" in the dashboard or menu bar menu, or when you quit. Downloads are installed only after their signature is verified with the public key built into the app. Only the app version is sent; turn it off in Settings. This works from 1.0.1 on; earlier versions need one manual download. Turn on "New version alerts" under Notifications (off by default) to get one system notification per version when an update is ready.

## How the scene changes

| Value | Scene |
|---|---|
| Limit used, 0% → 100% | Early morning → Midday → Late afternoon → Dusk → Night |
| Burn rate, 100K → 5M tokens per minute | Calm → Clear → Cloudy → Drizzle → Rain (snow, dust, and storms follow the same steps) |

Without limit data the sky follows the real time of day. Try both values in Settings → Scene preview.

### Painted backgrounds

Day, dusk, night, and overcast paintings for all 11 scenes live in `src/assets/bg/` (made with OpenAI Codex image generation; OpenAI's terms assign rights in the output to the person who made it, and they are provided here under the same MIT license as the source. As AI-generated images, similar ones may exist elsewhere). As limits fill, the painting cross-fades from day to dusk to night; when you burn fast it moves to the overcast painting, and the weather effect is drawn on top.

To use your own, put `<scene>-day.jpg` or `.png` in the same folder. `-dusk`, `-night`, and `-overcast` are used when present. Scene names: `city`, `sea`, `sakura`, `lake`, `neon`, `palace`, `observatory`, `developer`, `designer`, `writer`, `barista`.

### About the API-equivalent cost

It is calculated from `src-tauri/pricing.json` (US dollars per million tokens). It is not what your subscription charges; it is the list price if the same usage had gone through the API. Cache writes are split into 5-minute and 1-hour caches. Long-context surcharges and batch discounts are not applied. Claude prices come from Anthropic's official pricing page and Codex prices from OpenAI's official pricing page (checked 2026-11-11). Models missing from the table are left out of the cost and listed under Data sources. When prices change, edit the file and rebuild.

## Where the data comes from

By default, only local logs on this computer. No credentials (keychain or auth files) are opened. The only network requests are the once-a-day update check to GitHub (which sends nothing but the app version and can be turned off in Settings) with the download of a new version, and the opt-in feature below.

| Value | Source |
|---|---|
| Claude tokens | session logs in `~/.claude/projects/` |
| Claude limits | the Claude Code status line (needs the bridge below) |
| Codex tokens and limits | session logs in `~/.codex/sessions/` |

Limit values read from local logs are from **the last time you used each tool**, so they can be stale. The app shows how old they are.

### Connecting Claude limits

Open Settings → Connections → Connect Claude limits. The button does two things.

1. Places a small script at `~/.deskdusk/statusline.mjs`. It takes the values Claude Code passes to its status line, keeps only the limits, and writes them to `~/.deskdusk/claude-limits.json`. It makes no network calls (source: `scripts/claude-statusline-bridge.mjs`).
2. Registers that script under `statusLine` in `~/.claude/settings.json`. A backup named `settings.json.bak-deskdusk-<date>` is left next to it first, and no other setting is touched.

If you already use another status line it is not overwritten; call the script above from your own status line script instead. Node.js is required. Disconnect removes only the status line entry.

After connecting, use Claude Code in a terminal once to get the first value.

Known limitation: sessions in the Claude desktop app do not run the status line, so the values do not update there. Per-model weekly limits (such as Fable) are not passed to the status line either, so they are not shown.

### Fetch exact Claude limits (opt-in, off by default, read the warning)

The status line bridge only updates when you use Claude Code in a terminal, and it does not carry per-model weekly limits (such as Fable). Turning on Settings → Connections → Fetch exact Claude limits asks `https://api.anthropic.com/api/oauth/usage` for your limits every 10 minutes using the Claude Code login token stored on this computer.

**Warning**: Claude Code's official documentation does not allow third-party apps to handle Claude login credentials or session tokens, and says Anthropic may act on accounts without prior notice. The feature therefore turns on only after you read the warning and check "I understand the above", and anyone who had it on in 0.1.4 or earlier must accept again in the new version. Turn it on only if you understand the risk and accept it yourself.

- The login (the `Claude Code-credentials` keychain item on macOS, including items with a suffix after that name; `~/.claude/.credentials.json` elsewhere) is used only for that request and is never stored, logged, or modified.
- macOS asks for keychain access under the name "security" when you turn it on. If you deny it, DeskDusk will not ask again until you turn the feature off and on.
- You need to have signed in to Claude Code (`claude`) in a terminal once.
- This is not an officially documented endpoint and may change or stop working at any time.

### Show Antigravity limits (opt-in, off by default, read the warning)

Antigravity writes token usage to its conversation logs but does not write its limits to any file. Turning on Settings → Connections → Show Antigravity limits asks the Antigravity app running on this computer for the remaining limits over a local address (`127.0.0.1`), once a minute.

- Requests never leave this computer. Your Google sign-in is not read.
- Only the local connection details Antigravity writes while running (the port and session value in `~/.gemini/antigravity/daemon/hub_<pid>.json`) are used for the request. They are not stored or logged.
- Only the quota summary is requested. Calls that also return your account name or email are not used.
- **Caution**: this is not a method Google has published or documented. The Antigravity terms neither allow nor prohibit this kind of use (checked 2026-12-11). It can stop working with any update. Turn it on at your own risk.
- No values are available while Antigravity is closed. Checked on Antigravity 2.39.

## Build and run

You need Node.js and Rust, plus the Xcode command line tools on macOS, or the Visual Studio C++ build tools and WebView2 on Windows.

```bash
npm install
```

```bash
npm run dev
```

To build the macOS app bundle (`DeskDusk.app`):

```bash
npm run build
```

Build the Windows installer on Windows with the command below, or run this repository's `windows-build` GitHub workflow from the Actions tab.

```bash
npx tauri build --bundles nsis
```

A build you make yourself is ad-hoc signed, so on another Mac the first launch is blocked (allow it under System Settings → Privacy & Security → Open Anyway). To sign with your own Developer ID, set `APPLE_SIGNING_IDENTITY` to the certificate name when building, notarize the resulting dmg with `xcrun notarytool submit`, and attach the ticket with `xcrun stapler staple`. On Windows, choose More info → Run anyway on the SmartScreen warning.

### What launch at login does

On macOS, turning it on creates one file, `~/Library/LaunchAgents/dev.chronocode.deskdusk.autostart.plist`; turning it off deletes it. On Windows it adds or removes one value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. If you move the app, turn it off and on again.

```bash
/Applications/DeskDusk.app/Contents/MacOS/deskdusk --autostart status
```

## Tests

Automated tests for the core (log reading, deduplication, 7-day history, cost, limit connection, widget settings, parsing the server response, update check, and more):

```bash
cd src-tauri && cargo test --lib
```

Serve the `src` folder with any static server to see the UI with sample data. Add `?widget=1&shape=strip` to the address to see the widget shapes. Test results (in Korean) are in `Docs/Test-report-2026-11-10.md`.

## Known limitations

- The Windows installer is built and smoke-tested on GitHub's Windows runner (`.github/workflows/windows-build.yml`): it installs, starts, and shows the widget and tray icon. It has not been tested much on PCs with real usage.
- Claude Code and Codex are fully supported. Antigravity shows tokens only by default, because it does not write its limits to local files. Limits appear only when you turn on the opt-in "Show Antigravity limits".
- Logs are read from the default folders (`~/.claude`, `~/.codex`). If you moved a config folder, choose it under Settings → Connections → Log folders. Usage from other computers, the web apps, or WSL is not counted.
- The first read can take a few seconds (about 4 seconds for 2.6 GB of logs from the last 7 days). After that only new lines are read.
- "Active sessions" counts log files written in the last 3 minutes, which can differ from what is really running.
- The pace estimate is a simple average and misses when your usage pattern changes.

## Third-party code

Tauri 2 with the official notification plugin (`tauri-plugin-notification`), `serde`, `chrono`, and `dirs`. All are MIT or Apache-2.0.

## Similar tools

Many good tools solve the same problem: [CodexBar](https://github.com/steipete/CodexBar), [OpenUsage](https://github.com/robinebers/openusage), [ccusage](https://github.com/ryoppippi/ccusage), and for ambience [Token Lounge](https://github.com/pyungjae9492/token-lounge-releases). DeskDusk focuses on one idea: usage changes the scenery.

A personal project, not affiliated with Anthropic or OpenAI. Claude and Codex are trademarks of their respective owners.

## License

MIT. See [LICENSE](LICENSE).
