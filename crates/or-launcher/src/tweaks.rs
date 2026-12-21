//! Wiring the private runtime copy: the bundled OutRun2006Tweaks files,
//! the VC++ runtime the mod needs, DXVK on Linux, the two INI files, the
//! HD texture pack and the soundtrack fix.
//!
//! Every step is idempotent: files are replaced only when they differ, and
//! the INI files keep the user's edits to keys this launcher does not own.

use std::fs;
use std::path::{Path, PathBuf};

use rea_launcher::fsx;
use rea_launcher::ini::Ini;
use rea_launcher::ledger::{Ledger, Outcome};

use crate::config::{self, Settings};
use crate::soundtrack;

/// Files of the OutRun2006Tweaks build this launcher is wired for, next to
/// the launcher (`tweaks/`). The package pins their source and digest
/// (`packaging/tweaks.txt`).
pub const TWEAKS_DIR: &str = "tweaks";
const VC_DIR: &str = "vc";
const USER_INI: &str = "OutRun2006Tweaks.user.ini";
/// The runtime's component ledger (`rea_launcher::ledger`): DXVK's
/// `d3d9.dll`, by SHA-256.
pub const LEDGER: &str = ".or-components";
/// The marker launchers before the ledger kept next to their `d3d9.dll`.
const OLD_DXVK_MARKER: &str = ".or-dxvk";
/// Present once the runtime's `outrun2006.ini` holds the player's language,
/// adapter and fog (a copy from launcher 0.1.0 was upgraded, or never was).
pub const GAME_INI_MARK: &str = ".or-game-ini";

/// The x86 VC++ 2022 runtime DLLs the mod needs, deployed app-local (the
/// officially supported way) so no installer is ever run.
pub const VC_DLLS: [&str; 3] = ["msvcp140.dll", "vcruntime140.dll", "vcomp140.dll"];

/// A minimal base INI of our own writing, used only when the packaged
/// upstream INI is missing. Sections and defaults follow the upstream
/// `OutRun2006Tweaks.ini`; comments are ours.
pub const BASE_INI: &str = concat!(
    "# OutRun2006Tweaks - https://github.com/emoose/OutRun2006Tweaks\n",
    "# Managed by OutRunLauncher; keys it owns are rewritten each run.\n\n",
    "[Performance]\nFramerateLimit = 0\nFramerateLimitMode = 0\nFramerateFastLoad = 3\nFramerateInterpolation = true\nVSync = 1\n\n",
    "[Controls]\nUseNewInput = true\nInputBackend = 0\nSteeringDeadZone = 0.2\nBypassGameSensitivity = false\nControllerHotPlug = true\nDefaultManualTransmission = false\nVibrationMode = 0\nVibrationControllerId = 0\nVibrationStrength = 7\nImpulseVibrationMode = 2\nImpulseVibrationLeftMultiplier = 0.20\nImpulseVibrationRightMultiplier = 0.20\n\n",
    "[Graphics]\nUIScalingMode = 1\nUILetterboxing = 1\nRestoreXboxBrightness = false\nSkyGlowFactor = 4\nSkyGlowTwoStep = true\nAnisotropicFiltering = 16\nReflectionResolution = 1024\nReflectionUpdateRate = 0.5\nUseHiDefCharacters = true\nTransparencySupersampling = true\nScreenEdgeCullFix = true\nDisableVehicleLODs = true\nDisableStageCulling = true\nFixZBufferPrecision = true\nCarBaseShadowOpacity = 1.0\nDrawDistanceIncrease = 0\nDrawDistanceBehind = 0\nTextureBaseFolder = textures\nSceneTextureReplacement = true\nUITextureReplacement = true\nSceneTextureExtract = false\nUITextureExtract = false\nEnableTextureCache = true\nUseNewTextureAllocator = true\n\n",
    "[Audio]\nAllowHorn = true\nAllowWAV = true\nAllowFLAC = true\n\n",
    "[CDSwitcher]\nSwitcherEnable = false\nSwitcherDisplayTitle = true\nSwitcherTitleFont = 2\nSwitcherTitleFontSizeX = 0.3\nSwitcherTitleFontSizeY = 0.5\nSwitcherTitlePositionX = 375\nSwitcherTitlePositionY = 450\nSwitcherShuffleTracks = false\n\n",
    "[Window]\nWindowedBorderless = true\nWindowPositionX = 0\nWindowPositionY = 0\nWindowedHideMouseCursor = true\nDisableDPIScaling = true\nAutoDetectResolution = true\n\n",
    "[Misc]\nEnableHollyCourse2 = 3\nSkipIntroLogos = false\nDisableCountdownTimer = false\nEnableLevelSelect = false\nRestoreJPClarissa = false\nShowOutRunMilesOnMenu = true\nAllowCharacterSelection = false\nRandomHighwayAnimSets = false\nDemonwareServerOverride = clarissa.port0.org\nProtectLoginData = true\n\n",
    "[Overlay]\nEnabled = true\n\n",
    "[Bugfixes]\nFixPegasusClopping = true\nFixRightSideBunkiAnimations = true\nFixC2CRankings = true\nPreventDESTSaveCorruption = true\nFixLensFlarePath = true\nFixIncorrectShading = true\nFixParticleRendering = true\nFixFullPedalChecks = true\nHideOnlineSigninText = false\n\n",
    "[CDTracks]\n",
    include_str!("tracks.ini"),
);

/// Copies `from` to `to` (a whole-file swap) when their bytes differ.
/// Returns true when a copy happened.
fn freshen(from: &Path, to: &Path) -> Result<bool, String> {
    let same = fs::read(from)
        .ok()
        .zip(fs::read(to).ok())
        .is_some_and(|(a, b)| a == b);
    if same {
        return Ok(false);
    }
    fsx::install_copy(from, to).map_err(|e| format!("cannot copy to {e}"))?;
    Ok(true)
}

/// Writes `bytes` to `to` (a whole-file swap) only when `to` does not already
/// hold `bytes`. Returns true when a write happened.
fn freshen_bytes(bytes: &[u8], to: &Path) -> Result<bool, String> {
    if fs::read(to).ok().as_deref() == Some(bytes) {
        return Ok(false);
    }
    fsx::install(to, bytes).map_err(|e| format!("cannot write {}: {e}", to.display()))?;
    Ok(true)
}

/// A base INI we can build on: the sections our keys live in.
fn usable_base(text: &str) -> bool {
    ["[Performance]", "[Controls]", "[Graphics]", "[CDTracks]"]
        .iter()
        .all(|section| text.contains(section))
}

/// Places everything the game needs into `runtime`. `launcher_dir` is the
/// folder holding OutRunLauncher.exe and its `tweaks/`, `vc/`, `linux/` and
/// `textures-pack/` folders. `linux` selects the DXVK install (the caller
/// decides from Wine detection).
pub fn install(
    game: &Path,
    runtime: &Path,
    launcher_dir: &Path,
    linux: bool,
    settings: &Settings,
    log: &mut dyn FnMut(&str),
) -> Result<(), String> {
    install_with_wheel(game, runtime, launcher_dir, linux, settings, false, log)
}

/// Like [`install`], additionally wiring `rea_dinput.dll` into the runtime's
/// `OR2006C2C.exe` and disabling Tweaks' SDL pad hook (`UseNewInput = false`)
/// when `wheel_shown` is `true`.
pub fn install_with_wheel(
    game: &Path,
    runtime: &Path,
    launcher_dir: &Path,
    linux: bool,
    settings: &Settings,
    wheel_shown: bool,
    log: &mut dyn FnMut(&str),
) -> Result<(), String> {
    install_for_wheel(
        game,
        runtime,
        launcher_dir,
        linux,
        settings,
        crate::wheel::Start {
            shown: wheel_shown,
            model: None,
        },
        "",
        log,
    )
}

/// Like [`install_with_wheel`], also patching `OR2006C2C.exe`'s DirectInput
/// axes, full-range separate pedal scaling, and model-aware button bindings
/// (`wheel.model` + `calibration`) when `wheel.shown` is `true` (#14).
#[allow(clippy::too_many_arguments)]
pub fn install_for_wheel(
    game: &Path,
    runtime: &Path,
    launcher_dir: &Path,
    linux: bool,
    settings: &Settings,
    wheel: crate::wheel::Start,
    calibration: &str,
    log: &mut dyn FnMut(&str),
) -> Result<(), String> {
    let wheel_shown = wheel.shown;
    let tweaks = launcher_dir.join(TWEAKS_DIR);
    for name in ["dinput8.dll", "OR2006C2C.exe"] {
        let source = tweaks.join(name);
        if !source.is_file() {
            return Err(format!(
                "OutRun2006Tweaks is missing: {}. Keep the tweaks folder next to OutRunLauncher.exe.",
                source.display()
            ));
        }
        if name == "dinput8.dll" && freshen(&source, &runtime.join(name))? {
            log(&format!("tweaks: {name} installed"));
        }
    }
    let clean_exe_src = tweaks.join("OR2006C2C.exe");
    let wheel_dll_src = tweaks.join(crate::wheel::DLL);
    if wheel_shown && wheel_dll_src.is_file() {
        if freshen(&wheel_dll_src, &runtime.join(crate::wheel::DLL))? {
            log(&format!("wheel: {} installed", crate::wheel::DLL));
        }
        let clean_bytes = fs::read(&clean_exe_src)
            .map_err(|e| format!("cannot read {}: {e}", clean_exe_src.display()))?;
        let base_bytes = match crate::wheel::patch_tweaks_exe(
            &clean_bytes,
            wheel.model,
            calibration,
        )? {
            Some(patched) => patched,
            None => {
                log(
                    "warning: tweaks/OR2006C2C.exe is not build 68ceb386; wheel binding patch skipped",
                );
                clean_bytes
            }
        };
        let imported = rea_dinput::import_into(&base_bytes)
            .map_err(|e| format!("OR2006C2C.exe can't import {} ({e})", crate::wheel::DLL))?;
        if freshen_bytes(&imported, &runtime.join("OR2006C2C.exe"))? {
            log(&format!(
                "wheel: OR2006C2C.exe configured and imports {}",
                crate::wheel::DLL
            ));
        }
    } else {
        if freshen(&clean_exe_src, &runtime.join("OR2006C2C.exe"))? {
            log("tweaks: OR2006C2C.exe installed");
        }
        if !wheel_shown {
            let _ = fs::remove_file(runtime.join(crate::wheel::DLL));
            let _ = fs::remove_file(runtime.join(rea_launcher::wheel::dinput::FILE));
        }
    }
    let lods = tweaks.join("OutRun2006Tweaks.lods.ini");
    if lods.is_file() {
        freshen(&lods, &runtime.join("OutRun2006Tweaks.lods.ini"))?;
    } else {
        // The known-bad object list is part of the mod build; running
        // without it only risks some distant geometry glitches.
        log("tweaks: OutRun2006Tweaks.lods.ini not found; draw-distance exclusions off");
    }

    // The VC++ runtime, app-local: the mod needs a 2024+ x86 redist, which
    // few machines have (most have only the x64 one).
    for name in VC_DLLS {
        let source = launcher_dir.join(VC_DIR).join(name);
        if source.is_file() && freshen(&source, &runtime.join(name))? {
            log(&format!("vc++ runtime: {name} installed"));
        }
    }

    // The mod's INI: the packaged upstream file as the base (all its
    // comments and defaults), ours only as the fallback; then our keys.
    // A base that is truncated or from another tool is replaced by ours.
    let ini_path = runtime.join("OutRun2006Tweaks.ini");
    let mut base = fs::read_to_string(&ini_path).unwrap_or_default();
    let usable = ["[Performance]", "[Controls]", "[Graphics]", "[CDTracks]"]
        .iter()
        .all(|section| base.contains(section));
    if !usable {
        base = match fs::read_to_string(tweaks.join("OutRun2006Tweaks.ini")) {
            Ok(packaged) if usable_base(&packaged) => packaged,
            _ => BASE_INI.into(),
        };
    }
    let pack = hd_texture_base(settings, launcher_dir, log);
    let ini = tweaks_ini_for_wheel(&base, settings, pack.as_deref(), linux, wheel_shown);
    fsx::install(&ini_path, ini.to_bytes()).map_err(|e| format!("cannot write {e}"))?;
    reset_overlay_keys(&runtime.join(USER_INI), log)?;

    // The game's own settings: the runtime's copy (else the game folder's)
    // with the video keys set; the language and the rest stay the game's.
    // Compared with the runtime's own copy: when it has none, the game
    // folder's may already hold the same text, and it is still written.
    let game_ini = runtime.join("outrun2006.ini");
    let current = fs::read_to_string(&game_ini).ok();
    let games = || {
        rea_launcher::paths::find_ignoring_case(game, "outrun2006.ini")
            .and_then(|path| fs::read_to_string(path).ok())
    };
    // A runtime copy launcher 0.1.0 wrote has its language, adapter and fog
    // reset; they come from the game folder's copy, once (the mark).
    let mark = runtime.join(GAME_INI_MARK);
    let existing = match current.clone() {
        Some(text) if !mark.is_file() && config::outrun2006_ini_from_v010(&text) => match games() {
            Some(games) => {
                log("outrun2006.ini: language, adapter and fog taken from the game folder");
                Some(config::outrun2006_ini_upgrade(&text, &games))
            }
            None => Some(text),
        },
        Some(text) => Some(text),
        None => games(),
    };
    let text = settings.outrun2006_ini(existing.as_deref());
    if current.as_deref() != Some(text.as_str()) {
        fsx::install(&game_ini, text).map_err(|e| format!("cannot write {e}"))?;
    }
    if !mark.is_file() {
        fsx::write_atomic(&mark, "").map_err(|e| format!("cannot write {e}"))?;
    }

    install_dxvk(game, runtime, launcher_dir, linux, log)?;

    if settings.soundtrack_fix.unwrap_or(true) {
        match soundtrack::apply(runtime, launcher_dir) {
            soundtrack::Applied::Fixed => log("soundtrack: Rush a Difficulty restored"),
            soundtrack::Applied::AlreadyFixed => {}
            soundtrack::Applied::NoTool(what) => log(&format!(
                "warning: soundtrack fix skipped, {what} not found"
            )),
            soundtrack::Applied::Failed(e) => log(&format!("warning: soundtrack fix failed: {e}")),
        }
    } else {
        match soundtrack::restore(runtime) {
            Ok(true) => log("soundtrack: original Rush a Difficulty restored"),
            Ok(false) => {}
            Err(e) => log(&format!("warning: soundtrack restore failed: {e}")),
        }
    }
    Ok(())
}

/// What `--check` finds missing beside the launcher: errors stop the game
/// (the Tweaks files; DXVK under Wine), warnings don't (the VC++ runtime,
/// the draw-distance list, the soundtrack fix).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Components {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Checks the folders the package ships next to OutRunLauncher.exe.
pub fn check_components(launcher_dir: &Path, wine: bool) -> Components {
    let mut found = Components::default();
    let mut need = |rel: &str, required: bool, what: &str| {
        let path = launcher_dir.join(rel);
        if !path.is_file() {
            let line = format!("{what} is missing: {}", path.display());
            if required {
                found.errors.push(line);
            } else {
                found.warnings.push(line);
            }
        }
    };
    need("tweaks/dinput8.dll", true, "OutRun2006Tweaks");
    need(
        "tweaks/OR2006C2C.exe",
        true,
        "OutRun2006Tweaks' replacement EXE",
    );
    need(
        "tweaks/OutRun2006Tweaks.lods.ini",
        false,
        "the draw-distance exclusions",
    );
    for dll in VC_DLLS {
        need(&format!("{VC_DIR}/{dll}"), false, "the VC++ runtime");
    }
    if wine {
        need("linux/d3d9.dll", true, "DXVK");
    }
    need(
        "soundtrack/14_Rush_a_Difficulty_1989.ogg.vcdiff",
        false,
        "the soundtrack fix",
    );
    found
}

/// DXVK serves the game's Direct3D 9 on Linux; on Windows the real D3D9
/// does (a `d3d9.dll` of ours from an earlier Linux run is taken out).
/// Taking it out never brings the game folder's own `d3d9.dll` back:
/// repacks ship SpecialK's there, which would hijack Direct3D on Windows
/// (`Ledger::take_out_keep_game`).
fn install_dxvk(
    game: &Path,
    runtime: &Path,
    launcher_dir: &Path,
    linux: bool,
    log: &mut dyn FnMut(&str),
) -> Result<(), String> {
    let destination = runtime.join("d3d9.dll");
    // A runtime from before the ledger: its marker says the d3d9.dll is ours.
    let old_marker = runtime.join(OLD_DXVK_MARKER);
    if old_marker.is_file() {
        let _ = fs::remove_file(&destination);
        let _ = fs::remove_file(&old_marker);
    }
    let mut ledger = Ledger::load(game, runtime, LEDGER);
    let failed = |e: std::io::Error| format!("DXVK: {e}");
    if !linux {
        if ledger.take_out_keep_game("d3d9.dll", &[]).map_err(failed)? == Outcome::Restored {
            log("dxvk: removed (running on Windows)");
        }
        return Ok(());
    }
    let source = launcher_dir.join("linux").join("d3d9.dll");
    let bytes = fs::read(&source).map_err(|_| {
        format!(
            "DXVK is missing: {}. Keep the linux folder next to OutRunLauncher.exe.",
            source.display()
        )
    })?;
    if fs::read(&destination).is_ok_and(|now| now == bytes)
        && ledger.owns("d3d9.dll", &[]).map_err(failed)?
    {
        return Ok(());
    }
    match ledger.install("d3d9.dll", &bytes, &[]).map_err(failed)? {
        Outcome::NotOurs => {
            log("dxvk: the runtime's d3d9.dll is not the launcher's; left as it is")
        }
        _ => log("dxvk: installed"),
    }
    Ok(())
}

/// The folder Tweaks should read HD textures from (`TextureBaseFolder`,
/// which holds `load`), for a pack unzipped anywhere: the folder it was
/// unzipped to (`textures/load` inside), its `textures` folder, or `load`
/// itself. None when it holds no `load` folder.
pub fn texture_base(source: &Path) -> Option<PathBuf> {
    if source.join("textures").join("load").is_dir() {
        Some(source.join("textures"))
    } else if source.join("load").is_dir() {
        Some(source.to_path_buf())
    } else if source.is_dir()
        && source
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case("load"))
    {
        source.parent().map(Path::to_path_buf)
    } else {
        None
    }
}

/// The HD pack's base folder when it is on and found; a missing pack is
/// logged and the game starts with its own textures.
fn hd_texture_base(
    settings: &Settings,
    launcher_dir: &Path,
    log: &mut dyn FnMut(&str),
) -> Option<PathBuf> {
    let source = settings.hd_textures_source(launcher_dir)?;
    let base = texture_base(&source);
    match &base {
        Some(base) => log(&format!("hd textures: {}", base.display())),
        None => log(&format!(
            "warning: hd textures are on but {} holds no textures\\load folder; download the pack in the settings window's HD Pack tab (or with --download-hd-pack), or choose the folder of your copy there",
            source.display()
        )),
    }
    base
}

/// `OutRun2006Tweaks.ini` from `base` with the launcher's keys: the
/// settings, the HD pack's folder (`pack`, from `texture_base`) and the
/// input API, which follows the platform (`wine`) unless one was chosen.
pub fn tweaks_ini(base: &str, settings: &Settings, pack: Option<&Path>, wine: bool) -> Ini {
    tweaks_ini_for_wheel(base, settings, pack, wine, false)
}

/// Like [`tweaks_ini`], setting `[Controls] UseNewInput = false` and
/// `ControllerHotPlug = false` when the virtual DirectInput wheel layer
/// (`rea_dinput.dll`) is active.
pub fn tweaks_ini_for_wheel(
    base: &str,
    settings: &Settings,
    pack: Option<&Path>,
    wine: bool,
    wheel_shown: bool,
) -> Ini {
    let mut ini = Ini::parse(base);
    settings.tweak(&mut ini);
    texture_keys(&mut ini, pack);
    let backend = settings.backend_on(wine).ini().to_string();
    ini.set("Controls", "InputBackend", &backend);
    if wheel_shown {
        ini.set("Controls", "UseNewInput", "false");
        ini.set("Controls", "ControllerHotPlug", "false");
    }
    ini
}

/// The (section, key) pairs the launcher writes to `OutRun2006Tweaks.ini`.
fn owned_keys() -> Vec<(String, String)> {
    let mut ini = Ini::parse("");
    Settings::default().tweak(&mut ini);
    texture_keys(&mut ini, None);
    ini.section_keys()
}

/// Tweaks reads `OutRun2006Tweaks.user.ini` over the main file (the F11
/// overlay saves there), so the launcher's own keys are dropped from it
/// and its settings win; the overlay's other choices stay.
fn reset_overlay_keys(user_ini: &Path, log: &mut dyn FnMut(&str)) -> Result<(), String> {
    let Ok(text) = fs::read_to_string(user_ini) else {
        return Ok(());
    };
    let mut cleaned = Ini::parse(&text);
    let removed = owned_keys()
        .iter()
        .filter(|(section, key)| cleaned.remove(section, key))
        .count();
    if removed > 0 {
        fsx::install(user_ini, cleaned.to_bytes()).map_err(|e| format!("cannot write {e}"))?;
        log(&format!(
            "tweaks: {removed} overlay settings the launcher owns were reset"
        ));
    }
    Ok(())
}

/// Points Tweaks at the HD pack where it was unzipped (no copy), or turns
/// texture replacement off when no pack is active. Tweaks' background
/// `EnableTextureCache` prefetcher (`LoadXmtsetObject_Step1/Step3` in
/// `hooks_textures.cpp`) spawns a detached worker thread that locks `mtx1`
/// while main-thread lookups lock `mtx2` on the same `FileDataCache` map and
/// LRU list, stalling stage streaming forever when the worker races or runs
/// out of 32-bit address space (issue #10). Keeping `EnableTextureCache =
/// false` still loads and caches replacement DDS files synchronously on the
/// main thread when a pack is enabled.
pub fn texture_keys(ini: &mut Ini, pack: Option<&Path>) {
    let active = if pack.is_some() { "true" } else { "false" };
    let folder = pack.map_or_else(|| "textures".to_string(), |p| p.display().to_string());
    ini.set("Graphics", "TextureBaseFolder", &folder);
    ini.set("Graphics", "SceneTextureReplacement", active);
    ini.set("Graphics", "UITextureReplacement", active);
    ini.set("Graphics", "EnableTextureCache", "false");
    ini.set("Misc", "RestoreJPClarissa", active);
}

/// The DLL overrides the game needs under Wine: the mod's `dinput8.dll`
/// and DXVK's `d3d9.dll` load as native, and Wine's Mono and Gecko stay
/// away (no download prompts).
pub const WINE_OVERRIDES: &str = "dinput8=n,b;d3d9=n,b;mscoree,mshtml=d";

/// The launcher's record of the `outrun2006.ini` values it wrote over the
/// game's (`rea_launcher::ini::Owned`), in the runtime copy.
pub const GAME_INI_OWNED: &str = ".or-game-ini-owned";

/// What [`fix_adapter`] did to `DX/ADAPTER`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterFix {
    /// Valid, or nothing to judge it by: the game's value stays.
    Kept,
    /// It named an adapter that isn't attached (index `was`): now 0, the
    /// first one, so Direct3D can start.
    Reset { was: u32 },
    /// The player's adapter is attached again: their value is back.
    Restored,
}

/// The game's `DX/ADAPTER` against the `attached` display adapters (owner
/// decision 2026-11-02): an index past them stops the game with "Direct3D
/// can't be set up" (DXVK under or-play shows it one GPU), so it becomes 0,
/// recorded in `owned` so the player's value returns once that adapter is
/// back. A valid index, a value that isn't a number, or no count (0) is
/// left alone.
pub fn fix_adapter(
    ini: &mut Ini,
    owned: &mut rea_launcher::ini::Owned,
    attached: usize,
) -> AdapterFix {
    use rea_launcher::ini::{Released, release, set_owned};
    const KEY: &str = "DX/ADAPTER";
    if attached == 0 {
        return AdapterFix::Kept;
    }
    let released =
        owned.written("", KEY).is_some() && release(ini, owned, "", KEY) == Released::Restored;
    match ini.get("", KEY).and_then(|v| v.trim().parse::<u32>().ok()) {
        Some(index) if index as usize >= attached => {
            set_owned(ini, owned, "", KEY, "0");
            AdapterFix::Reset { was: index }
        }
        _ if released => AdapterFix::Restored,
        _ => AdapterFix::Kept,
    }
}

/// [`fix_adapter`] on the runtime's `outrun2006.ini`, logging a reset.
pub fn check_adapter(
    runtime: &Path,
    attached: usize,
    log: &mut dyn FnMut(&str),
) -> Result<(), String> {
    let path = runtime.join("outrun2006.ini");
    let Ok(text) = fs::read_to_string(&path) else {
        return Ok(());
    };
    let ledger = runtime.join(GAME_INI_OWNED);
    let mut owned = rea_launcher::ini::Owned::load(&ledger).map_err(|e| e.to_string())?;
    let mut ini = Ini::parse(&text);
    let fix = fix_adapter(&mut ini, &mut owned, attached);
    match fix {
        AdapterFix::Kept => {}
        AdapterFix::Reset { was } => log(&format!(
            "warning: outrun2006.ini: DX/ADAPTER = {was} but only {attached} display adapter(s) attached; using 0 (your value returns when that adapter is back)"
        )),
        AdapterFix::Restored => {
            log("outrun2006.ini: DX/ADAPTER is yours again (that adapter is back)")
        }
    }
    if let Some(new) = ini.to_text().filter(|new| *new != text) {
        fsx::install(&path, new).map_err(|e| format!("cannot write {e}"))?;
    }
    owned.save(&ledger).map_err(|e| e.to_string())
}

/// How Wine loads each of [`app_dll_overrides`]: the bundled copy, else
/// Wine's (`rea_launcher_win32::wine::DllMode::NativeThenBuiltin`).
pub const APP_DLL_MODE: &str = "native,builtin";

/// The bundled DLLs Wine also ships, by the names Wine's overrides use:
/// the mod's `dinput8`, DXVK's `d3d9` and the VC++ runtime ([`VC_DLLS`]).
/// Under Wine they load as the runtime copy's (`native,builtin`) through
/// Wine's per-program key for the game's EXE
/// (`rea_launcher_win32::wine::app_dll_overrides`): Wine ignores a
/// `WINEDLLOVERRIDES` in the game's environment block, so without the key
/// a launcher started by plain Proton got Wine's own VC++ runtime.
pub fn app_dll_overrides(wine: bool) -> Vec<&'static str> {
    if !wine {
        return Vec::new();
    }
    let mut dlls = vec!["dinput8", "d3d9"];
    dlls.extend(VC_DLLS.iter().map(|dll| dll.trim_end_matches(".dll")));
    dlls
}

/// `WINEDLLOVERRIDES` for the game: our rules first, then the player's
/// own, minus their rules for the DLLs ours cover (Wine doesn't promise
/// which of two rules for one DLL wins). Everything else they set is kept.
pub fn wine_overrides(existing: Option<&str>) -> String {
    rea_launcher::wine::merge_dll_overrides(WINE_OVERRIDES, existing)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("or-tweaks-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    /// A launcher folder with a fake tweaks build and VC runtime.
    fn launcher(at: &Path) -> std::path::PathBuf {
        let dir = at.join("launcher");
        fs::create_dir_all(dir.join(TWEAKS_DIR)).unwrap();
        fs::create_dir_all(dir.join(VC_DIR)).unwrap();
        fs::write(dir.join(TWEAKS_DIR).join("dinput8.dll"), b"dll").unwrap();
        fs::write(dir.join(TWEAKS_DIR).join("OR2006C2C.exe"), b"exe").unwrap();
        fs::write(dir.join(TWEAKS_DIR).join("OutRun2006Tweaks.ini"), "[Performance]\nFramerateLimit = 0\n\n[CDTracks]\n01_Splash_wave.ogg = Splash Wave\nLast_Wave.ogg = Last Wave\n").unwrap();
        fs::write(
            dir.join(TWEAKS_DIR).join("OutRun2006Tweaks.lods.ini"),
            "[Stage 0]\n",
        )
        .unwrap();
        for dll in VC_DLLS {
            fs::write(dir.join(VC_DIR).join(dll), b"vc").unwrap();
        }
        dir
    }

    #[test]
    fn installs_and_is_idempotent() {
        let at = temp("install");
        let launcher_dir = launcher(&at);
        let runtime = at.join("runtime");
        fs::create_dir_all(&runtime).unwrap();
        let mut lines = Vec::new();
        let mut log = |line: &str| lines.push(line.to_string());

        install(
            &at.join("game"),
            &runtime,
            &launcher_dir,
            false,
            &Settings::default(),
            &mut log,
        )
        .unwrap();
        assert!(runtime.join("OR2006C2C.exe").is_file());
        assert!(runtime.join("dinput8.dll").is_file());
        assert!(runtime.join("msvcp140.dll").is_file());
        assert!(runtime.join("OutRun2006Tweaks.ini").is_file());
        assert!(runtime.join("outrun2006.ini").is_file());
        let ini = fs::read_to_string(runtime.join("OutRun2006Tweaks.ini")).unwrap();
        assert!(ini.contains("FramerateLimit = 60"));
        assert!(ini.contains("01_Splash_wave.ogg"));
        assert!(
            ini.contains("[Bugfixes]"),
            "falls back to sections the base lacked"
        );
        assert_eq!(
            fs::read_to_string(runtime.join("outrun2006.ini")).unwrap(),
            Settings::default().outrun2006_ini(None)
        );

        // A second run changes nothing and reports nothing.
        drop(log);
        let mut log = |line: &str| println!("{line}");
        let mut second = Vec::new();
        {
            let mut log = |line: &str| second.push(line.to_string());
            install(
                &at.join("game"),
                &runtime,
                &launcher_dir,
                false,
                &Settings::default(),
                &mut log,
            )
            .unwrap();
        }
        assert!(second.is_empty(), "{second:?}");

        // Changing a setting rewrites only the INI keys.
        let tuned = Settings::parse_file("fps_limit = unlimited\ndraw_distance = 8\n").0;
        install(
            &at.join("game"),
            &runtime,
            &launcher_dir,
            false,
            &tuned,
            &mut log,
        )
        .unwrap();
        let ini = fs::read_to_string(runtime.join("OutRun2006Tweaks.ini")).unwrap();
        assert!(ini.contains("FramerateLimit = 0"));
        assert!(ini.contains("FramerateInterpolation = true"));
        assert!(ini.contains("DrawDistanceIncrease = 8"));

        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn the_games_language_survives_in_outrun2006_ini() {
        let at = temp("gameini");
        let launcher_dir = launcher(&at);
        let game = at.join("game");
        fs::create_dir_all(&game).unwrap();
        fs::write(
            game.join("OUTRUN2006.INI"),
            "DX/ADAPTER = 0\nDX/RES/WIDTH = 800\nDX/RES/HEIGHT = 600\nDX/ANTIALIASING = 0\nDX/FOG = 1\nLANGUAGE = 2\nDX/WINDOWED = 0\n",
        )
        .unwrap();
        let runtime = at.join("runtime");
        fs::create_dir_all(&runtime).unwrap();
        let s = Settings::parse_file("resolution = 1920x1080\n").0;
        install(&game, &runtime, &launcher_dir, false, &s, &mut |_| {}).unwrap();
        let ini = || fs::read_to_string(runtime.join("outrun2006.ini")).unwrap();
        assert!(ini().contains("LANGUAGE = 2"), "{}", ini());
        assert!(ini().contains("DX/RES/WIDTH = 1920") && ini().contains("DX/WINDOWED = 1"));
        // The player picks another language in the game; it stays.
        fs::write(
            runtime.join("outrun2006.ini"),
            ini().replace("LANGUAGE = 2", "LANGUAGE = 4"),
        )
        .unwrap();
        install(&game, &runtime, &launcher_dir, false, &s, &mut |_| {}).unwrap();
        assert!(ini().contains("LANGUAGE = 4"));
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn a_runtime_without_outrun2006_ini_gets_one() {
        // The game folder's copy already holds what the launcher would
        // write: the runtime must still get its own copy.
        let at = temp("gameini-same");
        let launcher_dir = launcher(&at);
        let game = at.join("game");
        fs::create_dir_all(&game).unwrap();
        let s = Settings::default();
        let games = s.outrun2006_ini(Some(
            "DX/ADAPTER = 0\nDX/RES/WIDTH = 800\nDX/RES/HEIGHT = 600\nDX/ANTIALIASING = 0\nDX/FOG = 1\nLANGUAGE = 2\nDX/WINDOWED = 1\n",
        ));
        fs::write(game.join("outrun2006.ini"), &games).unwrap();
        let runtime = at.join("runtime");
        fs::create_dir_all(&runtime).unwrap();
        install(&game, &runtime, &launcher_dir, false, &s, &mut |_| {}).unwrap();
        assert_eq!(
            fs::read_to_string(runtime.join("outrun2006.ini")).ok(),
            Some(games)
        );
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn a_runtime_from_v010_takes_the_games_language_once() {
        let at = temp("gameini-v010");
        let launcher_dir = launcher(&at);
        let game = at.join("game");
        fs::create_dir_all(&game).unwrap();
        fs::write(
            game.join("outrun2006.ini"),
            "DX/ADAPTER = 1\r\nDX/RES/WIDTH = 800\r\nDX/RES/HEIGHT = 600\r\nDX/ANTIALIASING = 0\r\nDX/FOG = 0\r\nLANGUAGE = 3\r\nDX/WINDOWED = 0\r\n",
        )
        .unwrap();
        let runtime = at.join("runtime");
        fs::create_dir_all(&runtime).unwrap();
        // What 0.1.0 wrote on every start.
        let s = Settings::parse_file("resolution = 1920x1080\n").0;
        fs::write(
            runtime.join("outrun2006.ini"),
            "DX/ADAPTER = 0\nDX/RES/WIDTH = 1920\nDX/RES/HEIGHT = 1080\nDX/ANTIALIASING = 0\nDX/FOG = 1\nLANGUAGE = 0\nDX/WINDOWED = 1\n",
        )
        .unwrap();
        let mut lines = Vec::new();
        install(&game, &runtime, &launcher_dir, false, &s, &mut |l| {
            lines.push(l.to_string())
        })
        .unwrap();
        let ini = || fs::read_to_string(runtime.join("outrun2006.ini")).unwrap();
        assert_eq!(
            ini(),
            "DX/ADAPTER = 1\nDX/RES/WIDTH = 1920\nDX/RES/HEIGHT = 1080\nDX/ANTIALIASING = 0\nDX/FOG = 0\nLANGUAGE = 3\nDX/WINDOWED = 1\n"
        );
        assert!(
            lines
                .iter()
                .any(|l| l.contains("taken from the game folder"))
        );
        // Only once: the player then picks English, adapter 0 and fog on
        // in the game, which looks like 0.1.0's file again; it stays.
        let english = "DX/ADAPTER = 0\nDX/RES/WIDTH = 1920\nDX/RES/HEIGHT = 1080\nDX/ANTIALIASING = 0\nDX/FOG = 1\nLANGUAGE = 0\nDX/WINDOWED = 1\n";
        fs::write(runtime.join("outrun2006.ini"), english).unwrap();
        install(&game, &runtime, &launcher_dir, false, &s, &mut |_| {}).unwrap();
        assert_eq!(ini(), english);
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn a_new_runtime_is_marked_and_never_upgraded() {
        // No game copy: the seed (which looks like 0.1.0's) is the player's
        // from the first start on.
        let at = temp("gameini-mark");
        let launcher_dir = launcher(&at);
        let runtime = at.join("runtime");
        fs::create_dir_all(&runtime).unwrap();
        let game = at.join("game");
        fs::create_dir_all(&game).unwrap();
        let s = Settings::default();
        install(&game, &runtime, &launcher_dir, false, &s, &mut |_| {}).unwrap();
        assert!(runtime.join(GAME_INI_MARK).is_file());
        fs::write(game.join("outrun2006.ini"), "LANGUAGE = 3\n").unwrap();
        install(&game, &runtime, &launcher_dir, false, &s, &mut |_| {}).unwrap();
        assert_eq!(
            fs::read_to_string(runtime.join("outrun2006.ini")).unwrap(),
            s.outrun2006_ini(None)
        );
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn launcher_keys_win_over_the_overlay_file() {
        let at = temp("overlay");
        let launcher_dir = launcher(&at);
        let runtime = at.join("runtime");
        fs::create_dir_all(&runtime).unwrap();
        let user = runtime.join(USER_INI);
        fs::write(
            &user,
            "# overlay\n[Performance]\nFramerateLimit = 144\n\n[Overlay]\nEnabled = false\n\n[Graphics]\nSkyGlowFactor = 0\nEnableTextureCache = true\nSceneTextureReplacement = true\nUIScalingMode = 2\n",
        )
        .unwrap();
        let mut lines = Vec::new();
        let mut log = |line: &str| lines.push(line.to_string());
        install(
            &at.join("game"),
            &runtime,
            &launcher_dir,
            false,
            &Settings::default(),
            &mut log,
        )
        .unwrap();
        let text = fs::read_to_string(&user).unwrap();
        assert!(!text.contains("FramerateLimit"));
        assert!(!text.contains("SkyGlowFactor"));
        assert!(!text.contains("EnableTextureCache"));
        assert!(!text.contains("SceneTextureReplacement"));
        assert!(text.contains("# overlay"));
        assert!(text.contains("Enabled = false"));
        assert!(text.contains("UIScalingMode = 2"));
        assert!(
            lines
                .iter()
                .any(|l| l == "tweaks: 4 overlay settings the launcher owns were reset")
        );
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn missing_tweaks_is_an_error() {
        let at = temp("missing");
        let runtime = at.join("runtime");
        fs::create_dir_all(&runtime).unwrap();
        let err = install(
            &at.join("game"),
            &runtime,
            &at,
            false,
            &Settings::default(),
            &mut |_| {},
        )
        .unwrap_err();
        assert!(err.contains("tweaks"), "{err}");
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn dxvk_never_brings_the_games_d3d9_back_and_reads_the_old_marker() {
        let at = temp("dxvk-ledger");
        let launcher_dir = launcher(&at);
        fs::create_dir_all(launcher_dir.join("linux")).unwrap();
        fs::write(launcher_dir.join("linux").join("d3d9.dll"), b"dxvk 2").unwrap();
        // A repack's SpecialK in the game folder.
        let game = at.join("game");
        fs::create_dir_all(&game).unwrap();
        fs::write(game.join("d3d9.dll"), b"specialk").unwrap();
        // A runtime from before the ledger: an older DXVK and its marker.
        let runtime = at.join("runtime");
        fs::create_dir_all(&runtime).unwrap();
        fs::write(runtime.join("d3d9.dll"), b"dxvk 1").unwrap();
        fs::write(runtime.join(OLD_DXVK_MARKER), b"").unwrap();
        let mut log = |_line: &str| {};
        let run = |linux: bool, log: &mut dyn FnMut(&str)| {
            install(
                &game,
                &runtime,
                &launcher_dir,
                linux,
                &Settings::default(),
                log,
            )
            .unwrap()
        };

        run(true, &mut log);
        assert_eq!(fs::read(runtime.join("d3d9.dll")).unwrap(), b"dxvk 2");
        assert!(!runtime.join(OLD_DXVK_MARKER).exists());

        run(false, &mut log);
        assert!(
            !runtime.join("d3d9.dll").exists(),
            "SpecialK must not come back"
        );

        // A d3d9.dll that is not the launcher's stays on Windows too.
        fs::write(runtime.join("d3d9.dll"), b"the player's").unwrap();
        run(false, &mut log);
        assert_eq!(fs::read(runtime.join("d3d9.dll")).unwrap(), b"the player's");
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn dxvk_follows_the_platform() {
        let at = temp("dxvk");
        let launcher_dir = launcher(&at);
        fs::create_dir_all(launcher_dir.join("linux")).unwrap();
        fs::write(launcher_dir.join("linux").join("d3d9.dll"), b"dxvk").unwrap();
        let runtime = at.join("runtime");
        fs::create_dir_all(&runtime).unwrap();
        let mut log = |_line: &str| {};

        install(
            &at.join("game"),
            &runtime,
            &launcher_dir,
            true,
            &Settings::default(),
            &mut log,
        )
        .unwrap();
        assert_eq!(fs::read(runtime.join("d3d9.dll")).unwrap(), b"dxvk");
        assert!(
            Ledger::load(&at.join("game"), &runtime, LEDGER)
                .owns("d3d9.dll", &[])
                .unwrap()
        );

        // Moving the same runtime to Windows removes it again.
        install(
            &at.join("game"),
            &runtime,
            &launcher_dir,
            false,
            &Settings::default(),
            &mut log,
        )
        .unwrap();
        assert!(!runtime.join("d3d9.dll").exists());
        assert_eq!(
            Ledger::load(&at.join("game"), &runtime, LEDGER)
                .names()
                .count(),
            0
        );

        // Without the linux folder it is an error on Linux only.
        fs::remove_file(launcher_dir.join("linux").join("d3d9.dll")).unwrap();
        assert!(
            install(
                &at.join("game"),
                &runtime,
                &launcher_dir,
                true,
                &Settings::default(),
                &mut log
            )
            .is_err()
        );
        assert!(
            install(
                &at.join("game"),
                &runtime,
                &launcher_dir,
                false,
                &Settings::default(),
                &mut log
            )
            .is_ok()
        );
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn the_hd_pack_is_read_where_it_was_unzipped() {
        let at = temp("textures");
        let launcher_dir = launcher(&at);
        let runtime = at.join("runtime");
        fs::create_dir_all(&runtime).unwrap();
        let ini =
            |runtime: &Path| fs::read_to_string(runtime.join("OutRun2006Tweaks.ini")).unwrap();

        // The zip as published: textures/load inside the folder chosen.
        let unzipped = at.join("OR2-HD-GUI");
        fs::create_dir_all(unzipped.join("textures/load/spr_a")).unwrap();
        assert_eq!(texture_base(&unzipped), Some(unzipped.join("textures")));
        assert_eq!(
            texture_base(&unzipped.join("textures")),
            Some(unzipped.join("textures"))
        );
        assert_eq!(
            texture_base(&unzipped.join("textures/load")),
            Some(unzipped.join("textures"))
        );
        assert_eq!(texture_base(&at.join("nope")), None);

        let mut lines = Vec::new();
        let mut log = |line: &str| lines.push(line.to_string());
        let mut s = Settings::parse_file("hd_textures = on\n").0;
        s.hd_textures_folder = Some(unzipped.clone());
        install(
            &at.join("game"),
            &runtime,
            &launcher_dir,
            false,
            &s,
            &mut log,
        )
        .unwrap();
        let tuned = ini(&runtime);
        assert!(tuned.contains(&format!(
            "TextureBaseFolder = {}",
            unzipped.join("textures").display()
        )));
        assert!(tuned.contains("SceneTextureReplacement = true"));
        assert!(tuned.contains("UITextureReplacement = true"));
        assert!(tuned.contains("EnableTextureCache = false"));
        assert!(tuned.contains("RestoreJPClarissa = true"));
        // Nothing is copied into the runtime.
        assert!(!runtime.join("textures").exists());

        // Off: the game's own textures folder, and replacement hooks off.
        s.hd_textures = Some(false);
        install(
            &at.join("game"),
            &runtime,
            &launcher_dir,
            false,
            &s,
            &mut log,
        )
        .unwrap();
        assert!(ini(&runtime).contains("TextureBaseFolder = textures"));
        assert!(ini(&runtime).contains("SceneTextureReplacement = false"));
        assert!(ini(&runtime).contains("UITextureReplacement = false"));
        assert!(ini(&runtime).contains("EnableTextureCache = false"));
        assert!(ini(&runtime).contains("RestoreJPClarissa = false"));

        // On without a pack: a warning, replacement hooks off, and the game still starts.
        s.hd_textures = Some(true);
        s.hd_textures_folder = Some(at.join("nope"));
        install(
            &at.join("game"),
            &runtime,
            &launcher_dir,
            false,
            &s,
            &mut log,
        )
        .unwrap();
        assert!(ini(&runtime).contains("TextureBaseFolder = textures"));
        assert!(ini(&runtime).contains("SceneTextureReplacement = false"));
        assert!(ini(&runtime).contains("UITextureReplacement = false"));
        assert!(lines.iter().any(|l| l.starts_with("warning: hd textures")));

        // No folder chosen: textures-pack next to the launcher.
        fs::create_dir_all(launcher_dir.join("textures-pack/load")).unwrap();
        s.hd_textures_folder = None;
        let mut quiet = |_: &str| {};
        install(
            &at.join("game"),
            &runtime,
            &launcher_dir,
            false,
            &s,
            &mut quiet,
        )
        .unwrap();
        assert!(ini(&runtime).contains(&format!(
            "TextureBaseFolder = {}",
            launcher_dir.join("textures-pack").display()
        )));
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn portable_relative_hd_textures_folder_writes_absolute_texture_base_for_runtime() {
        let at = temp("hdpack-portable");
        let launcher_dir = launcher(&at);
        let runtime = launcher_dir.join("data/OutRun2006");
        let pack = launcher_dir.join("data/hd-pack/OR2-HD-GUI-v0.26.09a");
        fs::create_dir_all(&runtime).unwrap();
        fs::create_dir_all(pack.join("textures/load")).unwrap();
        fs::create_dir_all(at.join("game")).unwrap();

        let s = Settings::parse_file(
            "hd_textures = on\nhd_textures_folder = data\\hd-pack\\OR2-HD-GUI-v0.26.09a\n",
        )
        .0;
        let mut lines = Vec::new();
        let mut log = |line: &str| lines.push(line.to_string());
        install(
            &at.join("game"),
            &runtime,
            &launcher_dir,
            false,
            &s,
            &mut log,
        )
        .unwrap();
        let expected = pack.join("textures");
        let tweaks_text = fs::read_to_string(runtime.join("OutRun2006Tweaks.ini")).unwrap();
        let parsed = Ini::parse(&tweaks_text);
        let written = PathBuf::from(parsed.get("Graphics", "TextureBaseFolder").unwrap());
        assert!(
            written.is_absolute(),
            "TextureBaseFolder must be absolute so OR2006C2C.exe running in runtime_dir finds it, got: {}",
            written.display()
        );
        assert_eq!(written, expected);
        assert!(written.join("load").is_dir());
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn check_names_what_the_package_lacks() {
        let at = temp("check");
        let dir = launcher(&at);
        let ok = check_components(&dir, false);
        assert!(ok.errors.is_empty(), "{ok:?}");
        assert_eq!(ok.warnings.len(), 1, "only the soundtrack fix: {ok:?}");
        let wine = check_components(&dir, true);
        assert!(wine.errors[0].starts_with("DXVK is missing"), "{wine:?}");
        fs::remove_file(dir.join(TWEAKS_DIR).join("dinput8.dll")).unwrap();
        fs::remove_file(dir.join(VC_DIR).join("vcomp140.dll")).unwrap();
        let broken = check_components(&dir, false);
        assert!(broken.errors[0].starts_with("OutRun2006Tweaks is missing"));
        assert!(broken.warnings.iter().any(|w| w.contains("vcomp140.dll")));
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn base_ini_covers_our_sections() {
        let s = Settings::default();
        let tuned = s.apply_tweaks(BASE_INI);
        for section in [
            "Performance",
            "Controls",
            "Graphics",
            "Audio",
            "CDSwitcher",
            "Window",
            "Misc",
            "Overlay",
            "Bugfixes",
            "CDTracks",
        ] {
            assert!(tuned.contains(&format!("[{section}]")), "{section} missing");
        }
        assert!(tuned.contains("01_Splash_wave.ogg"));
    }

    #[test]
    fn the_input_api_follows_the_platform_unless_chosen() {
        let at = temp("backend");
        let launcher_dir = launcher(&at);
        let runtime = at.join("runtime");
        fs::create_dir_all(&runtime).unwrap();
        fs::create_dir_all(launcher_dir.join("linux")).unwrap();
        fs::write(launcher_dir.join("linux").join("d3d9.dll"), b"dxvk").unwrap();
        let backend = |runtime: &Path| {
            Ini::parse(&fs::read_to_string(runtime.join("OutRun2006Tweaks.ini")).unwrap())
                .get("Controls", "InputBackend")
                .map(str::to_owned)
        };
        let mut quiet = |_: &str| {};
        let unset = Settings::default();
        install(
            &at.join("game"),
            &runtime,
            &launcher_dir,
            true,
            &unset,
            &mut quiet,
        )
        .unwrap();
        assert_eq!(backend(&runtime).as_deref(), Some("3"), "XInput under Wine");
        install(
            &at.join("game"),
            &runtime,
            &launcher_dir,
            false,
            &unset,
            &mut quiet,
        )
        .unwrap();
        assert_eq!(backend(&runtime).as_deref(), Some("0"), "WGI on Windows");
        let chosen = Settings::parse_file("input_backend = dinput\n").0;
        install(
            &at.join("game"),
            &runtime,
            &launcher_dir,
            true,
            &chosen,
            &mut quiet,
        )
        .unwrap();
        assert_eq!(backend(&runtime).as_deref(), Some("2"), "a choice wins");
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn wine_overrides_put_ours_first_and_drop_conflicting_rules() {
        assert_eq!(wine_overrides(None), WINE_OVERRIDES);
        assert_eq!(wine_overrides(Some("")), WINE_OVERRIDES);
        assert_eq!(
            wine_overrides(Some(
                "DINPUT8=b;xinput1_3=n,b;d3d9,d3d11=b;MSCOREE,mshtml=;winemenubuilder.exe=d"
            )),
            format!("{WINE_OVERRIDES};xinput1_3=n,b;d3d11=b;winemenubuilder.exe=d")
        );
        // A rule without '=' is passed on as written.
        assert_eq!(
            wine_overrides(Some("odd;;foo=n")),
            format!("{WINE_OVERRIDES};odd;foo=n")
        );
    }

    mod adapter {
        use super::super::*;
        use rea_launcher::ini::Owned;

        const GAME: &str = "DX/ADAPTER = 1\nDX/RES/WIDTH = 1920\nDX/RES/HEIGHT = 1080\nDX/ANTIALIASING = 0\nDX/FOG = 1\nLANGUAGE = 2\nDX/WINDOWED = 1\n";

        fn run(text: &str, owned: &mut Owned, attached: usize) -> (String, AdapterFix) {
            let mut ini = Ini::parse(text);
            let fix = fix_adapter(&mut ini, owned, attached);
            (ini.to_text().unwrap(), fix)
        }

        #[test]
        fn an_adapter_that_is_not_there_becomes_0() {
            let mut owned = Owned::default();
            let (text, fix) = run(GAME, &mut owned, 1);
            assert_eq!(fix, AdapterFix::Reset { was: 1 });
            assert_eq!(text, GAME.replace("DX/ADAPTER = 1", "DX/ADAPTER = 0"));
            // Every other key stays the game's.
            assert!(text.contains("LANGUAGE = 2"));
        }

        #[test]
        fn a_valid_adapter_is_left_alone() {
            let mut owned = Owned::default();
            assert_eq!(
                run(GAME, &mut owned, 2),
                (GAME.to_string(), AdapterFix::Kept)
            );
            let first = GAME.replace("DX/ADAPTER = 1", "DX/ADAPTER = 0");
            assert_eq!(
                run(&first, &mut owned, 1),
                (first.clone(), AdapterFix::Kept)
            );
            // No count (enumeration failed) or no number: not ours to judge.
            assert_eq!(
                run(GAME, &mut owned, 0),
                (GAME.to_string(), AdapterFix::Kept)
            );
            let odd = GAME.replace("DX/ADAPTER = 1", "DX/ADAPTER = x");
            assert_eq!(run(&odd, &mut owned, 1), (odd.clone(), AdapterFix::Kept));
            assert!(owned.is_empty());
        }

        #[test]
        fn the_players_adapter_comes_back_when_it_is_there_again() {
            let mut owned = Owned::default();
            let (reset, _) = run(GAME, &mut owned, 1);
            // Still one screen next time: still 0, still reported.
            assert_eq!(
                run(&reset, &mut owned, 1),
                (reset.clone(), AdapterFix::Reset { was: 1 })
            );
            // The second screen is back: the player's 1 returns.
            let (text, fix) = run(&reset, &mut owned, 2);
            assert_eq!((text.as_str(), fix), (GAME, AdapterFix::Restored));
            assert!(owned.is_empty());
        }

        #[test]
        fn a_choice_made_in_the_game_after_the_reset_is_kept() {
            let mut owned = Owned::default();
            let (reset, _) = run(GAME, &mut owned, 3);
            assert_eq!(reset, GAME);
            let mut owned = Owned::default();
            let (reset, _) = run(&GAME.replace("= 1\n", "= 4\n"), &mut owned, 2);
            // The player picks adapter 1 in the game's own setup since.
            let picked = reset.replace("DX/ADAPTER = 0", "DX/ADAPTER = 1");
            assert_eq!(
                run(&picked, &mut owned, 2),
                (picked.clone(), AdapterFix::Kept)
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn the_app_dll_mode_is_the_sdks_native_then_builtin() {
        use rea_launcher_win32::wine::DllMode;
        assert_eq!(DllMode::NativeThenBuiltin.value(), APP_DLL_MODE);
    }

    /// Under Wine (wine-test's private prefix): our list reaches the
    /// per-program key, a second run keeps it, and it can be taken out.
    #[cfg(windows)]
    #[test]
    fn app_dll_overrides_round_trip_through_wines_registry() {
        use rea_launcher_win32::reg::{Hive, Key};
        use rea_launcher_win32::wine::{self, DllMode};
        if !wine::is_wine() {
            return;
        }
        let exe = format!("or-launcher-test-{}.exe", std::process::id());
        let dlls: Vec<_> = app_dll_overrides(true)
            .into_iter()
            .map(|dll| (dll, DllMode::NativeThenBuiltin))
            .collect();
        let first = wine::app_dll_overrides(&exe, &dlls).unwrap();
        assert_eq!(first.written.len(), dlls.len());
        let key = Key::open_read(Hive::CurrentUser, &wine::app_defaults_key(&exe))
            .unwrap()
            .unwrap();
        for (dll, _) in &dlls {
            assert_eq!(key.string(dll).unwrap().as_deref(), Some(APP_DLL_MODE));
        }
        let again = wine::app_dll_overrides(&exe, &dlls).unwrap();
        assert!(again.written.is_empty() && again.ours.len() == dlls.len());
        let removed = wine::remove_app_dll_overrides(&exe, &dlls).unwrap();
        assert_eq!(removed.len(), dlls.len());
    }

    #[test]
    fn wine_overrides_recognise_names_spelled_with_dll() {
        assert_eq!(
            wine_overrides(Some("D3D9.DLL=b;dinput8.dll=b;xinput1_3.dll=n;d3d9x.dll=b")),
            format!("{WINE_OVERRIDES};xinput1_3.dll=n;d3d9x.dll=b")
        );
    }

    #[test]
    fn wheel_mode_turns_off_tweaks_new_input_and_hotplug() {
        let s = Settings::default();
        let active = tweaks_ini_for_wheel(BASE_INI, &s, None, false, true);
        assert_eq!(active.get("Controls", "UseNewInput"), Some("false"));
        assert_eq!(active.get("Controls", "ControllerHotPlug"), Some("false"));

        let inactive = tweaks_ini_for_wheel(BASE_INI, &s, None, false, false);
        assert_eq!(inactive.get("Controls", "UseNewInput"), Some("true"));
        assert_eq!(inactive.get("Controls", "ControllerHotPlug"), Some("false"));
    }
}
