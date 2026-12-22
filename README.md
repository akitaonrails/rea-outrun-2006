# OutRun 2006: Coast 2 Coast Launcher

Play **your own copy** of the 2006 PC game OutRun 2006: Coast 2 Coast on
Windows 10/11, the Steam Deck and Linux (Proton, your own Wine, or the
AppImage, which brings its own Wine). Point the launcher at your installed
game, pick a look and press **Play**. Everything the game needs is bundled
and set up for you: no mods, patchers, winetricks, DLL overrides,
compatibility modes or registry edits by hand. Your game folder is only
read, never changed; the launcher plays from its own private copy.

This project contains no game files: you need your own copy of the game.

> **Status.** Played end to end on Linux (Wine 11, DXVK, gamescope, an
> Xbox-style pad). Native Windows 10/11, the Steam Deck and Proton without
> `or-play` haven't been play-tested yet. Reports are very welcome at
> <https://github.com/akitaonrails/rea-outrun-2006/issues>.

[![A race in 4K with the launcher: a silver convertible at 255 km/h on the first stage, widescreen HUD](https://new-uploads-akitaonrails.s3.us-east-2.amazonaws.com/2026/11/02/outrun-2006/showcase-poster.jpg)](https://new-uploads-akitaonrails.s3.us-east-2.amazonaws.com/2026/11/02/outrun-2006/showcase-h264.mp4)

*The settings window, then the game in 4K with the HD texture pack, played
on Linux. Click to watch (2:43, with sound).*

## Problems this launcher solves

| Problem | What the launcher does |
| --- | --- |
| The 2006 EXE is wrapped in disc DRM that fails on modern Windows and breaks mod loaders. | Uses the DRM-free replacement EXE from [OutRun2006Tweaks](https://github.com/emoose/OutRun2006Tweaks), the community mod that fixes the PC release, and installs the mod itself. |
| Tweaks' tagged releases are years old; current builds only exist as download links that expire after 90 days. | Ships a pinned, play-tested Tweaks build kept in this project's releases. |
| The mod needs a recent 32-bit Visual C++ runtime that most PCs don't have. | Puts the three runtime files next to the game. No installer runs. |
| On Linux: DXVK, DLL overrides, winetricks, and repacks that ship a SpecialK `d3d9.dll` which takes over Direct3D. | Sets up DXVK and the DLL overrides itself and keeps stray `d3d9` files out of its copy. A fresh Wine prefix is enough. |
| Settings live in two INI files with dozens of keys, and the in-game overlay can quietly override them. | One settings window (and one commented `launcher.cfg`). Both INI files are written from it on every start; overlay changes to the keys it manages are reset. |
| Modern pads: shared trigger axes and phantom inputs; under Wine, a d-pad that doesn't move the menus. | Turns on Tweaks' new input system (full trigger range, rumble, impulse triggers) and picks the input method that works on your system. |
| Wine picking a portrait monitor or switching your desktop's video mode. | On Linux, runs the game inside [gamescope](https://github.com/ValveSoftware/gamescope) at the size you chose, scaled to your screen. |
| The PC release's "Rush a Difficulty" is missing its first two seconds. | Applies Tweaks' official patch to the launcher's copy of your song. No music is distributed. |
| The community HD texture pack is a 3.2 GB manual download with no licence. | Downloads it when you ask, checks it, unpacks it and switches it on; the game reads it where it is. |
| The pack lives on one GitHub release; the day it goes, so does the pack. | **From other players**: the same verified pack over BitTorrent, from players who already have it. |
| Patching the game folder risks the copy you own. | Your folder is only read; the launcher works on its own private copy. |

## Screenshots

| Play | Picture | HD Pack |
| --- | --- | --- |
| ![The Play tab: the game folder, the Get the game from links (PCGamingWiki and GOG Dreamlist), the four looks and the Play button](docs/images/launcher-play.jpg) | ![The Picture tab: resolution, frame rate, vsync, draw distance, reflections, anisotropy, anti-aliasing and effects](docs/images/launcher-picture.jpg) | ![The HD Pack tab: Download beside From other players, the Share with other players toggle, and the folder for a copy you already have](docs/images/launcher-hdpack.jpg) |

| Controls | Extras |
| --- | --- |
| ![The Controls tab: deadzone, rumble and strength, the rumble test, the input API and manual gearbox](docs/images/launcher-controls.jpg) | ![The Extras tab: CD switcher, shuffle, boot logos, free drive, horn, roadside animations, OutRun miles, soundtrack fix](docs/images/launcher-extras.jpg) |

Rendered from the launcher's own window code, headless (`cargo run -p
or-shots --features shots`), so they follow the window.

## What you need

**OutRun 2006: Coast 2 Coast for Windows PC**, installed: the folder with
`OR2006C2C.exe`. The game is not sold any more — delisted from Steam in
2010 and never on GOG — so the window's **Get the game from** links (also
`OutRunLauncher.exe --get-game`) point at
[PCGamingWiki](https://pcgamingwiki.com/wiki/OutRun_2006:_Coast_2_Coast),
which says where it went and what it needs, and the
[GOG Dreamlist](https://www.gog.com/dreamlist/game/outrun-2006-coast-2-coast),
where a vote tells the rights holder there is demand. The launcher
recognises the original 2006 `OR2006C2C.exe`,
the Steam release's (sold 2007-2010) and a folder already patched with
OutRun2006Tweaks' replacement EXE. It always plays the Tweaks EXE in its
own copy of the game, never yours. We have no Steam copy ourselves: the
Steam EXE is recognised from the code two Steam owners reported.

DVD EXEs are copy-protected and differ between regions and pressings, and
yours is never run or copied anyway. So when the launcher doesn't know
your `OR2006C2C.exe`, it checks the game's own files instead: when a few
key data files match the 2006 release, it plays, and the window and
`launcher.log` say that your EXE wasn't recognised but isn't used.

If neither your EXE nor the game files match, the launcher says so, shows
the EXE's SHA-256 and which file differs, and doesn't start. Report that
message (never the EXE itself) with the
[unknown edition form](https://github.com/akitaonrails/rea-outrun-2006/issues/new?template=unknown-edition.yml).

## Download and install

Download from the [latest release](https://github.com/akitaonrails/rea-outrun-2006/releases/latest):

> **Windows may warn about an unknown app** (SmartScreen) on the first
> start: the launcher is not signed. It talks to the network only when
> you press a download button — and, if you turn on **Share the HD
> pack**, to other players running this launcher, to send them the pack
> you installed. Nothing else connects anywhere.
`OutRunLauncher-<version>.zip` for Windows, Steam and your own Wine, or
`OutRunLauncher-<version>-x86_64.AppImage` for Linux.

### Windows

1. Unpack the zip anywhere.
2. Keep its folders (`tweaks`, `vc`, `linux`, `soundtrack`) next to
   `OutRunLauncher.exe`.
3. Run `OutRunLauncher.exe`. The launcher is not signed, so on the first
   start from a downloaded zip Windows may say "Windows protected your
   PC": choose **More info**, then **Run anyway**.

### Steam Deck

In Desktop Mode, either run the AppImage, or unpack the zip and add
`OutRunLauncher.exe` to Steam (*Add a Non-Steam Game*), then force a Proton
version in its Properties → Compatibility. The window recommends the
**Steam Deck** look, and in Game Mode the game runs in Steam's own
gamescope. Game Mode hasn't been tested yet.

### Linux: AppImage

1. `chmod +x OutRunLauncher-<version>-x86_64.AppImage` and run it.
2. It brings its own Wine and keeps its Wine prefix in
   `~/.local/share/or-launcher/prefix`.

Install [gamescope](https://github.com/ValveSoftware/gamescope) for the
best result; without it the game runs in a normal window. Your Linux files
are drive `Z:` in the window.

### Linux: Steam (Proton)

Add `OutRunLauncher.exe` from the unpacked zip as a non-Steam game and
force a Proton version in its compatibility settings. The launcher notices
Proton and sets up DXVK and the DLL overrides itself.

### Linux: your own Wine

Run `linux/or-play` from the unpacked zip: the settings window, then the
game in gamescope. It needs `wine` (and ideally `gamescope`).

```sh
or-play          # the settings window, then the game
or-play --play   # the game with the saved settings, no window
or-play stop     # end the game
or-play status   # running or idle
```

[linux/README.md](linux/README.md) has its options (another prefix, a
wrapper such as a distrobox).

## First run

1. Press **Browse…** and choose the folder with your `OR2006C2C.exe`.
   Under Wine your Linux files are drive `Z:`, e.g.
   `Z:\home\you\Games\OutRun 2006`.
2. Pick a look. **Coast to Coast** is recommended (**Steam Deck** on a
   Deck-sized screen).
3. Press **Play** (or Enter, or Start on a pad).

The first start copies the game into the launcher's own folder (about
1 GB, once); later starts only copy what changed. The HD texture pack is
optional: nothing is downloaded unless you press **Download** in the HD
Pack tab.

## What the launcher can get for you

Three things go into a complete install, and the launcher offers each one
where it is missing:

| | Where it comes from |
| --- | --- |
| **The game** | The **Get the game from** links on the Play tab (and `OutRunLauncher.exe --get-game`): the publisher's stores, or the pages that say where the game went when it was delisted — PCGamingWiki and the GOG Dreamlist. The launcher keeps that short, checked list so a search for "OutRun 2006 PC download" doesn't have to be the answer. |
| **The OutRun2006Tweaks files** | Already inside the download: the replacement EXE, `dinput8.dll` and their notes ship in the `tweaks` folder, so there is nothing to fetch on a normal install. |
| **The HD texture pack** | HD Pack tab: **Download** (from the pack's own GitHub release, 326 MB), or **From other players** over BitTorrent. |

![The HD Pack tab: Download beside From other players, and the Share with other players toggle](docs/images/launcher-hdpack.jpg)

## Sharing what you have

Once the game, the Tweaks files or the pack are on your PC, the launcher
can share them with other players — the sites that hosted them are one
downtime away from being gone. Turn on **Share with other players** (HD
Pack tab, `seed = on` in `launcher.cfg`, or `--seed on`): while the
window is open or the game is running, whatever you have is offered over
BitTorrent, and it stops when the launcher does.

Only what the launcher can vouch for is shared: a game copy whose build
it recognises, the `tweaks` files the package shipped, and a pack whose
download it completed. Players find each other through the public
trackers listed in the torrent files and through DHT, so no server of
ours is involved, and the launcher asks your router to open one port
(42600) so players behind home networks can reach you. **Cancel** on a
download keeps what arrived; the next one resumes.

The torrent files themselves carry only file names, sizes and piece
hashes — no game data. The details, the infohashes and how to seed from a
machine that stays on (`rea-seed.exe`) are in [docs/SWARM.md](docs/SWARM.md).

## The settings window

**Play**: the folder with your game, the four looks, and your saves
folder. No game yet? The tab shows **Get the game from** links to the
pages that know where this delisted game went (`--get-game` prints
them) — the launcher's own checked list, so a search for "OutRun 2006
PC download" doesn't have to be the answer.

| Look | Resolution | Frame rate | What else | When to pick it |
| --- | --- | --- | --- | --- |
| **Original 2006** | 640×480 | 60 | the game's own picture | to play the game as it shipped |
| **Coast to Coast** (recommended) | your screen's | 60 | longer draw distance, sharp reflections, 16× anisotropic filtering, the console versions' sky glow, the hi-def characters, the CD switcher, no boot logos, free drive | the first run picks it on most screens |
| **Steam Deck** | 1280×800 | 60 | lighter reflections, easy on the battery | picked on a Deck-sized screen |
| **Custom** | — | — | any change in the other tabs | when you change something yourself |

**Picture**: the screen (resolution as a borderless window, exclusive
fullscreen, frame rate, vsync), the detail (draw distance, car
reflections, anisotropic filtering, anti-aliasing) and effects (sky glow,
Xbox brightness, hi-def characters). On Linux, how gamescope enlarges the
picture: Smooth, Sharp, Even pixels or FSR.

**HD Pack**: the community HD texture pack redraws the menus, HUD, sprites
and button prompts (Envido32's compilation of the Sonic-TV OR2006Sprites
project). **Download** fetches it from the pack's own GitHub release
(326 MB) with progress, speed and time left; **Cancel** stops it, and
**Download** later carries on from where it stopped. Beside it,
**From other players** gets the same verified pack over BitTorrent from
players who already have it — including this launcher's own players —
for the day the site is gone. **Share with other players** sends what you have — the game, the Tweaks
files and the pack — to other players while the window is open or the
game runs, and stops with it.
The launcher checks the download and the free space, unpacks it (3.2 GB)
and switches it on; **Remove** deletes it. Or choose a copy you already
unzipped. Details: [docs/HD_TEXTURES.md](docs/HD_TEXTURES.md).

**Controls**: the steering deadzone, rumble (off, on, motors swapped, or
merged) with its strength and a **Test rumble** button for Xbox-style
pads, impulse triggers for Xbox One/Series pads (Windows only), the input
API (only for a pad that isn't seen), the manual gearbox, and the steering
wheel layer (off by default; see **Steering wheels** under Troubleshooting).

**Extras**: the CD switcher (change the music during a race: Back or X
for the next track, Z for the previous one) with optional shuffle,
skipping the boot logos, free drive (no countdown), the horn any time,
roadside animations from any game mode, OutRun miles on the menu, and the
"Rush a Difficulty" fix. Online play goes to the community server
(clarissa.port0.org); pick a user name and password in the game's
multiplayer menu.

The window works with a pad or the keyboard alone: the d-pad or arrows
move, A or Enter press, LB/RB or Ctrl+Tab change tabs, Start plays. Every
row says in one line what it changes, and a control you can't use right
now (impulse triggers under Wine, shuffle without the CD switcher) is
greyed out with the reason under it.

## Options

Every option has the same name in the window, in `launcher.cfg` (with
underscores) and on the command line (with hyphens). **Where things live**
says where `launcher.cfg` is; the first run writes it with every option
commented. Settings are saved when you press **Play**.

| `launcher.cfg` / flag | In the window | Values | Unset | What it changes |
| --- | --- | --- | --- | --- |
| `game` / `--game` | Play: Game folder | a folder | the launcher's own folder, if the game is there | The folder with your `OR2006C2C.exe`. Only read, never changed. |
| `look` / `--look` | Play: the look cards | `original`, `coast_to_coast`, `steam_deck` | Coast to Coast | Every picture, control and extra setting at once; settings given on their own win over it. |
| `saves` / `--saves` | Play: Saves | a folder | `Saved Games\OutRun 2006` | Where your saves are kept: copied into the game before it starts and back when it ends. |
| `runtime` / `--runtime` | — (file and flag only) | a folder | `%LOCALAPPDATA%\OutRunLauncher\OutRun2006` | Where the launcher keeps its private copy of the game. |
| `resolution` / `--resolution` | Picture: Resolution | `WIDTHxHEIGHT`, `original` or `off` | the game's 640×480 | The size the game draws at, as a borderless window. |
| `fullscreen` / `--fullscreen` | Picture: Exclusive fullscreen | `on`, `off` | `off` | Takes over the screen instead of a borderless window. Holds the frame rate at 60. |
| `fps_limit` / `--fps-limit` | Picture: Frame rate | 10 to 240, or `unlimited` (0) | 60 | Frames per second. Above 60 the picture is interpolated between the game's 60 ticks a second (experimental). |
| `vsync` / `--vsync` | Picture: Vsync | `on`, `off` | `on` | Waits for the screen's refresh: no tearing, a little more delay. |
| `draw_distance` / `--draw-distance` | Picture: Draw distance | 0 to 8 | 4 | How much further down the road the scenery is drawn (0 is the game's own). |
| `reflections` / `--reflections` | Picture: Reflections | `original` (128), `512`, `1024`, `2048` | 2048 | How sharp the reflections on the car are. |
| `anisotropy` / `--anisotropy` | Picture: Anisotropy | 0 to 16 | 16 | Keeps the road's texture sharp into the distance (0 is the game's own). |
| `antialiasing` / `--antialiasing` | Picture: Anti-aliasing | `0`, `2` (the game's 4× MSAA) | 0 | Smooths jagged edges; on NVIDIA under Windows, trackside cloth and barriers too. |
| `sky_glow` / `--sky-glow` | Picture: Sky glow | `on`, `off` | `on` | The console versions' glowing sky. |
| `xbox_brightness` / `--xbox-brightness` | Picture: Xbox brightness | `on`, `off` | `off` | The brighter picture of the Xbox release. |
| `hd_characters` / `--hd-characters` | Picture: Hi-def characters | `on`, `off` | `on` | The detailed driver and passenger models the PC release shipped but never used. |
| `scaler` / `--scaler` | Picture: Scaler (Linux only) | `nearest` (Sharp), `pixel` (Even pixels), `fsr`, `linear` (Smooth) | `linear` | How gamescope enlarges the picture to your screen. |
| `hd_textures` / `--hd-textures` | HD Pack: Use the HD texture pack | `on`, `off` | `off` | The community's sharper menus, HUD, sprites and button prompts. |
| `hd_textures_folder` / `--hd-textures-folder` | HD Pack: Pack folder | a folder | the downloaded pack, or `textures-pack` next to the launcher | Where the HD pack was unzipped. |
| `deadzone` / `--deadzone` | Controls: Deadzone | 0 to 50 | 20 | How far the stick moves before the car steers, in percent. |
| `vibration` / `--vibration` | Controls: Rumble | `off`, `on`, `swapped`, `merged` | `on` | The pad shakes on shifts, drifts and crashes; swapped trades the motors, merged drives both together. |
| `vibration_strength` / `--vibration-strength` | Controls: Strength | 0 to 10 | 7 | How strongly the pad shakes. |
| `impulse_triggers` / `--impulse-triggers` | Controls: Impulse triggers | `off`, `on`, `swapped`, `merged` | `swapped` | Rumble in the triggers of Xbox One and Series pads, on Windows. |
| `input_backend` / `--input-backend` | Controls: Input API | `auto`, `wgi`, `raw`, `dinput`, `xinput` | `auto`: WGI on Windows, XInput under Wine and Proton | How the game reads pads; change it only if a pad isn't seen. |
| `manual_gearbox` / `--manual-gearbox` | Controls: Manual gearbox | `on`, `off` | `off` | Races start with the manual gearbox selected. |
| `wheel` / `--wheel` | Wheel: Wheel support | `auto`, `on`, `off` | `off` | Shows the game one virtual DirectInput wheel made from your wheel and pedals (`rea_dinput.dll`); OutRun2006Tweaks' own pad input is switched off while it is on. `auto`: only when a wheel is plugged in. |
| `wheel_device` / `--wheel-device` | Wheel: Wheel | a DirectInput GUID | auto | Which wheel to drive with; empty picks one automatically. |
| `wheel_pedals` / `--wheel-pedals` | Wheel: Pedals | a DirectInput GUID | auto | Separate USB pedals; empty uses calibrated pedals or the wheel's own. |
| `wheel_lock` / `--wheel-lock` | Wheel: Steering lock | `180`, `270`, `360`, `540`, `900`, `full` | `270` | How far you turn the wheel for full lock in the game. |
| `wheel_deadzone` / `--wheel-deadzone` | Wheel: Deadzone | 0 to 25 | `0` | Small neutral band in the centre (percent), for a wheel that drifts. |
| `wheel_curve` / `--wheel-curve` | Wheel: Curve | 0 to 100 | `0` | Softens small steering inputs near the centre. |
| `wheel_invert_throttle` / `--wheel-invert-throttle` | Wheel: Invert throttle | `on`, `off` | `off` | Reverses a throttle pedal that reads backwards. |
| `wheel_invert_brake` / `--wheel-invert-brake` | Wheel: Invert brake | `on`, `off` | `off` | Reverses a brake pedal that reads backwards. |
| `wheel_ffb` / `--wheel-ffb` | Wheel: FFB strength | 0 to 100 | `100` | Force feedback strength for effects sent to the virtual wheel (percent; 0 is off). |
| `wheel_ffb_invert` / `--wheel-ffb-invert` | Wheel: Reverse force feedback | `on`, `off` | `off` | Reverses force-feedback pull direction when a wheel pulls the wrong way. |
| `wheel_log` / `--wheel-log` | — (file and flag only) | `on`, `off` | `off` | Writes `rea_wheel.log` in the private copy of the game, for bug reports about the wheel layer. |
| `cd_switcher` / `--cd-switcher` | Extras: CD switcher | `on`, `off` | `on` | Change the music during a race. |
| `music_shuffle` / `--music-shuffle` | Extras: Shuffle the music | `on`, `off` | `off` | The race music comes in a new order each time the game starts. |
| `skip_logos` / `--skip-logos` | Extras: Skip the boot logos | `on`, `off` | `on` | Straight to the title screen. |
| `free_drive` / `--free-drive` | Extras: Free drive | `on`, `off` | `on` | No countdown timer: drive as long as you like. |
| `horn` / `--horn` | Extras: Horn any time | `on`, `off` | `on` | The horn works all the time, not only when your passenger asks for it. |
| `random_anims` / `--random-anims` | Extras: Roadside animations | `on`, `off` | `on` | Roadside animations from every game mode can appear on any stage. |
| `show_miles` / `--show-miles` | Extras: OutRun miles | `on`, `off` | `on` | Shows your OutRun miles next to the menu's sign-in text. |
| `soundtrack_fix` / `--soundtrack-fix` | Extras: Soundtrack fix | `on`, `off` | `on` | Restores the first two seconds of "Rush a Difficulty". |

An unset option gets the launcher's default, the Coast to Coast value
shown in its `#key =` line (the resolution is the exception: unset, it is
the game's own 640×480). On every start the launcher sets the keys it
manages in the game's `outrun2006.ini` and in `OutRun2006Tweaks.ini`, and
keeps every other line of both (the game's language, comments, keys it
doesn't manage).

Any option on the command line skips the window and plays; options
override `launcher.cfg` for that run, and only `--game` is remembered. The
launcher's own switches:

| Switch | What it does |
| --- | --- |
| `--no-window` | play with the saved settings (and any options given) |
| `--settings` | only the settings window; exit code 0 when Play was pressed, 3 when it was closed, 4 when no window could be shown, 5 when another launcher or its game is running (`--linux` adds the Linux scaler, for `or-play`) |
| `--check` | checks the game folder and the launcher's files without playing; the report is printed and goes to `launcher.log`; exit code 0 ready, 1 not, 5 when another launcher is open (the window, or the game) |
| `--download-hd-pack` | downloads the HD texture pack and switches it on; exit code 5 when another launcher is open (the window, or the game) |
| `--help` | every option and its values |

A bad option or value exits with code 2 and says what it takes.

## Where things live

| What | Windows | Linux (AppImage, `or-play`) |
| --- | --- | --- |
| Settings (`launcher.cfg`) and log (`launcher.log`) | `%LOCALAPPDATA%\OutRunLauncher\` | in the prefix, `drive_c/users/<you>/AppData/Local/OutRunLauncher/` |
| The launcher's copy of the game | `%LOCALAPPDATA%\OutRunLauncher\OutRun2006` (about 1 GB) | in the prefix, `…/AppData/Local/OutRunLauncher/OutRun2006` |
| Your saves | `%USERPROFILE%\Saved Games\OutRun 2006` (or the folder you chose) | in the prefix, `drive_c/users/<you>/Saved Games/OutRun 2006` |
| The downloaded HD pack | `%LOCALAPPDATA%\OutRunLauncher\hd-pack` (3.2 GB) | in the prefix, `…/AppData/Local/OutRunLauncher/hd-pack` |
| Wine prefix | — | `~/.local/share/or-launcher/prefix` |
| `or-play`'s log (`play.log`) and lock | — | `~/.config/or-launcher` |
| Registry: the game's graphics preference (`GpuPreference=2;`, the high-performance GPU) | `HKCU\Software\Microsoft\DirectX\UserGpuPreferences`, a value named after the copy's `OR2006C2C.exe` (`%LOCALAPPDATA%\OutRunLauncher\OutRun2006\OR2006C2C.exe` by default) | — |
| Registry, in the Wine prefix only | — | `OR2006C2C.exe`'s DLL overrides (`HKCU\Software\Wine\AppDefaults\OR2006C2C.exe\DllOverrides`, recorded in `HKCU\Software\rea-launcher\DllOverrides\OR2006C2C.exe`), the settings window's `UseEGL = N` (`HKCU\Software\Wine\X11 Driver`) and the controller baseline under `HKLM\System\CurrentControlSet\Services\winebus`; a value you set yourself is kept |

A `launcher.cfg` next to `OutRunLauncher.exe` is used instead when it
exists. Under Proton everything is in Steam's
`compatdata/<appid>/pfx` for the non-Steam game. The game writes its saves
(`License.dat`, your records) into the launcher's copy; the launcher copies
them into your saves folder when the game ends and back in before the next
start, so your saves folder always has them.

### Portable mode (Windows)

To keep everything in one folder you can carry to another PC, put an empty
file named `portable.txt` next to `OutRunLauncher.exe` (in Explorer: New →
Text Document, named `portable`). From the next start, the launcher keeps
its settings, log, copy of the game, saves, HD pack and DirectX files in a
`data` folder beside it, and nothing under `%LOCALAPPDATA%` or `Saved
Games`:

```text
OutRun portable\
  OutRunLauncher.exe, portable.txt, tweaks\, vc\, …
  OutRun 2006\      your game folder (launcher.cfg: game = OutRun 2006)
  data\             made by the launcher: launcher.cfg, launcher.log,
                    OutRun2006\ (the copy), Saves\, hd-pack\, directx\
```

- The game folder can sit anywhere on the same drive: the launcher writes
  the folders in `launcher.cfg` relative to its own folder (`..\OutRun
  2006`), so the whole tree can move to another PC or drive letter. A
  folder on another drive is kept as written. Relative folders, in the
  file and on the command line, are the launcher folder's.
- Once the first run has copied your game into `data\OutRun2006`, the
  portable folder is self-contained: you can move it to another PC or USB
  drive (or uninstall the original game folder) and **Play** stays active
  from `data\OutRun2006` without needing a second copy of the game.
- The launcher's folder must be writable, and it can't be the game folder
  itself (its copy of the game would land inside the game): give it a
  folder of its own, with the game inside it or next to it.
- Turning it on starts afresh: copy your saves from `Saved Games\OutRun
  2006` into `data\Saves` (and `launcher.cfg` from
  `%LOCALAPPDATA%\OutRunLauncher` into `data`) to keep them. The old
  `%LOCALAPPDATA%\OutRunLauncher` can then be deleted.
- One thing stays on the PC: Windows' graphics preference for the game
  (`HKCU\Software\Microsoft\DirectX\UserGpuPreferences`, a value named
  after `data\OutRun2006\OR2006C2C.exe`), which picks the fast GPU on
  laptops. Settings → Display → Graphics shows and removes it.

## Troubleshooting

- **"This OR2006C2C.exe is a version the launcher doesn't know, and the
  game files don't match the 2006 release."** Neither your EXE nor the
  key data files the launcher checks are ones it knows (the message names
  the first file that differs; a mod that replaced it, or a damaged
  install, does this too). Report the SHA-256 and the file it shows and
  where your copy comes from with the
  [unknown edition form](https://github.com/akitaonrails/rea-outrun-2006/issues/new?template=unknown-edition.yml).
- **"OutRun 2006 or its launcher is already running."** The launcher you
  started first is still waiting for the game, or is running without a
  window, or the game is still running from the launcher's copy after its
  launcher was closed. Quit the game (or let that launcher finish), then
  start the launcher again. The launcher exits with code 5.
- **The pad isn't seen, or the d-pad doesn't move the menus.** Try another
  Input API in the Controls tab (XInput under Wine and Proton, then
  DirectInput). On 8BitDo pads use the X-input mode switch.
- **Steering wheels.** Many wheels work through OutRun2006Tweaks' own
  input (the default, `wheel = off`): pick the wheel in its F11 overlay.
  For DirectInput wheels that need a combined virtual wheel or have
  separate USB pedals (such as a Thrustmaster T300RS with T3PA pedals or a
  Logitech RS50 with Pro Racing Pedals),
  open the **Wheel** tab, switch **Wheel support** to **Auto** or **On**,
  verify steering and pedals in **Live check**, and run **Calibrate
  pedals** if your rim has extra analog clutch paddles. When **Wheel
  support** is active, the launcher configures the runtime `OR2006C2C.exe`
  for separate gas and brake axes across the full pedal travel and maps
  shift paddles and face buttons for Thrustmaster, Logitech, and Fanatec
  wheels. If your wheel's Windows driver control panel already limits
  hardware rotation to `270` degrees, set **Steering lock** in the **Wheel**
  tab to **Full** (`--wheel-lock full`) so `270`-degree scaling is not
  applied twice (or leave the Windows driver at its full range, such as
  `900` or `1080` degrees, and set **Steering lock** to `270` in the
  launcher; note that DirectInput 8 force feedback can override a driver's
  software spring end-stop while the game holds the wheel exclusively). If the game crashes
  or misbehaves with it on, start `OutRunLauncher --wheel on --wheel-log on`
  (or set `wheel_log = on` in `launcher.cfg`), and attach `rea_wheel.log`
  from the private copy (`%LOCALAPPDATA%\OutRunLauncher\OutRun2006`) to
  your report, with your wheel's model.
- **The HD pack is on but the game looks the same.** Check the HD Pack
  tab: the note under the folder says whether it holds the pack.
  `launcher.log` says which folder the game was given.
- **"OUTRUN2 15 STAGE CONTINUOUS" or "OUTRUN2SP 15 STAGE CONTINUOUS" says
  NOT AVAILABLE.** There is no DLC: all 30 stages and both 15-stage
  continuous courses are in the base game, locked behind progression.
  Unlock them normally by playing **Coast 2 Coast** mode and buying them in
  the **Showroom** with OutRun Miles. To unlock everything immediately with
  the game's built-in code, open **Edit License**, enter `ENTIRETY` (all
  caps), press **Done**, and choose **No** when asked to save the name
  change (repeat with `MILESANDMILES` for 1,000,000 OutRun Miles).
- **The settings window opens blank (solid black) on Linux with NVIDIA.**
  Some recent NVIDIA proprietary driver branches (seen on `595.99.02` beta on
  Linux Mint 22.3, [#8](https://github.com/akitaonrails/rea-outrun-2006/issues/8))
  fail to present Wine's 32-bit OpenGL (`eframe`/`glow`) surface. Run the
  AppImage or `or-play` with Mesa software OpenGL for the settings window
  (the AppImage's 64-bit WoW64 Wine uses the host's 64-bit Mesa, while the
  game itself still runs on your NVIDIA GPU through DXVK/Vulkan):

  ```sh
  __GLX_VENDOR_LIBRARY_NAME=mesa LIBGL_ALWAYS_SOFTWARE=1 ./OutRunLauncher-<version>-x86_64.AppImage
  ```

- **A dark gap shows below the water horizon on Deep Lake.** The 2006 PC
  port's `Stage/LAKE/obj_course_obj_sky_lake_pmt.sz` is missing the lower
  half of the skybox mesh that the Xbox version had (documented upstream in
  [OutRun2006Tweaks#153](https://github.com/emoose/OutRun2006Tweaks/issues/153)).
- **Your own `WINEDLLOVERRIDES` don't apply.** Rules for the DLLs the
  launcher sets (`dinput8`, `d3d9`, `mscoree`, `mshtml`) are replaced by
  the launcher's; your other rules are kept.
- **Start over.** Delete the `OutRun2006` folder next to `launcher.cfg`;
  the next start copies the game again. Your saves are kept separately.
- **Anything else:** run `OutRunLauncher --check`, then report it with the
  [bug report form](https://github.com/akitaonrails/rea-outrun-2006/issues/new?template=bug-report.yml),
  attaching `launcher.log` (remove personal paths). On Linux add
  `~/.config/or-launcher/play.log`. Crash reports land in the copy's
  `CrashDumps` folder. Never attach game files.

## Known limitations

- Not yet checked in the real game: native Windows 10/11, the Steam Deck in
  Game Mode, Proton without `or-play`, frame rates above 60 (marked
  experimental by OutRun2006Tweaks), impulse triggers, and input APIs
  other than XInput and WGI. [docs/RUNTIME_NOTES.md](docs/RUNTIME_NOTES.md)
  keeps the list.
- **Sharing** ([docs/SWARM.md](docs/SWARM.md)) is opt-in and only ever
  sends what the launcher identified: a copy whose `OR2006C2C.exe` build
  it knows, the package's Tweaks files, and the installed HD pack. Two
  players behind the same kind of strict NAT may need one of them to
  forward port 42600 before they can find each other; the swarm's first
  live cross-internet check is still pending.

## Uninstall

1. **Back up your saves**: `%USERPROFILE%\Saved Games\OutRun 2006` (or the
   `saves` folder you chose). On Linux they are inside the Wine prefix
   (`drive_c/users/<you>/Saved Games/OutRun 2006`), so the prefix steps
   below delete them: copy them out first.
2. Delete the folder you unpacked (or the AppImage). In portable mode
   that is all of it, saves included, except the graphics preference
   below.
3. Windows: delete `%LOCALAPPDATA%\OutRunLauncher`: settings, log, the
   private copy of the game (about 1 GB) and the downloaded HD pack
   (3.2 GB). The graphics preference in
   `HKCU\Software\Microsoft\DirectX\UserGpuPreferences` names the copy's
   `OR2006C2C.exe`; you can delete that value too.
4. Linux: delete the prefix `~/.local/share/or-launcher/prefix` and
   `~/.config/or-launcher`, after copying the saves out. Proton: removing
   the shortcut in Steam offers to delete its prefix, saves included.
   The prefix holds the launcher's registry entries (above), so they go
   with it. In a Wine prefix of your own, delete the
   `HKCU\Software\Wine\AppDefaults\OR2006C2C.exe` and
   `HKCU\Software\rea-launcher` keys with `wine regedit`; keep `UseEGL`
   and the winebus values if other programs use them.

Your game folder was never changed, so there is nothing to undo there.

## For developers

Rust (edition 2024), MinGW-w64 for i686 with lld, Wine for the
Windows-target tests, and `cargo-deny`; the `gaming` distrobox has them
all. The Windows target links with lld (`.cargo/config.toml`): GNU ld 2.47
drops one of the two `kernel32.dll` import groups and the launcher would
crash at start.

```sh
cargo fmt --all --check
cargo test --workspace --locked                 # host tests, the window headless
cargo clippy --release --target i686-pc-windows-gnu --workspace --all-targets -- -D warnings
cargo deny check
for t in linux/tests/*.sh packaging/tests/*.sh; do sh "$t"; done
cargo build --release --locked --target i686-pc-windows-gnu
sdk/packaging/check-imports.sh target/i686-pc-windows-gnu/release/OutRunLauncher.exe
sdk/scripts/wine-test --locked --workspace      # Windows-target tests under Wine, headless
sh ../rea-launcher-sdk/scripts/sdk-sync --check .   # sdk/ matches the pinned SDK tag
```

- `packaging/package.sh dist/OutRunLauncher` assembles the zip's folder,
  and the AppImage adds a portable Wine to it:

  ```sh
  sdk/packaging/appimage-wine.sh --app or --exe OutRunLauncher.exe \
    --icon packaging/appimage/outrun-launcher.png \
    --desktop packaging/appimage/outrun-launcher.desktop \
    --payload linux --optional-payload tweaks --optional-payload vc \
    --optional-payload soundtrack dist/OutRunLauncher dist
  ```

  Its `AppRun` puts the bundled Wine first on the `PATH` and runs
  `or-play`. Third-party components are fetched at package time from the
  URLs and SHA-256 digests in `packaging/*.txt` (Wine and the AppImage
  tools in `sdk/packaging/appimage/tools.pins`).
- CI (`.github/workflows/build.yml`, on the SDK's reusable workflows)
  tests, lints, audits, builds and packages every push and pull request,
  runs the Windows-target tests under Wine and checks the zip against
  `packaging/package.allow`; a `v*` tag publishes the zip and the AppImage
  as a release. `tweaks-update` looks for newer OutRun2006Tweaks builds
  every week ([docs/TWEAKS.md](docs/TWEAKS.md)); `sdk-update` opens a pull
  request for a new SDK tag; `mirror` keeps copies of DXVK and the VC++
  redistributable in the `thirdparty` release.
- The golden snapshots in `crates/or-launcher/tests/snapshots/` hold
  `--help`, the `launcher.cfg` template and what each look writes. Review
  every diff; regenerate with `UPDATE_SNAPSHOTS=1 cargo test --test
  snapshots` only for an intended change.
- To move to a new SDK version, run `sdk/scripts/sdk-bump vX.Y.Z` (Cargo
  tags, `sdk/`, workflow pins; it prints the Migration notes) and follow
  `sdk/docs/playbooks/sdk-change.md`.
- `sdk/scripts/clean` lists the build output it would remove to free disk
  space; `sdk/scripts/clean --yes` removes it.
- More: [AGENTS.md](AGENTS.md) (rules for contributors and agents),
  [docs/RESEARCH.md](docs/RESEARCH.md),
  [docs/RUNTIME_NOTES.md](docs/RUNTIME_NOTES.md),
  [docs/CONTRIBUTIONS.md](docs/CONTRIBUTIONS.md),
  [docs/TWEAKS.md](docs/TWEAKS.md),
  [docs/HD_TEXTURES.md](docs/HD_TEXTURES.md).

## How it works

1. The launcher checks your `OR2006C2C.exe` by SHA-256 and copies the game
   into its own folder (only changed files after the first time; never the
   other way).
2. It installs the bundled OutRun2006Tweaks files, the VC++ runtime and,
   under Wine, DXVK into that copy, and applies the soundtrack patch.
3. It writes `outrun2006.ini` and `OutRun2006Tweaks.ini` from your
   settings and points Tweaks at the HD pack where it was unpacked.
4. It copies your saves in, starts the game, waits for it, and copies the
   saves back.

## Built on rea-launcher-sdk

The runtime copy, saves, the settings file and option table, INI editing,
downloads, the Win32 helpers, the settings window's widgets, `rea-play.sh`,
the AppImage builder and CI come from the shared
[rea-launcher-sdk](https://github.com/akitaonrails/rea-launcher-sdk): the
Rust crates as git dependencies pinned by tag in `Cargo.toml`, the shell
and packaging scripts and the standards vendored in `sdk/` (the tag is in
`sdk/VERSION`). This repository holds what is OutRun's: the edition table,
the two INI generators, the Tweaks, DXVK, HD pack and soundtrack steps,
the window's tabs, palette and art, and `or-play`'s settings.

## Contributing

- **About OutRun 2006** (its editions, the Tweaks wiring, the HD pack, the
  window's tabs, `or-play`'s game settings, this README): issues and pull
  requests here.
- **Shared code** (the runtime folder, settings-window widgets, the option
  table, downloads, `rea-play.sh`, packaging, CI workflows, anything under
  `sdk/`): issues and pull requests at
  [rea-launcher-sdk](https://github.com/akitaonrails/rea-launcher-sdk/issues).
- **How to tell:** code under `sdk/` or from a `rea_launcher*` crate is the
  SDK's. If the same problem would happen with another rea launcher, it's
  the SDK's. Not sure? Open it here and it will be moved.
- Never patch `sdk/` or copy SDK code here: fix the SDK and bump the tag.
- Never attach game files (executables, saves, data) to an issue.
- Test reports are welcome: the
  [bug report form](https://github.com/akitaonrails/rea-outrun-2006/issues/new?template=bug-report.yml)
  works for "it played fine on …" too.

## Credits

- [OutRun2006Tweaks](https://github.com/emoose/OutRun2006Tweaks) by emoose
  and its contributors (GPL-3.0): every fix to the game itself, the DRM-free
  EXE and the Soundtrack Fix.
- The HD texture pack: Envido32's compilation of the
  [Sonic-TV OR2006Sprites](https://github.com/Sonic-TV/OR2006Sprites)
  project and its contributors.
- [DXVK](https://github.com/doitsujin/dxvk) by Philip Rebohle and
  contributors: Direct3D 9 on Linux.
- [xdelta](https://github.com/jmacd/xdelta-gpl) by Joshua MacDonald: applies
  the soundtrack patch.
- The Microsoft Visual C++ runtime, redistributed as Microsoft allows.
- [Wine](https://www.winehq.org), in
  [Kron4ek's portable builds](https://github.com/Kron4ek/Wine-Builds), and
  the [AppImage](https://github.com/AppImage/type2-runtime) tools: the
  AppImage.
- [gamescope](https://github.com/ValveSoftware/gamescope) by Valve: the
  Linux helper runs the game inside it.
- The window's sunset-coast artwork and the AppImage icon, made for this
  project; the [Barlow](https://github.com/jpt/barlow) fonts by Jeremy
  Tribby (SIL OFL 1.1).
- [PCGamingWiki's OutRun 2006 page](https://www.pcgamingwiki.com/wiki/OutRun_2006:_Coast_2_Coast),
  where the community fixes were found.
- [rea-launcher-sdk](https://github.com/akitaonrails/rea-launcher-sdk).

Full list with licences: [THIRD_PARTY.md](THIRD_PARTY.md).

## Legal

OutRun is a trademark of SEGA, which holds the game's copyright. This project is not affiliated with or endorsed by
SEGA. It contains no game files and only runs a copy you own. Its code is
licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE); bundled
components keep their own licences ([THIRD_PARTY.md](THIRD_PARTY.md)).
xdelta3 (GPL-2.0) is the unmodified upstream build; its source is at
<https://github.com/jmacd/xdelta-gpl>. OutRun2006Tweaks (GPL-3.0) is the
unmodified upstream build of the commit named in `tweaks/SOURCE.txt`; its
licence, notices and the links to its exact source are in `tweaks/`
(`LICENSE.md`, `NOTICE.txt`). The launcher only installs and starts it, as a
separate program.
