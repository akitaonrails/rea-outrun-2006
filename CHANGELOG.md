# Changelog


## Unreleased

## [0.8.0] - 2026-12-22

### Added

- **The swarm shares all three** ([docs/SWARM.md](docs/SWARM.md), owner
  decision of 2026-12-22): the **Share with other players** setting (HD
  Pack tab, `--seed on`) now shares the installed game, the package's
  Tweaks files and the HD pack — not only the pack — with the best
  discovery the engine offers: DHT, four open trackers
  (`packaging/swarm-trackers.txt`), peer exchange, and a UPnP mapping on
  the fixed port 42600. Only identified payloads are announced: a game
  build the launcher knows (`edition.rs`), the files the package shipped,
  a marker-verified pack. The package carries the three `.torrent` pins
  (metadata only: names, sizes, piece hashes) and `rea-seed.exe` for
  always-on seeding. New pins: `game.torrent` (the installed edition
  `68ceb386…`, 1.1 GB, infohash
  `528224fca7d2773eb4384608e0395cd00b362111`) and `tweaks.torrent` (the
  `tweaks\` folder, 8 MB, infohash
  `aa2f4f2568525775133e5313d1022778c7f4b93f`).

## [0.7.1] - 2026-12-22

### Fixed

- The Linux AppImage ships the HD pack's swarm pin (`hd-pack.torrent`)
  and `rea-seed.exe`: **From other players** and sharing reached the
  Windows zip only, because the AppImage carries an explicit list of
  payloads.

## [0.7.0] - 2026-12-22

### Changed

- Updated `rea-launcher-sdk` to `v0.20.0`.

### Added

- **"Get the game" links**: no copy yet? The Play tab (and
  `OutRunLauncher.exe --get-game`) points at the pages that know where
  this delisted game went — PCGamingWiki and the GOG Dreamlist — instead
  of leaving the player to a search engine. The window opens them in the
  browser; the list is the owner's, checked link by link.
- **"From other players"**: the HD Pack tab now has a second button
  beside Download (`--download-hd-pack-from-players` without the window):
  the same verified pack, fetched over BitTorrent from players who
  already have it, piece-checked and resumed like any download. The
  swarm's pin (`hd-pack.torrent`, infohash
  `3b594c799dde91b5ff8db195355f8c401844560d`) ships with the package,
  built from the pinned `v0.26.09a` release by
  `packaging/update-hd-pack-torrent.sh`; the fetched tree carries the
  same `.complete` marker, so no zip is downloaded on this path.
- **Sharing** (`seed` setting, `--seed on`): share the installed pack
  with other players while the window is open or the game runs; it stops
  with the game, sends only the verified, marker-checked pack, and says
  who is taking it. A headless `rea-seed.exe` ships for always-on
  machines (`rea-seed hd-pack.torrent <pack folder>`).

### Notes

- Bundles `rea-launcher-torrent` (librqbit, Apache-2.0; MIT OR
  Apache-2.0 for our part), built without TLS: the pin's announce URLs
  are `udp://` trackers. `deny.toml` and `.cargo/audit.toml` record the
  three advisories its dependency tree carries, with reasons.
- The peer fetch and sharing were verified end to end on loopback (two
  engines, host and under Wine); a fetch from a real player, with DHT
  and the open trackers, is the first live check
  (docs/RUNTIME_NOTES.md).

## [0.6.2] - 2026-12-21

### Changed

- Updated `rea-launcher-sdk` to `v0.18.1`.

### Fixed

- **Steering wheel pedals, shift paddles, and menu buttons ignored in-game
  (`wheel = on` / `auto`)**: when `rea_dinput.dll` (`UseNewInput = false`) was
  active, `OR2006C2C.exe` (`68ceb386…`) still used its stock DirectInput axis
  table `[8, 8, 2, 0, 4, 1, 3]` (reading `"rea wheel"`'s `lZ` throttle axis as
  a split combined gas/brake pedal, polling `lY` for menu Up/Down, and leaving
  the negative `-32768..0` half of separate pedal axes dead in `0x402dbf` and
  `0x402dfb`) and mapped Confirm/Cancel to DirectInput buttons `0` and `1`
  (the shift paddles on Thrustmaster and Fanatec wheels). The launcher now
  configures the runtime `OR2006C2C.exe` for separate full-range `lZ` gas and
  `lRz` brake axes, disables pedal-driven menu scrolling, skips stale pre-0.6.2
  `License.dat` combined-axis records, and maps shift paddles and rim face/menu
  buttons for Thrustmaster (`044f:*`), Logitech, and Fanatec wheels
  ([#14](https://github.com/akitaonrails/rea-outrun-2006/issues/14)).
- **Portable mode disabling Play after the original game folder is deleted or
  left on another PC**: once the first portable run has synced the game into
  `data\OutRun2006` (verified by `.or-manifest` and the synced data files), the
  settings window, `--check`, and game launches now run directly from
  `data\OutRun2006` when the original `game` folder is no longer present, and
  first-time portable setups also auto-detect a sibling game subfolder (such as
  `OutRun 2006\`) placed next to `OutRunLauncher.exe`
  ([#13](https://github.com/akitaonrails/rea-outrun-2006/issues/13)).

## [0.6.1] - 2026-12-20

### Changed

- Updated `rea-launcher-sdk` to `v0.17.1`.

### Fixed

- **HD texture pack not loading in portable mode**: `portable.txt` rewrites
  `hd_textures_folder` (and `game`, `runtime`, `saves`) in `launcher.cfg`
  relative to `OutRunLauncher.exe`. The launcher previously wrote that
  relative path verbatim into `TextureBaseFolder` in `OutRun2006Tweaks.ini`
  and then started `OR2006C2C.exe` with `runtime_dir` as its working
  directory, so `OutRun2006Tweaks` looked for the pack under `data\OutRun2006`
  and loaded no HD textures. Relative folder settings now resolve against the
  launcher's directory before generating `OutRun2006Tweaks.ini`, running the
  game, or checking the downloaded pack on the **HD Pack** tab, while
  `launcher.cfg` stays portable
  ([#12](https://github.com/akitaonrails/rea-outrun-2006/issues/12)).
- Wheel layer (`rea_dinput.dll`): `SetCooperativeLevel` now returns `E_HANDLE`
  for null or invalid exclusive/foreground window handles, and zero-duration
  force-feedback effects are created on the physical wheel with `INFINITE`
  duration (`rea-launcher-sdk` `v0.17.1`).

## [0.6.0] - 2026-12-19

### Added

- **Dedicated Wheel tab and pedal calibration wizard**: added the SDK's full
  **Wheel** tab (`Wheel support`, `Wheel` and `Pedals` device pickers,
  `Steering lock`, `Deadzone`, `Curve`, `Invert throttle`, `Invert brake`,
  `FFB strength`, `Reverse force feedback`, live steering/pedal bars, and the
  interactive **Calibrate pedals** wizard writing `rea_wheel.ini`), plus all
  matching `wheel_*` CLI flags and `launcher.cfg` keys
  ([#7](https://github.com/akitaonrails/rea-outrun-2006/issues/7)).
- **Logitech RS50 (`046d:c276`) and dual-clutch rim pedal selection**: updated
  `rea-launcher-sdk` to `v0.16.0`, recognising the Logitech RS50 direct-drive
  wheel base and selecting Logitech `lY` / `lRz` pedal axes past resting
  analog clutch paddles (`lRx` / `lRy`) when uncalibrated
  ([#7](https://github.com/akitaonrails/rea-outrun-2006/issues/7)).

### Fixed

- **Gamepads ignored in-game on Linux (AppImage and `or-play`)**: `or-play`
  and `OutRunLauncher.exe` previously seeded `winebus` with
  `Map Controllers = 0` (`SDL_ONLY`), which prevented `winexinput.sys` from
  receiving Xbox-style controllers even though `OutRun2006Tweaks` defaults to
  `InputBackend = 3` (`XInput`) under Wine. Both now seed
  `Map Controllers = 1` (`SDL_MAPPED`, before `wineserver` boots in `or-play`),
  upgrade existing pre-0.6.0 prefixes from `0` to `1` once, and set
  `SDL_JOYSTICK_HIDAPI=0` under Wine so `OutRun2006Tweaks`'s Windows SDL3
  reads `winexinput.sys` cleanly
  ([#11](https://github.com/akitaonrails/rea-outrun-2006/issues/11)).
- **Windows `Saved Games` known folder**: default save storage now queries
  Windows' `FOLDERID_SavedGames` shell API (`rea-launcher-sdk` v0.16.0)
  instead of assuming `%USERPROFILE%\Saved Games`.

## [0.5.7] - 2026-12-14

### Changed

- Updated the bundled OutRun2006Tweaks from `08e5efb4` (2026-08-26) to
  [`1c0eb02f`](https://github.com/emoose/OutRun2006Tweaks/commit/1c0eb02fa64bc29af055aff3efb7d3d8cdf78cfc)
  (2026-12-13). New upstream: the girls can drive with character selection
  (the launcher keeps that off, as before), a brightness slider back in the game's options,
  the car shine fix (`FixSpecularSign`), a cheaper and a fuller shading fix,
  the Xbox/arcade OutRun 2 glow (`SkyGlowStyle = 1`, used when Sky glow is
  on), an overlay font size picked from the resolution, and UPnP port
  mappings removed on exit. The replacement `OR2006C2C.exe` is unchanged.
  Every key the launcher writes is still there with the same meaning, and
  `EnableTextureCache` stays off: the prefetcher it guards is unchanged.
- OutRun2006Tweaks is now GPL-3.0 (from upstream commit `021e4bf5`). The
  package's `tweaks/` folder now also holds `NOTICE.txt`: its copyright, links
  to the exact source of the build (the upstream commit, its archive kept in
  this repository's `tweaks-1c0eb02f` release, the submodule commits and
  library tags), and the licences of the libraries built into `dinput8.dll`.
  `LICENSE.md` there is the GPL-3.0 text. The launcher still only installs
  and starts the mod as a separate program (`THIRD_PARTY.md`).

## [0.5.6] - 2026-12-14

### Changed

- Updated `rea-launcher-sdk` to `v0.14.2`.

### Fixed

- With the wheel on, Windows 11 no longer crashes the game at start
  (`0xC0000005`, before `rea_wheel.log` is written). `OR2006C2C.exe` keeps
  its import address tables in read-only `.rdata` and declares no IAT
  directory; once the launcher added `rea_dinput.dll`'s import, Windows'
  loader could not write those tables. The SDK now declares the IAT
  directory so Windows unprotects them; Wine was never affected
  ([#7](https://github.com/akitaonrails/rea-outrun-2006/issues/7)).
- `rea_wheel.log` (`wheel_log = on`) is now opened as soon as the game
  creates DirectInput, so it is written even when the wheel layer only
  passes the game through.

- `OutRun2006Tweaks.ini`: `EnableTextureCache` is now set to `false` (and
  cleared from `OutRun2006Tweaks.user.ini`), and `SceneTextureReplacement` and
  `UITextureReplacement` now follow `hd_textures` instead of staying `true`
  when the HD pack is off. Tweaks' background `EnableTextureCache` prefetcher
  uses two separate mutexes on one texture cache while holding stage loading
  at `LoadXmtsetObject_Step3`, which could freeze loading screens and
  end-of-stage fork streaming on multi-core CPUs; synchronous texture
  replacement still runs when the HD pack is enabled
  ([#10](https://github.com/akitaonrails/rea-outrun-2006/issues/10)).
- `launcher.log` now reports zipped crash bundles (`CrashDumps/*.zip`) as well
  as raw `.dmp` minidumps when `OutRun2006Tweaks` archives a crash report
  ([#7](https://github.com/akitaonrails/rea-outrun-2006/issues/7)).

## [0.5.5] - 2026-12-06

### Changed

- Updated `rea-launcher-sdk` to `v0.13.0`. For racing wheels: the wheel
  layer finds pedals whose first reading was all zeros (a Fanatec CSL DD
  standing still), guesses an uncalibrated pedal's rest only after it has
  held for 2 s (a pedal held down at start is no longer taken as released),
  reads the shared `wheel.ini` renumbered to its own axes (on Linux through
  `REA_HOST_DATA_HOME`, which `or-play` now exports), and with
  `--wheel-log on` its `rea_wheel.log` names each step before calling the
  driver for it, so a log cut short by a crash says where
  ([#7](https://github.com/akitaonrails/rea-outrun-2006/issues/7),
  rea-launcher-sdk#5).

### Fixed

- `--wheel-log on` (and `wheel_log = on` in `launcher.cfg`) now exist, as in
  the Colin McRae launchers: they write the wheel layer's `rea_wheel.log` in
  the private copy for bug reports. The flag was suggested in
  [#7](https://github.com/akitaonrails/rea-outrun-2006/issues/7) but the
  launcher refused it.
- The `launcher.cfg` template shows `#wheel = off`, the default since
  0.5.2, instead of `auto`.
- README: the wheel options (`wheel`, `wheel_lock`, `wheel_ffb`,
  `wheel_log`) are in the options table, and Troubleshooting says when to
  use the virtual wheel and how to report a crash with it.
- Racing wheels: the shared `wheel.ini` (the TeknoParrot hubs' and RAD
  Mobile's calibration) is no longer copied into the wheel layer's
  `rea_wheel.ini`. It numbers the axes the way SDL does, and copied there
  it won over everything without being renumbered: on a wheel without a Z
  axis the brake was read from the wrong axis. The layer from
  rea-launcher-sdk v0.13.0 reads that file itself and renumbers it
  (rea-launcher-sdk#5); the launcher's own calibration still comes first.

## [0.5.4] - 2026-12-02

### Changed

- Updated `rea-launcher-sdk` to `v0.12.9`.

### Fixed

- `or-play` / AppImage (`rea-launcher-sdk v0.12.9`, [#8](https://github.com/akitaonrails/rea-outrun-2006/issues/8)):
  `rea_gpu_env` now preserves caller-supplied `__GLX_VENDOR_LIBRARY_NAME`,
  `LIBGL_ALWAYS_SOFTWARE`, and `__VK_LAYER_NV_optimus` instead of overwriting
  them with NVIDIA PRIME render offload, so
  `__GLX_VENDOR_LIBRARY_NAME=mesa LIBGL_ALWAYS_SOFTWARE=1 ./OutRunLauncher-…-x86_64.AppImage`
  works as a fallback when an NVIDIA Linux driver renders the Wine settings
  window blank while keeping DXVK/Vulkan on the NVIDIA GPU for the game.
- Documented the Linux NVIDIA settings-window fallback and the upstream 2006 PC
  Deep Lake lower-skybox mesh defect (`OutRun2006Tweaks#153`) in `README.md`
  and `docs/RESEARCH.md` ([#8](https://github.com/akitaonrails/rea-outrun-2006/issues/8)).

## [0.5.3] - 2026-12-01

### Changed

- Updated `rea-launcher-sdk` to `v0.12.8`.

### Fixed

- `rea_dinput.dll` (`rea-launcher-sdk v0.12.8`, [#7](https://github.com/akitaonrails/rea-outrun-2006/issues/7)):
  `DirectInput8Create` now wraps into a local pointer before publishing the
  game's global `IDirectInput8A*`, eliminating a window where an unwrapped
  pointer could be observed while being released, and `Acquire` no longer
  floods `rea_wheel.log` with per-frame `Acquire: 0x1` lines when
  `--wheel-log on` is enabled.
- `OutRun2006Tweaks.ini`: explicitly forces `ControllerHotPlug = false`
  alongside `UseNewInput = false` whenever the virtual wheel layer is active,
  and removes leftover `rea_dinput.dll` / `rea_wheel.ini` from the runtime
  folder when `wheel = off`.

## [0.5.2] - 2026-11-28

### Fixed

- Made the virtual DirectInput wheel layer (`rea_dinput.dll`) opt-in by
  default (`wheel = off` instead of `auto`; [#7](https://github.com/akitaonrails/rea-outrun-2006/issues/7)),
  preventing a `0xC0000005` crash on launch for wheels that already work
  through `OutRun2006Tweaks` (such as the Logitech RS50). Players who need
  the virtual wheel layer can still enable `Auto` or `On` in **Controls →
  Steering wheel** (or `--wheel auto` / `--wheel on`).

## [0.5.1] - 2026-11-26

### Fixed

- Fixed `clippy::field_reassign_with_default` in `Settings::wheel_setup` so the
  Windows release build passes CI cleanly.

## [0.5.0] - 2026-11-26

### Added

- **Native steering wheel & Force Feedback layer (`rea_dinput.dll`, #7)**:
  wired the SDK's `rea-launcher-dinput` virtual DirectInput wheel layer
  alongside `OutRun2006Tweaks`'s `dinput8.dll` (supporting Logitech G923,
  Fanatec, Thrustmaster, and other DirectInput wheels, with shared
  `wheel.ini` calibration discovery via `rea-launcher-sdk v0.12.7`).
- Added `wheel` (`auto` / `on` / `off`), `wheel_lock` (`180°`–`900°` / `full`,
  default `270°`), and `wheel_ffb` (`0`–`100%`) options in the Controls tab,
  `launcher.cfg`, and CLI (`--wheel`, `--wheel-lock`, `--wheel-ffb`). When a
  wheel is active, `OR2006C2C.exe` imports `rea_dinput.dll` and Tweaks'
  `UseNewInput` is automatically switched to `false` while keeping all
  Tweaks graphics/widescreen/FPS/HD-pack fixes active.

## [0.4.1] - 2026-11-21

### Changed

- Replaced placeholder launcher icon with custom high-contrast 256×256 OutRun 2006 coastal sunset artwork for Windows executable and Linux AppImage shortcuts.

All notable changes to this project. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.4.0] - 2026-11-19

### Added

- Portable mode (#6): an empty `portable.txt` next to `OutRunLauncher.exe`
  keeps the settings, log, the launcher's copy of the game, the saves, the
  HD pack and the DirectX files in a `data` folder beside it, instead of
  `%LOCALAPPDATA%\OutRunLauncher` and `Saved Games\OutRun 2006`. Folders
  in `launcher.cfg` are then written relative to the launcher's folder, so
  the whole folder can move to another PC or drive letter. Without the
  file nothing changes. README → "Portable mode".

### Changed

- Updated rea-launcher-sdk to v0.11.1 (from v0.4.4). For players: a line in
  `launcher.cfg` that isn't `key = value` (a typo like
  `resolution 1920x1080`) is now reported in `--check` and the log instead of
  being dropped silently, and a `launcher.cfg` saved in a Windows code page
  stays readable. It also brings the portable-mode helper this release uses.

## [0.3.7] - 2026-11-10

### Changed

- A game folder whose `OR2006C2C.exe` the launcher doesn't know is now
  accepted when five of the game's data files match the 2006 release
  (#3, #4). DVD EXEs are copy-protected and their SHA-256 varies by region
  and pressing, so legitimate DVDs were refused as unknown editions, but
  the launcher never runs or copies the game's EXE: it plays its bundled
  OutRun2006Tweaks EXE in its own copy, so only the data has to be right.
  The window and `launcher.log` say that the EXE wasn't recognised and
  isn't used. When the data doesn't match either, the refusal now also
  names the first file that differs.

## [0.3.6] - 2026-11-09

### Added

- The Steam release's `OR2006C2C.exe` (sold 2007-2010; SHA-256
  `4876712f…`, 962,560 bytes) is now recognised (#1). It was refused as an
  unknown edition. The launcher plays its bundled OutRun2006Tweaks EXE
  instead, as for every edition; OutRun2006Tweaks supports the Steam
  release. We have no Steam copy: the digest is the one two Steam owners
  reported, and the Steam release has not been played by us.

## [0.3.5] - 2026-11-09

### Added

- The replacement `OR2006C2C.exe` from OutRun2006Tweaks 0.1 to 0.2.5
  (SHA-256 `c926e54a…`) is now recognised. A game folder patched with an
  early Tweaks release was refused as an unknown edition; the launcher
  now plays it with its own bundled Tweaks EXE, as for every edition.

## [0.3.4] - 2026-11-07

### Changed

- Updated rea-launcher-sdk to v0.4.4: the AppImage's portable Wine is now
  11.21, which fixes the startup crash on machines that cannot reserve
  ~64 GiB of address space (16 GB handhelds).
- The Windows build now ships the DirectX 9 files downloader first written
  for v0.3.3, whose release page was never published. `OR2006C2C.exe`
  needs `d3dx9_29.dll`, which Windows 10 and 11 do not include; the Play
  tab's Download button (and `--download-directx`) fetches it from
  Microsoft.

## [0.3.3] - 2026-11-06

### Added

- **Microsoft DirectX 9 files (`d3dx9_29.dll`) download and missing-DLL
  indicator on Windows:** `OR2006C2C.exe` imports `d3dx9_29.dll`, which
  clean Windows 10 and 11 installations do not include out of the box (and
  Microsoft's DirectX End-User Runtime licence does not allow bundling the
  unpacked DLLs inside our release zip). On Windows the settings window now
  checks whether `d3dx9_29.dll` is present in `SysWOW64`/`System32`, the
  game folder or the launcher's downloaded copy, shows a warning in the
  status bar and on the Play tab when it is missing, and offers a one-click
  **Download** button (and `--download-directx`) that fetches Microsoft's
  pinned June 2010 DirectX redistributable and extracts the 32-bit DirectX 9
  DLLs in pure Rust into `%LOCALAPPDATA%\OutRunLauncher\directx` — no
  `DXSETUP.exe`, no administrator prompt, and nothing written to `System32`.
- If the game exits with a Windows NTSTATUS / loader failure code such as
  `0xC0000135` (`STATUS_DLL_NOT_FOUND`), the launcher now reports a clear
  dialog explaining which component is missing and how to download it.

## [0.3.2] - 2026-11-05

To avoid antivirus false positives.

### Changed

- `OutRunLauncher.exe` now says what it is: its name, version, publisher
  and icon show in Explorer's Properties and in Task Manager. A program
  with none of these is one of the things antivirus programs distrust, so
  they are less likely to flag the launcher.
- Updated rea-launcher-sdk to v0.4.3.

## [0.3.1] - 2026-11-03

From a test of the Windows build on Windows 10 (rea-launcher-sdk#1).

### Fixed

- `--check` while the launcher window is open no longer runs beside it:
  it says the window is open and exits with code 5, like
  `--download-hd-pack`. While the game runs it says so and exits 5 too.
- "Test rumble" with no pad no longer talks about Wine on Windows; it
  says the test needs an Xbox-style (XInput) pad.

### Changed

- The README says what to do when Windows SmartScreen stops the
  launcher ("Windows protected your PC": More info, then Run anyway), and
  lists every registry entry the launcher writes, with how to remove them.
- Updated rea-launcher-sdk to v0.4.2. A bad option still prints what it
  takes and exits with code 2, now through the SDK's shared rule.

## [0.3.0] - 2026-11-03

### Fixed

- Under Linux (or-play, the AppImage) and Proton, an error while starting
  the game, like a wrong game folder or an EXE the launcher doesn't know,
  now shows a message. Before, it went only to the log, and it looked as
  if the game never started.
- If the launcher was closed while the game kept running, the next start
  copied files under the running game and started a second one. It now
  says the game is already running.
- On a new Wine prefix the settings window opens on the first start, not
  only on the second.
- A greyed-out setting says why once, under the setting, and its own
  description stays visible. It used to show the reason twice and hide the
  description.
- A second start finds only this launcher's window. A folder window named
  "OutRun 2006" could be taken for it.

### Changed

- A start refused because the launcher or the game is already running
  exits with code 5 (it was 0, or 3 with `--settings`). or-play says
  "nothing started".
- The bug report form asks what worked (settings window, game, pad, sound,
  quitting).
- Updated rea-launcher-sdk to v0.4.1.

## [0.2.1] - 2026-11-02

### Fixed

- The --help golden snapshot no longer contains the version, which made
  the v0.2.0 release build fail; v0.2.0 was tagged but never published,
  so this release carries everything listed under 0.2.0.

## [0.2.0] - 2026-11-02

### Added

- One launcher at a time. Starting it again while it is open brings its
  window forward; while the game runs it says so ("OutRun 2006 or its
  launcher is already running…") instead of starting a second game from the same
  copy. `--check` still runs alongside; `or-play --settings` exits with 3
  (nothing started).
- One option table (`config::OPTIONS`) declares every setting once: its
  `launcher.cfg` key, flag, values, label and description. `--help`, the
  commented `launcher.cfg` written on first run, the file and flag parsing
  and the window's labels and notes all come from it, and a test fails
  when the window and the command line differ.
- `--look original|coast_to_coast|steam_deck` (and `look =` in
  `launcher.cfg`) sets every value of a look at once; settings given on
  their own win over it.
- `--scaler` for one run (Linux): `or-play --play --scaler fsr` passes it
  to gamescope and to the launcher.
- An "Exclusive fullscreen" switch in the Picture tab (it was a
  `launcher.cfg` setting only).
- `--check` also checks the bundled `tweaks`, `vc`, `soundtrack` and (under
  Wine) `linux/d3d9.dll` files, that the runtime folder is writable and
  apart from the game, and lists `launcher.cfg` warnings; the report goes
  to `launcher.log` and the terminal (a dialog only when started without
  one). Exit code 1 when something would stop the game.
- `--help` and error messages print to the terminal the launcher was
  started from.
- The settings window runs headless in tests on any host
  (`egui_kittest`): every tab, label, description, disabled reason and
  Play are tested, with hostile paths (`José/Jogos d'Ação`).
- Golden snapshots (`crates/or-launcher/tests/snapshots/`): `--help`, the
  `launcher.cfg` template, and what each look and three option
  combinations write (both INI files, environment, winebus values,
  runtime components, gamescope filter), on Windows and Wine.
- End-to-end option tests: every option's flag and `launcher.cfg` key
  reach the same setting and the INI key, environment or gamescope filter
  it changes (`plan::plan`, what a launch writes); `--help`, every bad
  value's message, a `launcher.cfg` written by v0.1.0, and runtime and
  saves folders with spaces, apostrophes and accents.

- `docs/RESEARCH.md` (the community projects this launcher builds on and
  why), `docs/CONTRIBUTIONS.md` (the Wine d-pad finding drafted for
  PCGamingWiki and OutRun2006Tweaks), a bug report form asking for
  `launcher.log` and the EXE's SHA-256, a README uninstall section and a
  Contributing section (game issues here, shared code at rea-launcher-sdk).
- DXVK and the VC++ redistributable are mirrored in this repository's
  `thirdparty` release (`packaging/dxvk.txt`, `packaging/vcredist.txt`,
  `mirror` workflow) as
  fallbacks for the package build.
- The owner's decision of 2026-11-02 approving OutRun2006Tweaks'
  DRM-free replacement EXE is recorded in `AGENTS.md` and
  `THIRD_PARTY.md`.

### Changed

- Built on rea-launcher-sdk v0.3.3.
- The issue forms are the rea launchers' shared pair: a bug report and an
  unknown-edition form (with OutRun's questions about repacks and
  `play.log`). An unknown `OR2006C2C.exe` links to the unknown-edition
  form, and `--check` links to the bug report when something is wrong.
- A weekly `sdk-update` workflow opens a pull request when
  rea-launcher-sdk has a new tag, with its Migration items listed.
- Updated rea-launcher-sdk to v0.3.2: files that already hold the
  right bytes are no longer rewritten each start, and `--flag=value` works
  again.
- Updated rea-launcher-sdk to v0.3.0. Screen readers now name the folder
  fields by their heading ("Game folder", "Saves", "Pack folder") and read
  the hint as their description.
- DXVK's `d3d9.dll` in the runtime is recorded in the SDK's component
  ledger (`.or-components`) instead of the `.or-dxvk` marker, which an
  existing runtime has converted on its next run. On Windows it is still
  taken out without bringing back a repack's SpecialK `d3d9.dll`; a
  `d3d9.dll` that isn't the launcher's is now left alone.
- `or-play --play --resolution 1280x720` sizes gamescope for that run, as
  `--scaler` already chose its filter (the SDK's one-run helper flags
  replace or-play's own `--scaler` hook); `resolution = off` runs
  gamescope at the game's 640×480, as the launcher reads it.
- The DXVK and VC++ pins are one file each (`packaging/dxvk.txt`,
  `packaging/vcredist.txt`) like the others; the SDK's `mirror` workflow
  reads them there, so `packaging/mirrored.txt` is gone.
- The frame rate, draw distance, anisotropy and deadzone rows are the
  SDK's option rows (Range steps as chips); they look and behave as
  before. The window's tests use the SDK's `harness_sized`.
- Old spellings (`fps_limit = unlimited`, `anisotropy = off`,
  `reflections = 128`) and the removed `character_select` and `hot_plug`
  are read by the SDK's option table (value aliases, removed keys) instead
  of the launcher's own code. Saving from the window comments out a
  removed key, and `--character-select`/`--hot-plug` are now taken and
  ignored like the file's keys (they were refused). `--help` shows
  `--fps-limit <10-240|unlimited>` and `launcher.cfg` "Values: 10 to 240
  or unlimited (0)" (it said 0 to 240, though 1 to 9 were refused).
- Updated rea-launcher-sdk to v0.2.0. The settings window's look cards,
  selection colour and widget sizes now come from the SDK (`Metrics`),
  with OutRun's values; the look cards gain a focus ring and report their
  name, state and note to screen readers. `or-play`'s tests load it with
  the SDK's `REA_FUNCTIONS_ONLY`/`REA_PLAY_HERE` convention
  (`OR_PLAY_FUNCTIONS_ONLY` is gone). CI also runs the Windows-target
  tests under Wine.
- The HD texture pack download runs on the SDK's download module, WinHTTP
  client and download row (same folder, pin, file names and `.complete`
  marker, so a pack downloaded or half-downloaded by an earlier version is
  found and resumed). The HD Pack tab's row says how far it got; **Download**
  resumes an interrupted download (the button was called "Resume download")
  and a failure stays on screen until the next try. The completion marker
  is now written before the folder is moved into place.
- Settings window accessibility: control borders reach 3:1 contrast
  (`line` `#3d3430` → `#6d6663`); the caption on the photo is 13 pt on a
  solid plate instead of 11 pt straight on the picture; the Picture tab is
  grouped (Screen, Detail, Effects, Linux); Remove asks for a second press
  before deleting the 3.2 GB pack; folder errors say what to choose
  instead. A test keeps the palette and text sizes within the SDK's
  checks.
- Every row in the window shows a one-line note of what it changes (before,
  some help was only on mouse hover, out of reach of a pad). Controls that
  can't be used now are shown greyed out with the reason instead of being
  hidden (impulse triggers under Wine or with rumble off, shuffle without
  the CD switcher, rumble strength with rumble off, the HD pack switch
  without a pack). Vsync is a switch; rumble strength has its own row.
- A value saved in `launcher.cfg` or given as a flag that the window
  doesn't offer (e.g. `fps_limit = 75`, `anisotropy = 2`, `1600x900`) is
  shown as an extra choice instead of no choice being lit.
- `launcher.cfg` messages: on/off settings now say "needs on or off"
  (`true`/`false` are still read), and a bad resolution says "needs
  WIDTHxHEIGHT, original or off". A new `launcher.cfg` is written from the
  option table, with the default of every setting in its `#key =` line.
- An unknown `OR2006C2C.exe` message links to the bug report form, and the
  window offers a "Report this version" button; the log records the EXE's
  SHA-256 on every start. The game EXE is found in any spelling.
- `--no-window` uses the HD pack downloaded earlier when `hd_textures` is
  on without a folder, as the window does.

- Built on the shared [rea-launcher-sdk](https://github.com/akitaonrails/rea-launcher-sdk)
  v0.1.0: the runtime copy, saves mirror, INI and `launcher.cfg` editing,
  Win32 helpers, the settings window's kit, `or-play`'s session and
  gamescope handling (`sdk/rea-play.sh`, shipped beside `or-play`), the
  AppImage builder and CI now come from it. Settings, files, commands and
  variables stay the same. Differences a player may notice:
  - a save the game deleted stays deleted instead of coming back one
    launch later;
  - `launcher.cfg`: an unknown setting is reported in `launcher.log`, and
    a value set for the first time fills its commented `#key =` line
    instead of being appended at the end;
  - `launcher.log` starts afresh past 1 MiB;
  - the settings window shows a focus ring for keyboard and pad, and the
    d-pad's left/right step the focused row of choices;
  - `or-play` keeps the settings window's errors in
    `~/.config/or-launcher/settings.log` and also accepts `settings`,
    `play`, `--stop`, `--status` and `--help`.

### Fixed

- A game whose `outrun2006.ini` names a display adapter that isn't
  attached (`DX/ADAPTER = 1` from a two-screen PC, or under or-play,
  where DXVK shows one GPU) stopped with "Direct3D can't be set up". The
  launcher now uses adapter 0 for that start and logs a warning; the
  player's value comes back once that adapter is attached again (recorded
  in the runtime's `.or-game-ini-owned`). A valid adapter is left alone.
- `or-play` sizes gamescope from the look when no resolution is set
  (`look =` in `launcher.cfg`, or `--play --look …` for one run): Steam
  Deck 1280×800, Coast to Coast the screen, Original 640×480. Nothing set
  (a first `--play --game`) or an unreadable resolution is the game's
  640×480, as the launcher draws it; it was 1920×1080 around a smaller
  race.
- Under Wine the game now loads the bundled VC++ runtime (`msvcp140`,
  `vcruntime140`, `vcomp140`) as well as Tweaks' `dinput8` and DXVK's
  `d3d9` from its copy whatever started the launcher: the launcher writes
  Wine's per-program overrides for `OR2006C2C.exe`
  (`HKCU\Software\Wine\AppDefaults\OR2006C2C.exe\DllOverrides`, only
  where no value exists; SDK v0.3.3). Wine ignores the
  `WINEDLLOVERRIDES` the launcher passes to the game, so until now it used
  its own VC++ runtime. The launch plan and snapshots list them.
- A `look =` line in `launcher.cfg` now shows in the settings window: it
  opened on Custom at 640×480 although the game played the look's values,
  and pressing Play saved 640×480 over them (seen with the real game,
  2026-11-02).
- `OutRunLauncher --linux` with nothing else opens the settings window
  again, as in 0.1.0 (with the Linux scaler), instead of starting the
  game. The window opens when no option is given; `--no-window`,
  `--check` and `--download-hd-pack` still skip it.
- `--download-hd-pack` while another launcher is open no longer exits 0
  without downloading anything. With the settings window open it says to
  use the HD Pack tab; while the game runs it says so; either way it exits
  with 5.
- Errors that stop the launcher (game folder not found, an unknown
  `OR2006C2C.exe`, a failed install) show a dialog under Wine and Proton
  again, and are printed to `play.log` too. Since the console output
  change they only reached the log there. `--no-window` runs print them
  without a dialog.
- A runtime folder without its own `outrun2006.ini` gets one again: when
  the game folder's copy already held the launcher's settings, the file
  was never written to the runtime.
- `THIRD_PARTY.md` lists every image in the window, the package and the
  README (the icon, the screenshots and the showcase video were missing);
  the origin of the generated hero art and icon is marked as to be
  confirmed.
- `outrun2006.ini` is no longer rewritten whole on every start: the
  launcher sets only the resolution, anti-aliasing and windowed keys and
  keeps the language, adapter and fog. A new runtime folder starts from
  the game folder's copy. Version 0.1.0 reset the language to English
  (`LANGUAGE = 0`) on every start, so a runtime copy it wrote takes the
  language, adapter and fog from the game folder's copy once, on the
  first start after the update (`.or-game-ini` in the runtime records
  it). A language picked in the game after that stays.
- Saves: the runtime copy records each save file as of the last copy
  (`.or-saves`). At start, a save changed in the saves folder since then
  (a restored backup, saves from another PC) goes into the game; otherwise
  a save the game wrote but never copied back (the session ended before
  the write-back) goes to the saves folder instead of being overwritten.
  Without a record the saves folder wins, as before.
- Settings window under Wine: created at its final size on large screens
  instead of resized after creation, which XWayland with fractional
  scaling can lose (the window stayed small or clipped). Wine's own DPI
  setting (e.g. 144 or 192) is taken into account, so the window is not
  enlarged twice.
- `or-play stop` ends the game's session (and Wine in our prefix) instead
  of or-play's own shell; the lock holds the session's pid and start time,
  so a stale lock or a reused pid is never signalled and another
  OR2006C2C.exe no longer blocks a launch.
- `or-play`'s generated script takes the launcher path as an argument
  instead of pasting it into its source (a path with a quote broke it).
- A failure to write Wine's controller settings (winebus) is logged
  instead of ignored.
- Wine DLL overrides: the player's own `WINEDLLOVERRIDES` rules for the
  DLLs the game needs (`dinput8`, `d3d9`, `mscoree`, `mshtml`) are
  dropped instead of competing with ours; their other rules are kept.
  Wine is also recognised from `WINEPREFIX`, `WINELOADER` or
  `STEAM_COMPAT_DATA_PATH` when a Wine build hides `wine_get_version`.
- `OutRun2006Tweaks.ini`: lines starting with `;` are comments too, and
  keys match without regard to case, so a key typed in another case is
  replaced in place instead of added a second time. Files written by
  earlier versions come out the same.
- The runtime folder is refused inside the game folder (or around it) also
  when it doesn't exist yet, is a relative path, or is reached through a
  link.
- `launcher.cfg` and the runtime copy's manifest are written to a
  temporary file and renamed over the old one, so an interrupted write
  can't leave them half-written.
- An unreadable `launcher.cfg` (no permission) stops the launcher with a
  message instead of being taken for a first run and written over; a file
  saved as ANSI is read (non-UTF-8 characters replaced) instead of being
  ignored.
- The runtime-folder overlap check also works on drives Windows can't
  canonicalize (some RAM disks, `subst` drives, network shares): those
  paths are compared as text.
- Saving settings on Windows retries for half a second when an antivirus
  or OneDrive briefly holds `launcher.cfg`.
- `or-play` interrupted (Ctrl+C, or its terminal closed) also stops Wine
  in our prefix and waits for the game's session to end; a game started
  by or-play 0.1.0 (pid-only lock) still counts as running.
- Wine DLL overrides: a player's rule spelled with `.dll` (`D3D9.DLL=b`)
  is recognised as a rule for that DLL too. The README says the
  launcher's rules replace the player's own for its DLLs (a `d3d9` rule
  to leave DXVK is not applied).

### Changed

- `or-play` gives gamescope the race size as its output size too
  (`-W/-H`), and keeps SDL reading pads in the background
  (`SDL_*_ALLOW_BACKGROUND_EVENTS=1` unless already set).
- The settings window opens on the recommended look only when there is no
  `launcher.cfg` yet (or it is empty), as in the sibling launchers; a
  saved file that matches the template word for word is kept as the
  player's.
- AppImage: built with a pinned, dated AppImage runtime (`20251108`,
  SHA-256 checked) instead of whatever appimagetool downloads, and carries
  the README, licences, third-party list and Linux guide under
  `usr/share/doc/or`.
- Releases carry a `SHA256SUMS` file and take their notes from the
  version's CHANGELOG section (`packaging/release-notes.sh`); CI builds
  with `--locked`, fails when an artifact is missing, and checks the
  shell scripts' syntax.

## [0.1.0] - 2026-11-02

The first release: a launcher that plays your own copy of OutRun 2006:
Coast 2 Coast on Windows 10/11 and on Linux (Proton, Wine, AppImage).

### Added

- Settings window (Play, Picture, HD Pack, Controls, Extras) with the
  Coast to Coast, Original 2006 and Steam Deck looks, usable with a
  gamepad, and the same settings in a commented `launcher.cfg` and on the
  command line.
- A private runtime copy of the game, synced from the player's folder,
  which is never changed; saves kept in a folder of the player's choice.
- OutRun2006Tweaks (CI build `08e5efb4`) bundled from a release of this
  repository, its replacement EXE and `dinput8.dll` installed into the
  runtime copy, `OutRun2006Tweaks.ini` and `outrun2006.ini` written from
  the settings on every start; keys the in-game overlay changed are reset.
- The x86 Visual C++ runtime deployed app-local; DXVK and the DLL overrides
  under Wine and Proton; XInput as the input API under Wine and Proton.
- The "Rush a Difficulty" fix (Tweaks' xdelta patch applied to the runtime
  copy), reversible.
- HD Pack tab: downloads the community HD texture pack on request (resume,
  SHA-256 check, free-space check, progress), unpacks it and points the
  game at it in place; `--download-hd-pack` does the same without the
  window.
- `linux/or-play`: the settings window, then the game in gamescope at the
  chosen size and scaler, on the best GPU.
- Linux AppImage with a portable Wine 11.20.
- Packaging from pinned, checksummed downloads; CI that tests, lints,
  builds and publishes the Windows zip and the AppImage; a weekly workflow
  proposing newer OutRun2006Tweaks builds.

[Unreleased]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.8.0...HEAD
[0.8.0]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.7.1...v0.8.0
[0.7.1]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.6.2...v0.7.0
[0.6.2]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.6.1...v0.6.2
[0.6.1]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.5.7...v0.6.0
[0.5.7]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.5.6...v0.5.7
[0.5.6]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.5.5...v0.5.6
[0.5.5]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.5.4...v0.5.5
[0.5.4]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.5.3...v0.5.4
[0.5.3]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.5.2...v0.5.3
[0.4.1]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.3.7...v0.4.0
[0.3.7]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.3.6...v0.3.7
[0.3.6]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.3.5...v0.3.6
[0.3.5]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.3.4...v0.3.5
[0.3.4]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/akitaonrails/rea-outrun-2006/compare/v0.2.1...v0.3.0
[0.1.0]: https://github.com/akitaonrails/rea-outrun-2006/releases/tag/v0.1.0
