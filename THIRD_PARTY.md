# Third-party components

Everything bundled with or compiled into the package, with its licence and
source. Binary components are never committed: `packaging/package.sh`
fetches them from the URLs pinned in `packaging/*.txt` and checks each one
by SHA-256. Add a row (and a pin) before bundling anything new.

## Compiled into OutRunLauncher.exe

| Component | Licence | Source |
| --- | --- | --- |
| `rea-launcher`, `rea-launcher-win32`, `rea-launcher-ui`: the shared launcher SDK (runtime copy, saves, INI and settings editing, Win32 helpers, the settings window's kit) | MIT OR Apache-2.0 | https://github.com/akitaonrails/rea-launcher-sdk (the tag in `sdk/VERSION`) |
| `rea-launcher-torrent` and `librqbit` (with `tokio` and its dependencies): the BitTorrent engine behind "From other players" and sharing — DHT, peer exchange, trackers, check-and-seed; built without TLS (`deny.toml` records the three advisories its tree carries, with reasons) | rea-launcher-torrent: MIT OR Apache-2.0; librqbit, tokio: Apache-2.0 / MIT | https://github.com/akitaonrails/rea-launcher-sdk, https://github.com/ikatson/rqbit |
| `sha2` and its RustCrypto dependencies | MIT OR Apache-2.0 | https://github.com/RustCrypto/hashes |
| `windows-sys` | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `eframe`, `egui` and their dependencies (`winit`, `glutin`, `glow`, …): the settings window | MIT OR Apache-2.0 (dependencies: MIT, Apache-2.0, Zlib, BSD; see `cargo tree`) | https://github.com/emilk/egui |
| `jpeg-decoder` | MIT OR Apache-2.0 | https://github.com/image-rs/jpeg-decoder |
| `zip`, `flate2`, `zlib-rs` and `crc32fast`: unpacking the HD texture pack | zip: MIT; flate2, crc32fast: MIT OR Apache-2.0; zlib-rs: Zlib | https://github.com/zip-rs/zip2, https://github.com/rust-lang/flate2-rs, https://github.com/trifectatechfoundation/zlib-rs |
| `cab` and `lzxd`: unpacking Microsoft's June 2010 DirectX 9 cabinet archives (`--download-directx`) | MIT | https://github.com/mdsteele/rust-cab |
| Rust standard library | MIT OR Apache-2.0 | https://github.com/rust-lang/rust |
| MinGW-w64 runtime (static parts linked by the GNU target) | ZPL-2.1 / public domain | https://www.mingw-w64.org |

## Images (window, package, README)

| File | Author | Licence | Source |
| --- | --- | --- | --- |
| `crates/or-launcher/assets/portrait.jpg` (compiled into OutRunLauncher.exe): a sunset coast with a red convertible, the window's hero art | an illustration generated for this project on 2026-11-01 (commit `6e34e3e`); the tool and prompt were not recorded. No game artwork, no SEGA material. **Origin to be confirmed by the owner.** | ours (MIT OR Apache-2.0), pending that confirmation | this repository |
| `packaging/appimage/outrun-launcher.png`: the AppImage and desktop icon | made for this project (commit `91c67e7`); how it was made was not recorded. **To be confirmed by the owner.** | ours (MIT OR Apache-2.0), pending that confirmation | this repository |
| `docs/images/launcher-*.jpg`: screenshots of the settings window (they show `portrait.jpg`) | this project | ours (MIT OR Apache-2.0) | this repository |
| README showcase poster and video (`showcase-poster.jpg`, `showcase-h264.mp4`): the settings window and the owner's own play-through on Linux, hosted outside the repository | the owner | screenshots and footage of the game, shown to illustrate the launcher; the game's images belong to SEGA | https://new-uploads-akitaonrails.s3.us-east-2.amazonaws.com/2026/11/02/outrun-2006/ |

## Fonts (compiled into OutRunLauncher.exe)

| File | Licence | Source |
| --- | --- | --- |
| Barlow and Barlow Condensed, bundled by `rea-launcher-ui` (`crates/rea-launcher-ui/assets/fonts` in the SDK) | SIL OFL 1.1 (`OFL.txt` there) | https://github.com/jpt/barlow |

## Bundled in the package (fetched by `packaging/package.sh`)

| Folder | Component | Licence | Pin |
| --- | --- | --- | --- |
| `tweaks/` | OutRun2006Tweaks by emoose, CI build of commit [`1c0eb02f`](https://github.com/emoose/OutRun2006Tweaks/commit/1c0eb02fa64bc29af055aff3efb7d3d8cdf78cfc) (2026-12-13), unmodified, repacked as a release of this repository with its `LICENSE.md` and `SOURCE.txt` (docs/TWEAKS.md): `dinput8.dll`, the DRM-free replacement `OR2006C2C.exe`, `OutRun2006Tweaks.ini`, `OutRun2006Tweaks.lods.ini`; plus our `NOTICE.txt` (`packaging/tweaks/NOTICE.txt`) | GPL-3.0 (`LICENSE.md`, the GPL-3.0 text; the project moved from MIT at `021e4bf5`). Corresponding source: the commit above, and its archive kept as `OutRun2006Tweaks-1c0eb02f-source.tar.gz` in the [`tweaks-1c0eb02f`](https://github.com/akitaonrails/rea-outrun-2006/releases/tag/tweaks-1c0eb02f) release; `NOTICE.txt` lists the submodule commits and FetchContent tags the build uses and the licences of the libraries built into `dinput8.dll` (MIT, BSD, zlib, BSL-1.0, public domain). The replacement EXE is SEGA's program with its disc DRM removed, not covered by the GPL | `packaging/tweaks.txt`, https://github.com/emoose/OutRun2006Tweaks |
| `soundtrack/` | OutRun2006Tweaks Soundtrack Fix 1.0: `14_Rush_a_Difficulty_1989.ogg.vcdiff` | no licence of its own (published with OutRun2006Tweaks, then MIT); the patch restores SEGA audio | `packaging/soundtrack.txt` |
| `soundtrack/` | xdelta3 3.1.0 (i686), shipped in the Soundtrack Fix as `xdelta3-3.1.0-i686.exe`, renamed `xdelta3.exe` | GPL-2.0 | https://github.com/jmacd/xdelta-gpl |
| `linux/` | DXVK 3.1.1, 32-bit `d3d9.dll` (used under Wine and Proton only) | zlib (mirrored in this repository's `thirdparty` release) | `packaging/dxvk.txt`, https://github.com/doitsujin/dxvk |
| `vc/` | Microsoft Visual C++ 2015–2022 runtime 14.44.35211.0 (x86): `msvcp140.dll`, `vcruntime140.dll`, `vcomp140.dll`, deployed app-local | Microsoft Visual Studio Distributable Code (the redistributable package; mirrored in the `thirdparty` release) | `packaging/vcredist.txt`, https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist |
| `game.torrent` | The game's swarm pin: file names, sizes and piece hashes — metadata only, no game bytes. Built by `packaging/update-swarm-torrents.sh` from an installed copy of a known edition (`docs/SWARM.md`) | ours (MIT OR Apache-2.0); describes SEGA's game, shared player-to-player by the owner decision of 2026-12-22 | `packaging/game-swarm.txt` |
| `tweaks.torrent` | The Tweaks files' swarm pin: the package's `tweaks\` folder, metadata only. Built by `packaging/update-swarm-torrents.sh` from the pinned release | ours (MIT OR Apache-2.0); the files themselves carry OutRun2006Tweaks' GPL-3.0 and SEGA's game | `packaging/tweaks.txt` |
| `hd-pack.torrent` | The HD pack's swarm pin: file names, sizes and piece hashes — metadata only, no pack bytes. Built by `packaging/update-hd-pack-torrent.sh` from the pinned release | ours (MIT OR Apache-2.0); describes Envido32's licence-less pack, shared player-to-player by the owner decision of 2026-12-22 | `packaging/hd-pack.txt` |
| `rea-seed.exe` | The headless seeder (the SDK's `rea-launcher-torrent` engine, no window): for always-on machines that keep the pack reachable | rea-launcher-torrent: MIT OR Apache-2.0; librqbit: Apache-2.0 | https://github.com/akitaonrails/rea-launcher-sdk |

## Bundled in the Linux AppImage (`packaging/appimage`)

| Component | Licence | Source |
| --- | --- | --- |
| Wine 11.20 (amd64, WoW64), Kron4ek's build of the unmodified WineHQ sources; licence and source notes inside the AppImage under `usr/share/doc/wine` | LGPL-2.1-or-later | `sdk/packaging/appimage/tools.pins` (rea-launcher-sdk), https://dl.winehq.org/wine/source/11.x/wine-11.20.tar.xz, build scripts https://github.com/Kron4ek/Wine-Builds |
| AppImage type2 runtime, release `20251108` (added by `appimagetool` 1.9.1) | MIT | `sdk/packaging/appimage/tools.pins`, https://github.com/AppImage/type2-runtime/releases/tag/20251108 |
| The AppImage icon `packaging/appimage/outrun-launcher.png` | ours (see Images) | this repository |

## How the GPL-3.0 component is used

OutRun2006Tweaks is GPL-3.0; the launcher is MIT OR Apache-2.0. The two
are separate programs. `OutRunLauncher.exe` contains and links no
OutRun2006Tweaks code: it copies the files in `tweaks/` unchanged into its
private copy of the game, edits the INI's text and starts the game as its
own process, and the game loads `dinput8.dll`. With the wheel on, the
SDK's `rea_dinput.dll` (MIT OR Apache-2.0) is loaded into the game too and
calls `DirectInput8Create`, DirectInput's standard entry point, on
whatever `dinput8.dll` the game would have used (Tweaks', Wine's or
Windows'); it does not depend on Tweaks' code. Each package carries the
GPL-3.0 text (`tweaks/LICENSE.md`), the build's origin (`tweaks/SOURCE.txt`)
and `tweaks/NOTICE.txt` (copyright, the corresponding source links, the
bundled libraries' licences, and an offer to send the source on request
if a link stops working).

## Owner decisions

- **2026-12-22: the game, the Tweaks files and the HD pack are shared
  player-to-player (owner decision; `docs/SWARM.md`).** The package
  carries only `.torrent` **metadata** for the three (`game.torrent`,
  `tweaks.torrent`, `hd-pack.torrent`: file names, sizes and piece
  hashes — no game data, no Tweaks binary, no pack bytes); players
  exchange the bytes at run time, and the launcher announces only a
  payload it identified (a known game build, the package's own `tweaks\`
  files, a marker-verified pack). We still bundle and mirror nothing that
  the licences forbid; this decision is about what players may share with
  each other. Recorded in `AGENTS.md` and `docs/RESEARCH.md` too.

- **2026-12-14:** update OutRun2006Tweaks to the GPL-3.0 build `1c0eb02f`
  (approved by the owner), shipped with the GPL-3.0 text, upstream's
  notices and the corresponding source links above.

- **2026-11-02:** OutRun2006Tweaks' DRM-free replacement `OR2006C2C.exe`
  (derived from SEGA's EXE, published by the maintained OutRun2006Tweaks
  project) is bundled and dropped into the launcher's private copy of the
  game. Approved by the owner on 2026-11-02 as a maintained community fix
  (rea-launcher-sdk `docs/STANDARDS.md`, "DRM"); also in `AGENTS.md`.

## Not bundled

The community HD texture pack (Envido32's OR2006Sprites compilation): no
licence is stated, so it is never shipped. The launcher downloads it from
the pack's own GitHub release when the player asks for it, pinned by
`packaging/hd-pack.txt` (docs/HD_TEXTURES.md).

Microsoft's June 2010 DirectX 9 redistributable (`d3dx9_29.dll`, …):
Microsoft's DirectX End-User Runtime licence does not allow redistributing
the unpacked DLLs inside our zip. On Windows the launcher checks whether
`d3dx9_29.dll` is present, shows a warning in the settings window when it
is missing, and offers a one-click download from Microsoft's official
redistributable into `%LOCALAPPDATA%\OutRunLauncher\directx`.

The game itself. OutRun is a trademark of SEGA; players need their own
copy of OutRun 2006: Coast 2 Coast.
