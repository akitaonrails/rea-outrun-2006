# Contributions back to the community

Fixes found while building this launcher, drafted for the places players
look. The owner reviews and posts them; nothing here is posted by an
agent. Only findings verified in the real game are drafted as ready.

| Id | Finding | Target | Status |
| --- | --- | --- | --- |
| O1 | Under Wine/Proton, OutRun2006Tweaks' `InputBackend = 0` (Windows.Gaming.Input) loses the d-pad in menus; `InputBackend = 3` (XInput) works | PCGamingWiki *OutRun 2006*, Linux note; an issue at emoose/OutRun2006Tweaks | **ready** (owner play-test, 2026-11-02); not posted |
| O2 | OutRun2006Tweaks' `FileDataCache` (`src/hooks_textures.cpp`) locks `mtx1` in `cacheFile` and `mtx2` in `getFileData` on the same map/LRU list, and passes `(const char*)ctx.esi` by raw pointer to the detached `cachingThread`, hanging `LoadXmtsetObject_Step3` during loading or fork streaming | Issue at emoose/OutRun2006Tweaks | draft (found via #10 source audit, 2026-12-11); not posted |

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

## Not ready (needs a real-game check first)

- `SDL_GAMECONTROLLER_ALLOW_BACKGROUND_EVENTS=1` /
  `SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS=1` for OutRun under Wine: exported
  by `or-play`, not yet verified to matter.
