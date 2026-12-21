# Contributions back to the community

Fixes found while building this launcher, drafted for the places players
look. The owner reviews and posts them; nothing here is posted by an
agent. Only findings verified in the real game are drafted as ready.

| Id | Finding | Target | Status |
| --- | --- | --- | --- |
| O1 | Under Wine/Proton, OutRun2006Tweaks' `InputBackend = 0` (Windows.Gaming.Input) loses the d-pad in menus; `InputBackend = 3` (XInput) works | PCGamingWiki *OutRun 2006*, Linux note; an issue at emoose/OutRun2006Tweaks | **ready** (owner play-test, 2026-11-02); not posted |
| O2 | OutRun2006Tweaks' `FileDataCache` (`src/hooks_textures.cpp`) locks `mtx1` in `cacheFile` and `mtx2` in `getFileData` on the same map/LRU list, and passes `(const char*)ctx.esi` by raw pointer to the detached `cachingThread`, hanging `LoadXmtsetObject_Step3` during loading or fork streaming | Issue at emoose/OutRun2006Tweaks | draft (found via #10 source audit, 2026-12-11); not posted |
| O3 | DirectInput steering wheels (`UseNewInput = false` on `OR2006C2C.exe` `68ceb386…`): default axes bind combined Gas/Brake to `lZ` and Menu Up/Down to `lY`, and separate-pedal scaling (`0x402dbf`, `0x402dfb`) drops the negative `-32768..0` half of axis travel | PCGamingWiki *OutRun 2006*, Input / Steering wheel note | needs verification (found via #14 disassembly and unit tests, 2026-12-21); not posted |

Evidence: `docs/RUNTIME_NOTES.md`, "2026-11-02 — the owner's play-test
before v0.1.0" (Wine 11.21, gamescope, Xbox-style pad, Tweaks build
`08e5efb4`).

## O1 — PCGamingWiki: d-pad in menus under Wine/Proton

Page: <https://www.pcgamingwiki.com/wiki/OutRun_2006:_Coast_2_Coast>. Add
to the existing "Linux/SteamOS" area, or as an `{{ii}}` under Input:

```wikitext
{{ii}} With [[#OutRun2006Tweaks|OutRun2006Tweaks]]' new input system under Wine/Proton, the default <code>InputBackend = 0</code> (Windows.Gaming.Input) leaves the D-pad dead in menus (only the stick moves the selection); set <code>InputBackend = 3</code> (XInput) in {{file|OutRun2006Tweaks.ini}}.<ref>{{Refcheck|user=OWNER|date=2026-11-02|comment=Wine 11.21, gamescope, Xbox-style pad, Tweaks build 08e5efb4.}}</ref>
```

## O1 upstream — emoose/OutRun2006Tweaks issue

Search existing issues first. #54, #116, #199, #141, #319 and #296 are
related but not this.

> **Title:** Under Wine/Proton, InputBackend = 0 (WGI) ignores the D-pad in menus
>
> Build: master `08e5efb4` (CI run 32972770753), `UseNewInput = true`.
> Wine 11.21 (also expected on Proton), Xbox-style XInput pad.
>
> With `InputBackend = 0` (Windows.Gaming.Input) the D-pad does nothing in
> the menus, and the left stick moves the selection only sometimes. Driving
> works. With `InputBackend = 3` (XInput) the D-pad works in menus.
> `ControllerHotPlug` was off.
>
> Wine's Windows.Gaming.Input is incomplete, so this is likely Wine's side.
> A note in the INI comment or the README's Linux line ("under Wine/Proton
> use InputBackend = 3") would save Linux players the search. Happy to test
> builds.

## O2 upstream: emoose/OutRun2006Tweaks issue

> **Title:** FileDataCache locks two separate mutexes (`mtx1` vs `mtx2`) and passes a raw `const char*` to the detached `EnableTextureCache` worker thread
>
> Build: master `08e5efb4` (`src/hooks_textures.cpp`).
>
> Looking into a Windows 11 freeze report during loading screens and end-of-stage fork streaming (28-thread i7-14700, 4K, both with and without an HD texture pack), two thread-safety bugs turned up in `src/hooks_textures.cpp`:
>
> 1. `FileDataCache::cacheFile` (`line 318`) locks `std::lock_guard<std::mutex> lock(mtx1)`, whereas `FileDataCache::getFileData` (`line 368`) locks `std::lock_guard<std::mutex> lock(mtx2)`. Because `mtx1` and `mtx2` are distinct mutexes, `cachingThread` (`cacheFolderFiles`) mutates `std::unordered_map` `cache`, `std::list` `lru_list`, and `current_size` without mutual exclusion against main-thread `HandleTexture -> getFileData` calls while `FramerateFastLoad = 3` pumps `FileLoad_Ctrl()`. Note that `getFileData` also calls `cacheFile` on a cache miss while holding `mtx2`, so unifying them into one `std::recursive_mutex` (or removing the outer lock before calling `cacheFile`) avoids both the data race and self-deadlock.
> 2. In `LoadXmtsetObject_Step1_dest` (`line 939`), `std::thread(cacheFolderFiles, (const char*)ctx.esi)` decays the argument to a raw `const char*` and only constructs `const std::string& folderPath` after the detached thread begins running, by which point the caller buffer in `esi` may have moved on. Constructing `std::string((const char*)ctx.esi)` before spawning the thread (and guarding `cacheFolderFiles` with `try/catch` so `isComplete` is always set even on `std::bad_alloc`) prevents `LoadXmtsetObject_Step3_dest` (`ctx.eax = 0` while `!isComplete`) from stalling forever.
>
> Workaround on the launcher side: setting `EnableTextureCache = false` (and turning `SceneTextureReplacement` and `UITextureReplacement` off when no pack is enabled).

## O3: PCGamingWiki, DirectInput separate pedals and axis defaults (`UseNewInput = false`)

Target: <https://www.pcgamingwiki.com/wiki/OutRun_2006:_Coast_2_Coast> (Input section, needs real-wheel confirmation before posting).

Applies to OutRun2006Tweaks' DRM-free `OR2006C2C.exe` (`3,674,112` bytes, SHA-256 `68ceb386829066f8455b9d027320af962584321f3e2e8a79c72841495a6134c3`) when `UseNewInput = false`:

1. `0x402647` (file offset `0x1a47`, 53 bytes) and `0x404082` (file offset `0x3482`, 82 bytes) initialize the 7 DirectInput axis slots to `[8, 8, 2, 0, 4, 1, 3]`, leaving separate Accelerate and Brake disabled (`8`), combined Gas/Brake on `lZ` (`2`), and Menu Up/Down on `lY` (`1`). Setting `[2, 5, 7, 0, 4, 8, 3]` binds separate Accelerate to `lZ`, separate Brake to `lRz`, Steering to `lX`, and turns Menu Up/Down axis polling off so pedals do not scroll menus.
2. `0x402dbf` (file offset `0x21bf`, 25 bytes) and `0x402dfb` (file offset `0x21fb`, 25 bytes) scale `0x402fe0`'s signed `-32768..+32767` axis output with `(eax * 255) / 32767`, leaving `-32768..+3855` (the first 56% of separate pedal travel) dead. Replacing both 25-byte blocks with `05 00 80 00 00 79 02 33 c0 69 c0 ff 00 00 00 05 00 ff 00 00 c1 e8 10 90 90` maps the full `-32768..+32767` travel to `0..255`.
3. `0x738b48` (file offset `0x337b48`, 64 bytes) holds the 16 little-endian `u32` default DirectInput button indices `[A, B, X, Y, LB, RB, GearDown, GearUp, Up, Down, Left, Right, Start, Back, L3, R3]`.

## Not ready (needs a real-game check first)

- `SDL_GAMECONTROLLER_ALLOW_BACKGROUND_EVENTS=1` /
  `SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS=1` for OutRun under Wine: exported
  by `or-play`, not yet verified to matter.
