# Runtime notes

What was checked by running the game, newest first. Paths use
`$OR2006_GAME_DIR` for the player's game folder.

## Pending (2026-12-22, the Get-the-game and swarm work)

- The curated "Get the game" links (PCGamingWiki, GOG Dreamlist) were
  checked against those pages, but the owner has not reviewed the list
  itself before release.
- `--get-game` printed the sources (host test); not yet run from a
  terminal under Wine.
- The three pins (`game.torrent` `528224fc…` 1.1 GB, `tweaks.torrent`
  `aa2f4f25…` 8 MB, `hd-pack.torrent` `3b594c79…` 3.2 GB) were built
  from the owner's own copies (`packaging/update-swarm-torrents.sh`,
  `packaging/update-hd-pack-torrent.sh`), and tests keep them consistent
  (the pack with its HTTPS pin, the game with the known-editions table,
  the same `udp://` trackers).
- A peer fetch of the HD pack was proven end to end on loopback with two
  engines (host and under Wine, i686); a real fetch from another player
  over DHT and the open trackers is the first live check.
- Sharing all three while the game runs (`seed = on`) and
  `rea-seed.exe` headless: the engine starts and stops with the run
  (tests); a real session seeding to another player over the internet is
  pending the first live peer (docs/SWARM.md).
- The README screenshots were retaken on 2026-12-22 from the launcher's
  own window code, headless (`cargo run -p or-shots --features shots`,
  rendered offscreen with egui_kittest on the GPU): the two new rows (the
  Get the game from links, From other players + Share with other players)
  are in them, and a stale "predates the layout" note was removed.

## Platform matrix (as of 2026-11-02)

| Platform | Status |
| --- | --- |
| Linux, `or-play` with Wine 11.21 + gamescope | played by the owner (2026-11-02) |
| Linux, the AppImage's bundled Wine | **pending** |
| Native Windows 10/11 | **pending** (never played; the window and the download only ran under Wine) |
| Proton (Steam, non-Steam game), without `or-play` | **pending** |
| Steam Deck, Game Mode, as a non-Steam game (controller, 1280×800, suspend/resume) | **pending**; the Steam Deck look is made of individually verified values |
| Multi-monitor, HiDPI/4K, ultrawide | 4K under Wine played; the others **pending** |

## Unverified options (in the window, effect not yet seen in the game)

- Frame rates above 60: reached (119.6 fps at 120, uncapped with `unlimited`,
  2026-11-02 headless pass); how smooth the interpolation looks needs eyes.
- Impulse triggers (needs Windows and an Xbox One/Series pad).
- Input APIs other than XInput and WGI under Wine (RawInput, DirectInput)
  with a pad, and WGI on native Windows (each one starts and quits cleanly
  without a pad: 2026-11-02 headless pass).
- The HD pack drawn in a race (the download and unpack were checked).
- `DX/FOG = 1` versus 0 (a side-by-side wasn't captured).

## 2026-12-21: issues #13 and #14, standalone portable copy and DirectInput wheel bindings

- **Issue #14 (Thrustmaster T300RS + T3PA pedals on Windows 10):** disassembly
  of `OR2006C2C.exe` (`68ceb386…`) confirmed why pedals acted as a split
  combined axis and rim face buttons did not confirm or cancel in menus when
  `rea_dinput.dll` (`UseNewInput = false`) was active. `0x402640` and
  `0x404050` defaulted the 7 DirectInput axis slots to `[8, 8, 2, 0, 4, 1, 3]`
  (separate Gas/Brake off, combined Gas/Brake on `lZ` where `"rea wheel"`
  exposes Throttle `-32768..+32767`, and Menu Up/Down on `lY`), `0x402dbf` and
  `0x402dfb` computed `(eax * 255) / 32767` on signed `-32768..+32767` pedal
  readings (leaving `-32768..+3855` dead), `0x738b48` mapped Confirm/Cancel to
  buttons `0` and `1` (the T300RS shift paddles), and `0x404156` reloaded stale
  `License.dat` records that had cached `axes[5] == 1`. `wheel::patch_tweaks_exe`
  now patches all six sites on the runtime copy of `OR2006C2C.exe` before
  `rea_dinput::import_into`, using `rea-launcher-sdk v0.18.1`'s
  `WheelButtons::THRUSTMASTER` and multi-hat POV fallback. Pending confirmation
  on native Windows with a physical T300RS.
- **Issue #13 (standalone portable copy after deleting original game folder):**
  verified by host `egui_kittest` (`window::tests`) and headless Wine
  integration test (`tests/portable.rs`) that once `data\OutRun2006` holds a
  completed `.or-manifest` and its synced game data files, **Play** and
  `--check` stay ready even after the original game folder is removed.

## 2026-12-14 — OutRun2006Tweaks 1c0eb02f, real game, headless (agent)

Setup: the `gaming` distrobox (Wine 11.23, gamescope 3.17.0, NVIDIA RTX),
the package of this branch (`packaging/package.sh`; `tweaks/dinput8.dll`
byte-identical to upstream's artifact of run 49069925104), the owner's
install (`$OR2006_GAME_DIR`, read only; the Tweaks EXE edition
`68ceb386…`, unchanged in this build), a fresh throwaway prefix, private
`HOME`/`XDG_*`, a private PipeWire with a null sink and its device monitors
off, `gamescope --backend headless` 1280×800, `--look steam_deck`, every
process from `env -i`, stopped with `wineserver -k` after the timeout.

| Check | Result |
| --- | --- |
| Tweaks loads and logs | VERIFIED: `OutRun2006Tweaks.log` written; every hook `apply successful`, the new ones included (`FixSpecularSign`, `RestoreBrightnessOption`, `FixIncorrectShading` read as `1`); `EnableTextureCache: false`, the launcher's keys as written; `SkyGlowStyle: 1` (upstream's default) |
| The game reaches Direct3D and keeps running | VERIFIED: NVIDIA SSAA path, glow buffers sized; still running after 120 s |
| Crash dumps | none (`CrashDumps/` empty, no `.dmp` or `.zip`) |
| `--wheel on --wheel-log on`, no wheel plugged in | VERIFIED: `OR2006C2C.exe imports rea_dinput.dll`, Tweaks `UseNewInput: false`, `rea_wheel.log` shows the virtual wheel created and acquired through Tweaks' `dinput8.dll`; still running after 75 s, no crash dump |
| Leftovers | none of our processes after each run |

Not checked: a race played to the end, the HD pack, a real wheel or pad,
native Windows. Harmless log lines as before (overlay INI missing, Segoe UI,
`UPnP: no devices`).

## 2026-11-03 — SDK v0.4.1, real game, headless (agent)

Setup: the `gaming` distrobox (Wine 11.21, gamescope 3.17.0), the release
build of this branch packaged with `packaging/package.sh`, the owner's
install (`$OR2006_GAME_DIR`, read only; the Tweaks EXE edition
`68ceb386…`), a fresh throwaway prefix, `HOME`/`XDG_*` and logs under
`.work/realgame/` (`bin/rg.sh`, `bin/win.sh`), audio to a private
PipeWire null sink with device monitors off, every process started from
`env -i`. Our processes were found by working folder, our prefix's
wineserver folder or a silent match of our own path; no other process's
command line or environment was read out. "Gone" is the time until none
of our processes (game, launcher, Wine, gamescope, or-play) is left.

| Check | Result | Evidence (`logs/1103-…`) |
| --- | --- | --- |
| First run on a fresh prefix, `--look steam_deck`: runtime (3,553 files), Tweaks, VC++, DXVK, soundtrack fix; game renders | VERIFIED: gamescope 1280×800, `outrun2006.ini` 1280×800; `or-play stop` exit 0, nothing left | `000935-stop` |
| `--look original` | VERIFIED: gamescope and the game 640×480 | `001440-wmclose` |
| `--look coast_to_coast` | VERIFIED after a fix: with no screen to read (headless) `REA_LOOK_SIZES` gave 640×480; or-play keeps 1920×1080 for it again (`fix(or-play): …`); the game 1920×1080 | `001910-sigint` (before), `002417-stop` (after) |
| WM_CLOSE (`wine taskkill /im OR2006C2C.exe`) | VERIFIED: `game exited with 0`, gone in 1.5 s | `001440-wmclose` |
| Alt+F4 (XTest into gamescope's X) | VERIFIED: the game quits (`game exited with 0`), gone in 2.1 s | `001818-altf4` |
| `or-play stop` | VERIFIED: exit 0, gone in 0.4 s | `002417-stop` |
| SIGINT / SIGTERM to `or-play` | VERIFIED: gone in 0.9 / 0.6 s, exit 143 | `001910-sigint`, `001654-sigterm` |
| gamescope ended (SIGTERM) | VERIFIED: gone in 0.6 s | `001737-gamescope` |
| The game's own Quit | NOT CHECKABLE HEADLESS (needs the menus); a person picks Exit | — |
| Play-time error under or-play (an unknown `OR2006C2C.exe` in a scratch folder) | VERIFIED: a dialog in gamescope with the SHA-256 and the unknown-edition link (`report::audience`); OK ends the launcher, nothing left | `002101-error` (`shot-dialog.png`) |
| Second start while the game runs | VERIFIED: `or-play --play` exit 5 (or-play's lock); `OutRunLauncher.exe --settings --linux` exit 5, no dialog; `--no-window` and `--download-hd-pack` show "OutRun 2006 or its launcher is already running." and exit 5 after OK; the log says `second start: … refused` | `001952-second` |
| Launcher killed while the game runs, plain Wine (no or-play's `wineserver -k`) | VERIFIED: the game keeps running; a new `--no-window` is refused before any sync (`process::find_running`), dialog, exit 5 | `002300-killplain` |
| Settings window on a fresh prefix | VERIFIED: it opens on the first start (the launcher ran itself again for GLX: two start lines in `launcher.log`); Alt+F4 closes it with exit 3 | `002504-win-first`, `002617-win-tabs` |
| Disabled rows | VERIFIED: impulse triggers under Wine and the HD pack switch show the reason once and keep their description; README screenshots retaken | `002617-win-tabs` |

Known, not ours: headless gamescope 3.17.0 often ends with a segmentation
fault after its child has quit, so `or-play` returns 139 in those runs
(also in the 2026-11-02 runs); nothing is left behind.

## SDK v0.3.0 pass — to check by running the game

(The two or-play items were verified on 2026-11-02; the Windows one is
pending.)

- `or-play --play --scaler fsr --resolution 1280x720`: `play.log` shows
  gamescope `-W 1280 -H 720 … -F fsr`; a plain `or-play --play` afterwards
  is back to `launcher.cfg`'s size and scaler.
- `resolution = off` under `or-play`: gamescope at 640×480, like the game.
- A runtime used by v0.2.0 on Linux, then this version on Windows: DXVK's
  `d3d9.dll` and `.or-dxvk` are gone and the game starts on the real
  Direct3D 9 (unit-tested with fake files).

## Clean exit and single instance — pending real-game checks

Under Wine + or-play, all but the game's own Quit and Steam's Stop were
checked with the game on 2026-11-02 (see that section); still pending
there: the game's Quit, Proton, native Windows.

Unit- and Wine-tested with fakes only (the instance mutex under
`wine-test`, or-play's stop/interrupt/lock in `linux/tests/`). To check
with the game, headless (`gamescope --backend headless`), each time
confirming afterwards that no `OR2006C2C.exe`, `OutRunLauncher.exe`,
`wineserver` or gamescope process is left and the saves were written back:

- the game's own Quit;
- Alt+F4 / `WM_CLOSE` to the game window (the launcher only waits for the
  game; it never closes it itself, so `close_gracefully` has no use here
  yet);
- Steam's "Stop" (Proton, without `or-play`);
- `or-play stop`, Ctrl+C and SIGTERM to `or-play`, and closing gamescope;
- a second `OutRunLauncher.exe` while the window is open (the window comes
  forward) and while the game runs (the "already running" message), on
  Windows and under Proton;
- a launcher killed while the game runs releases the instance: a new
  launcher could then start a second game from the same runtime. Check
  what the game and the runtime sync do then.

## SDK v0.2.0 pass — to check by running the game

- `outrun2006.ini` now keeps the game's `LANGUAGE`, `DX/ADAPTER` and
  `DX/FOG`: check a non-English install keeps its language (a runtime
  copy from v0.1.0 already holds `LANGUAGE = 0`; edit it in the game to
  check it then stays).
- The settings window's new layout (a note under every row, grouped
  Picture tab, 13 pt caption plate on the photo, lighter control borders):
  judge it by eye on Windows and under Wine, at 1280×800 and 4K. The
  README screenshots were retaken with it (2026-11-02).
- `--check`, `--help` and errors printed to the terminal on Windows
  (`console::attach_parent`) and a dialog when double-clicked.
- `or-play --play --scaler fsr` picks FSR for one run.
- `--look original` with `--no-window` plays the 2006 look.
- The HD pack download through the SDK's WinHTTP client and download row
  (same files as before; resume after Cancel).

## Unreleased — to check by running the game

Changes made after v0.1.0 from the cross-launcher audit, covered by unit
tests but not yet seen with the game:

- Saves sync (`.or-saves` in the runtime folder): kill the game mid-session
  after a save, start again, and check the save reaches the saves folder;
  then put an older backup in the saves folder and check the game loads it.
- Settings window under Wine on a 4K screen: created at 1.5x from the
  start (no resize after creation). Check it opens at full size and fully
  drawn under XWayland with fractional scaling, and still fits and centres
  on Windows at 150 % scaling. Also with Wine's DPI set to 144 and 192
  (`winecfg` → Graphics): the window must fit the screen, about 1.5x.
- `or-play`: the game now runs in a session of its own (pid + start time
  in the lock). Check `or-play stop` from another terminal ends the game,
  gamescope and Wine, through `OR_RUN="distrobox enter gaming --"` too, and
  that `or-play` then returns.
- gamescope now gets the race size as its output size too (`-W/-H` as well
  as `-w/-h`). Check the window still fills a 4K monitor with a 1080p race
  and the chosen scaler (FSR, nearest) still applies.
- `SDL_GAMECONTROLLER_ALLOW_BACKGROUND_EVENTS=1` and
  `SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS=1` are exported for the game and
  the settings window (OutRun2006Tweaks reads pads through SDL). Check the
  pad in menus and in a race with XInput and WGI, and that nothing reads
  it twice.

## 2026-11-02 — follow-ups: gamescope from the look, the adapter fallback

Same headless setup. `or-play --play --look steam_deck` with
`DX/ADAPTER = 1` written into the runtime's `outrun2006.ini` first
(`.work/realgame/logs/152154-wmclose`):

- gamescope started at `-W 1280 -H 800 -w 1280 -h 800` (the look's race
  size; it was 1920×1080 before), the game drew 1280×800.
- `launcher.log`: "warning: outrun2006.ini: DX/ADAPTER = 1 but only 1
  display adapter(s) attached; using 0 …"; the INI held `DX/ADAPTER = 0`
  when the game started and after it exited; `.or-game-ini-owned` records
  the player's 1. The game started and ran its attract mode (it stopped
  with "Direct3D can't be set up" before), then exited 0 on `WM_CLOSE`.
- Coast to Coast (the screen), Original (640×480), nothing set (640×480)
  and the flag order are covered by `linux/tests/scaler.sh`.

Upstream, not ours: gamescope 3.17.0's headless backend segfaults when it
shuts down after its child exits, so or-play reports exit 139 and the host
records a core dump. Every process is gone all the same.

## 2026-11-02 — SDK v0.3.3: Wine DLL overrides through AppDefaults

Same headless setup as the verification below. The launcher started with
plain `wine` inside a headless gamescope (no or-play, nothing exported but
the prefix, `WINEDEBUG=+loaddll`), `--no-window --look coast_to_coast`,
then closed with `WM_CLOSE`; `loaddll` lines for the bundled DLLs:

| DLL (runtime copy) | Before (v0.3.2 build) | After (AppDefaults written) |
| --- | --- | --- |
| `dinput8.dll` (Tweaks) | native | native |
| `d3d9.dll` (DXVK) | native | native |
| `msvcp140.dll` | **builtin** (Wine's, despite the copy) | native |
| `vcruntime140.dll` | **builtin** | native |
| `vcomp140.dll` | not loaded | not loaded |

(The game also loads Wine's `system32\dinput8.dll` builtin: Tweaks'
`dinput8` forwards to the real one.) `launcher.log`: "wine: OR2006C2C.exe
loads the bundled dinput8, d3d9, msvcp140, vcruntime140, vcomp140
(AppDefaults)"; `user.reg` holds the five `native,builtin` values. The game
ran and exited 0. Through `or-play --play` the same five lines read
native. Evidence: `.work/realgame/logs/151258-wmclose` (before),
`151719-wmclose` (after, plain wine), `151806-wmclose` (after, or-play).
Wine already prefers a program folder's `dinput8`/`d3d9`, so the visible
change is the VC++ runtime.

## 2026-11-02 — real-game verification, headless (agent)

Setup: the `gaming` distrobox (Wine 11.21, gamescope 3.17.0, DXVK 3.1.1,
RTX 5090), the release build of this commit range
(`cargo build --release --locked --target i686-pc-windows-gnu`, packaged
with `packaging/package.sh` from the pinned cache), the owner's install
(`$OR2006_GAME_DIR`, read only; the Tweaks EXE edition `68ceb386…`), a
throwaway prefix, `HOME`/`XDG_*` and logs under `.work/realgame/`, the
process environment scrubbed (`env -i`). A supervisor inside the box ran
`linux/or-play --play --game 'Z:\…' <flags>` with a `gamescope` shim on
`PATH` that adds `--backend headless`, a private PipeWire with a null sink
(`rea-null`, ALSA/Bluetooth monitors off; the game's audio went there),
waited for `OR2006C2C.exe`, took `gamescopectl screenshot`, did the
action, then checked every task carrying the run's tag (and gamescope by
pid), and ended whatever was left (TERM, then KILL). Every run ended with
no task left; no zombie of ours. Evidence: `.work/realgame/logs/<time>-<scenario>/`
(`supervisor.txt`, `launcher.log`, `play.log`, the INIs at start and
exit, process lists) and `.work/realgame/shots/`.

Within 20–40 s the game shows its boot logos or its attract video; menus
and races need input, so every screenshot is the attract mode.

| Check | Result | Evidence (`logs/…`, `shots/…`) |
| --- | --- | --- |
| First run: runtime (3,553 files), saves, Tweaks, VC++, DXVK, soundtrack fix, winebus baseline; game renders | VERIFIED | `134212-stop` |
| `--look original`: `outrun2006.ini` 640×480, `OutRun2006Tweaks.ini` = snapshot `look-original-wine.txt` (comments aside), boot logos shown, original "Rush a Difficulty" restored | VERIFIED | `135107-wmclose` |
| `--look steam_deck`: 1280×800, Tweaks INI = snapshot | VERIFIED | `135203-sigint` |
| `--look coast_to_coast`: the screen's 1920×1080 (gamescope's), Tweaks INI = snapshot | VERIFIED | `135309-sigterm` |
| `WM_CLOSE` (`wine taskkill /im OR2006C2C.exe`, no `/f`) | VERIFIED: the game honours it; `game exited with 0`, everything gone in 2.8 s | `135107-wmclose` |
| `or-play stop` | VERIFIED: gone in 1.2–3.0 s, or-play exits 0 | `134212-stop`, `135527-stop`, `140621-stop` |
| SIGINT to `or-play` (Ctrl+C) | VERIFIED: gone in 1.1 s, exit 143 | `135203-sigint` |
| SIGTERM to `or-play` | VERIFIED: gone in 1.1 s, exit 143 | `135309-sigterm` |
| gamescope ended (SIGTERM) | VERIFIED: gone in 2.6 s | `135408-gamescope` |
| The game's own Quit | NOT CHECKABLE HEADLESS: needs the menus; a person picks Exit and checks the same | — |
| Second `or-play --play` while the game runs | VERIFIED: "already running", exit 0, no second game | `135638-second` |
| Second `OutRunLauncher.exe --no-window` while the game runs | VERIFIED: the "already running" message on stdout and in `launcher.log` (`GameRunning`), exit 0, no second game. The window title ("OutRun 2006") doesn't match the game's ("OutRun2006: Coast 2 Coast" in its EXE; Windows matches the whole title), so the game's window is never taken for the launcher's: the log says `GameRunning`, not `WindowRaised` | `135638-second` |
| Second `--download-hd-pack` / `--settings --linux` while the game runs | VERIFIED as far as headless goes: same message and log line, then a dialog waits for OK (both started without `--no-window`); exit codes after OK not seen (unit-tested) | `135638-second` |
| Launcher killed (SIGKILL) while the game runs, under or-play | VERIFIED: or-play's inner script then runs `wineserver -k`, so the game ends with it (no orphan game); a new launcher afterwards starts normally. Native Windows not checked | `140005-killlauncher` |
| Saves written back on exit | Partly: `game exited with 0` after `WM_CLOSE`; no save was made in the attract mode, so nothing to copy. After `or-play stop`/signals the launcher is killed before its write-back (by design the next start syncs) | `135107-wmclose` |
| Frame rate 120 (`--fps-limit 120`, vsync on, gamescope `-r 144`) | VERIFIED: `FramerateLimit = 120`, `FramerateInterpolation = true` read by Tweaks; DXVK HUD 119.6 fps, frame times 6.3–10.4 ms. Smoothness of the interpolated frames: screenshot for the owner | `135408-gamescope`, `shots/135408-gamescope-shot-gamescopectl.jpg` |
| `--fps-limit unlimited --vsync off` | VERIFIED: `FramerateLimit = 0`, `VSync = 0`; DXVK HUD 4,363 fps in the attract video (the GPU runs flat out) | `135527-stop` |
| Input API `wgi`/`raw`/`dinput` (and `xinput`, the Wine default, every other run) without a pad | VERIFIED as far as it goes: `InputBackend` 0/1/2(/3) written and read, the new input hook applied, the game runs 20 s and quits cleanly, no CrashDumps. Reading a pad through each: NOT CHECKABLE HEADLESS (needs a pad and a person in the menus) | `140241-stop`, `140321-stop`, `140400-stop` |
| `outrun2006.ini` keeps `LANGUAGE`, `DX/FOG`, `DX/ADAPTER` | VERIFIED: set to 2/0/1 in the runtime copy, the launcher rewrote only the size (1920×1080) and kept them, the game kept them on exit, and its messages came up in German (`LANGUAGE = 2`) | `140130-wmclose` |
| `DX/ADAPTER = 1` on this machine | FAILED then, fixed since (adapter fallback, see above): DXVK under or-play shows the game one adapter (NVIDIA only), so the game stops with "Direct3D kann mit den aktuellen Einstellungen nicht eingerichtet werden" (Direct3D can't be set up). A copy whose INI names a second GPU won't start here; for the owner to decide whether the launcher should reset an adapter that isn't there | `shots/140130-wmclose-shot-gamescopectl.jpg` |
| `or-play --play --scaler fsr --resolution 1280x720` | VERIFIED: gamescope `-W 1280 -H 720 -w 1280 -h 720 … -F fsr`, the game at 1280×720, `launcher.cfg` unchanged (same MD5) | `140451-stop` |
| `or-play --play --resolution off` | VERIFIED: gamescope 640×480, the game 640×480 | `140526-stop` |
| SDL background-events variables reach the game | VERIFIED: `SDL_GAMECONTROLLER_ALLOW_BACKGROUND_EVENTS=1`, `SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS=1` in the game's environment | `140451-stop/mid.txt` |
| Settings window under Wine at DPI 144 and 192 | VERIFIED (screenshots for the owner): 1188×1026 at 144 and 1232×1064 at 192 on a 1920×1080 screen (shrunk to fit), 1760×1520 (2×) at 192 on 3840×2160; fully drawn each time | `shots/134951-win-dpi144-first.jpg`, `135011-win-dpi192-first.jpg`, `135032-win-dpi192-4k-first.jpg` |
| README screenshots | Retaken with this build at 96 DPI (commit `docs: retake the settings-window screenshots`) | `docs/images/launcher-*.jpg` |

Found on the way:

- **Fixed:** a `look =` line in `launcher.cfg` played that look, but the
  settings window opened on Custom at 640×480 and Play saved 640×480 over
  it (`fix(form): open the window on the look launcher.cfg names`).
- `or-play --play --look …` (and `look =` without a `resolution`) sized
  gamescope at 1920×1080 whatever the look's race size. Fixed since
  (gamescope from the look, see above).
- A `launcher.cfg` holding only `game =` (what `--play --game` writes on
  a first run) plays 640×480 (the documented exception for an unset
  resolution) while or-play still starts gamescope at 1920×1080, and the
  window shows Custom.
- gamescope 3.17.0's headless backend segfaults when it shuts down after
  its child exits (or-play then exits 139; a core dump is recorded by the
  host). Nothing is left behind; seen in the other launchers' runs too.
  Not seen with a real display yet.

Still pending: the game's own Quit, a pad through each input API, the HD
pack in a race, fog 0 vs 1 side by side, `or-play stop` through
`OR_RUN="distrobox enter gaming --"` from the host, native Windows,
Proton (Steam's Stop), the AppImage's Wine.

## 2026-11-02 — the owner's play-test before v0.1.0

The owner played through `linux/or-play` (gaming distrobox, Wine 11.21,
gamescope, 3840×2160, HD pack on, an Xbox-style pad):

- `or-play` first failed to start the game twice: its inner script killed
  Wine when `OR2006C2C.exe` wasn't up 3 s after start (Wine starting in a
  fresh gamescope takes longer), and the backgrounded game then died with
  the `distrobox enter` session. Fixed: or-play waits for the launcher, in
  the foreground.
- With Input API **XInput** the d-pad moves the menus; with
  Windows.Gaming.Input (Wine's) it did nothing and only the stick worked.
  XInput is now the default under Wine and Proton.
- Racing, A/B in menus, the stick: fine. "Working fine now" on the final
  build.

## 2026-11-01 — HD pack download, settings window, option audit

**HD pack download under Wine (WinHTTP).** `OutRunLauncher.exe
--download-hd-pack` in the `gaming` container's prefix (Wine 11.21)
downloaded the pinned 326 MB release from GitHub over HTTPS (WinHTTP
followed the redirect to GitHub's file servers), matched its SHA-256,
unpacked 3.2 GB (3,168,683,238 bytes) into `%LOCALAPPDATA%\OutRunLauncher\hd-pack\OR2-HD-GUI-v0.26.09a`,
removed the zip and wrote `hd_textures = on` plus the folder into
launcher.cfg. Not yet checked: the game drawing the pack's sprites in a
race, and the download from the window's HD Pack tab (same code path).

**Settings window under Wine.** Renders with the lld build (the GNU ld
2.47 crash is gone). At 880×640 the Picture tab ran under the footer and
the Play button; the window is now 880×760 (fits a 1280×800 Steam Deck)
and tabs scroll if they still overflow; the HD pack moved to its own tab.

**Gamepad in the menus (reported by the owner).** With
`InputBackend = 0` (Windows.Gaming.Input) and the then-default
`ControllerHotPlug = true`, A and B worked in the main menu but the d-pad
did nothing and the left stick moved the selection only sometimes; driving
worked. The owner's other agents were using the same pad at the time, which
may have interfered. Since then hot-plug is always off (it only drives the
legacy input path and rescans DirectInput every 2 s). To check next: the
menus with each Input API (WGI, XInput, DInput, RawInput) under Wine, one
pad, nothing else reading it. An automated check with a virtual uinput
Xbox 360 pad and headless gamescope didn't work: headless gamescope's
screenshots don't include the game's DXVK (Vulkan) surface.

**Option audit** against the Tweaks source at `08e5efb4` (see the commit
`fix(launcher): options audited against OutRun2006Tweaks`): character
select (can crash the game), hot-plug (ignored by the new input) and half
vsync (invalid for a borderless D3D9 window) removed; anti-aliasing is the
game's MSAA; the CD switcher's previous track is Z only with the new input;
`DX/FOG = 1` (the game's default); the in-game overlay's
`OutRun2006Tweaks.user.ini` no longer overrides the launcher's keys. A fog
0 vs 1 side-by-side wasn't captured; to do.

## 2026-11-01 — first end-to-end run on Linux (or-play, Wine 11.21)

Setup: the `gaming` distrobox (Arch, Wine 11.21, gamescope, NVIDIA RTX,
`/dev/ntsync` present), a fresh prefix at
`~/.local/share/or-launcher/prefix`, the package assembled by
`packaging/package.sh` (no texture pack), `launcher.cfg` with only
`game = Z:\…\$OR2006_GAME_DIR` and `resolution = 1920x1080`, started with
`linux/or-play --play`.

The game folder is a repack already patched by an older setup:
`OR2006C2C.exe` is OutRun2006Tweaks' replacement EXE (SHA-256
`68ceb386…6134c3`, recognised as "OutRun 2006 + OutRun2006Tweaks EXE"),
and it holds disabled SpecialK `d3d9.dll`/`d3d9.ini` copies and FXT tools.
It was only read.

**Crash found and fixed: broken kernel32 imports with GNU ld 2.47.**
The first run stopped right after the saves step with
`Unhandled page fault … at address 00449E24`. A symbol build under
`winedbg` put the fault in `win32::is_wine`: its `GetModuleHandleW` slot in
the import address table belonged to no import descriptor, so the loader
never filled it and the call jumped to the slot's unpatched hint/name RVA
(`0x448e24`, the `GetModuleHandleW` name entry). The missing descriptor was
windows-sys 0.61's raw-dylib `kernel32.dll` group (`CloseHandle`,
`GetModuleHandleA/W`, `LoadLibraryW`); the standard library's own
`kernel32.dll` import survived. GNU ld 2.47 (mingw-w64-binutils
2.47.20260726) keeps one descriptor per DLL name. Linking with lld keeps
both. `.cargo/config.toml` now links the Windows targets with
`-fuse-ld=lld`; CI installs `lld`. Any Windows build of this launcher made
with ld 2.47 crashes at start on every system, Wine or not.

**Second run, with lld:** every step logged and worked:

- runtime copy: 3,562 files on the first run, 0 on the next (manifest sync)
- saves: `Saved Games\OutRun 2006` created from the game's SaveGame
  folder, then mirrored in
- `tweaks: dinput8.dll installed`, `tweaks: OR2006C2C.exe installed`
- `vc++ runtime:` msvcp140, vcruntime140, vcomp140 installed app-local
- `dxvk: installed` (DXVK 3.1.1 x32 `d3d9.dll` in the runtime copy)
- `soundtrack: Rush a Difficulty restored`: the bundled `xdelta3.exe` ran
  under Wine; the song went from 3,055,933 to 3,447,457 bytes, the
  original kept in `Sound/Backup`
- `wine: controller baseline written`, DLL overrides
  `dinput8=n,b;d3d9=n,b;mscoree,mshtml=d`

The game started inside gamescope at 1920×1080 (DXVK swapchain 1920x1080,
FIFO). `OutRun2006Tweaks.log`: every hook applied (texture replacement, UI
scaling, new input, course replacement, D3D hooks), NVIDIA SSAA enabled
for transparency supersampling, sky glow buffers at 480×270, and the
controller found by the new input system (`onControllerAdded`). A
screenshot showed a race in 16:9 with Tweaks' widescreen HUD.

Harmless log lines: `Overlay::settings_read - INI read failed` (no
`OutRun2006Tweaks.overlay.ini` until the overlay saves one), `Segoe UI
unavailable` (the overlay falls back to its own font), `UPnP: no devices`,
DXVK's `Unhandled render state 176` / `Transparency supersampling (SSAA)
is unsupported` (Tweaks then uses its NVIDIA path).

Not yet checked by playing: the settings window under Wine and on
Windows, a full race with the CD switcher and rumble, vsync and frame
pacing above 60 fps, the HD texture pack, native Windows 10/11, Proton,
and the AppImage's bundled Wine.
