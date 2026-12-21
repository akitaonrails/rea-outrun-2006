//! The in-game wheel layer (the SDK's `rea_dinput.dll`) on a start:
//! whether the game is shown the virtual wheel, what `rea_wheel.ini` gets, and
//! how `OR2006C2C.exe`'s own DirectInput bindings and pedal scaling are
//! configured for the virtual wheel (#14).
//!
//! `rea_dinput.dll` is imported into the private runtime copy of
//! `OR2006C2C.exe` alongside OutRun2006Tweaks' `dinput8.dll`. When a wheel is
//! active, OutRun2006Tweaks' SDL pad hook (`UseNewInput`) is turned off so
//! `OR2006C2C.exe` reads DirectInput through `rea_dinput.dll` while keeping
//! all of Tweaks' graphics, widescreen, framerate, and HD-pack fixes.
//!
//! Without game-side binding patches, `OR2006C2C.exe` (`68ceb386…`) defaults
//! its DirectInput controller to `[8, 8, 2, 0, 4, 1, 3]` (separate Accelerate
//! and Brake disabled, combined Gas/Brake on `lZ` where `"rea wheel"` puts
//! Throttle `-32768..+32767`, and Menu Up/Down on `lY`), drops negative values
//! in its separate-pedal scaling (`0x402dbf`, `0x402dfb`), and hardcodes Xbox
//! button indices `0` and `1` for Confirm/Cancel (which are the shift paddles
//! on Thrustmaster and Fanatec wheels). [`patch_tweaks_exe`] patches those six
//! sites on the runtime copy of `OR2006C2C.exe` before importing
//! `rea_dinput.dll`.

use rea_launcher::identify;
use rea_launcher::patch::{self, PatchError, Site};
use rea_launcher::wheel::dinput::{HEADER, Mode, Profile, Setup};
use rea_launcher::wheel::known::{self, WheelButtons};
use rea_launcher::wheel::rig::{self, Device};

/// The layer's DLL, next to the runtime's `OR2006C2C.exe`, which imports it
/// (`rea_dinput::import_into`).
pub const DLL: &str = rea_dinput::DLL;

/// The layer's on/off for this start, in the game's environment.
pub const MODE_ENV: &str = rea_dinput::MODE_ENV;

/// Byte length and SHA-256 of OutRun2006Tweaks' DRM-free replacement
/// `OR2006C2C.exe` (`v0.3.0-rc1` through `1c0eb02f`).
pub const TWEAKS_EXE_LEN: usize = 3_674_112;
pub const TWEAKS_EXE_SHA256: [u8; 32] =
    identify::hex32("68ceb386829066f8455b9d027320af962584321f3e2e8a79c72841495a6134c3");

/// What [`decide`] worked out for this start: whether the virtual wheel layer
/// is active, and which wheel `(vid, pid)` was chosen so `OR2006C2C.exe`'s
/// button table matches its shift paddles and rim face buttons (#14).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Start {
    pub shown: bool,
    pub model: Option<(u16, u16)>,
}

/// Whether the game is shown the virtual wheel: `On` and `Off` as set;
/// `Auto` asks `attached` for the controllers plugged in now and shows it
/// when a wheel is among them.
pub fn shown(setup: &Setup, attached: impl FnOnce() -> Vec<Device>) -> bool {
    match setup.mode {
        Mode::Auto => rig::shows_virtual_wheel(setup, &attached()),
        mode => mode == Mode::On,
    }
}

/// Decides whether the virtual wheel is shown for this start and picks the
/// active wheel's `(vid, pid)` from the attached devices (or from a saved
/// `rea_wheel.ini` profile when the wheel is plugged in after start).
pub fn decide(setup: &Setup, calibration: &str, attached: impl FnOnce() -> Vec<Device>) -> Start {
    if setup.mode == Mode::Off {
        return Start::default();
    }
    let saved = Profile::from_cfg(calibration);
    let devices = attached();
    let shown = match setup.mode {
        Mode::Auto => rig::shows_virtual_wheel(setup, &devices),
        Mode::On => true,
        Mode::Off => false,
    };
    if !shown {
        return Start::default();
    }
    let non_zero = |&(vid, pid): &(u16, u16)| vid != 0 || pid != 0;
    let model = rig::pick(&devices, setup, saved.as_ref())
        .map(|picked| {
            let id = &devices[picked.wheel].id;
            (id.vid, id.pid)
        })
        .filter(non_zero)
        .or_else(|| {
            saved
                .as_ref()
                .map(|p| (p.wheel.vid, p.wheel.pid))
                .filter(non_zero)
        });
    Start { shown: true, model }
}

/// [`MODE_ENV`]'s value for this start.
pub fn mode_value(shown: bool) -> &'static str {
    if shown { "on" } else { "off" }
}

/// The calibration the layer's `rea_wheel.ini` carries: the launcher's
/// own (`local`, its Wheel tab's, numbered the way DirectInput numbers the
/// axes), else none. The shared `wheel.ini` of the hubs and rea-rad-mobile
/// is never copied in: it numbers the axes the way SDL does (only the
/// axes a device has), so on a wheel without some axis its pedals would
/// land on the wrong one, and a copy here would win over everything. The
/// layer reads the shared file itself and renumbers it for the wheel it
/// opens (rea-launcher-sdk `Merge::with_shared`).
pub fn layer_calibration(local: Option<String>) -> String {
    local.unwrap_or_default()
}

/// The runtime's `rea_wheel.ini`: this start's `setup` and any saved
/// calibration (`""`: none yet, the layer guesses one).
pub fn runtime_ini(setup: &Setup, calibration: &str) -> String {
    rig::save("", setup, Profile::from_cfg(calibration).as_ref(), HEADER)
}

/// OutRun 2006's 16 DirectInput button slots (`0x738b48` in `OR2006C2C.exe`):
/// `[A, B, X, Y, LB/CDPrev, RB/Horn, GearDown, GearUp, Up, Down, Left, Right,
/// Start, Back/CDNext, L3, R3]`.
///
/// Reserves the wheel's shift paddles on `GearUp` (`7`) and `GearDown` (`6`)
/// first, then assigns unique DirectInput button indices (`0..32`) to Confirm
/// (`A`), Cancel (`B`), `Start`, `Back`, `X`, `Y`, `Horn`, `CD Prev`, and the
/// remaining fallback slots. The wheel's hat (`rgdwPOV[0]`) always drives menu
/// Up/Down/Left/Right directly in `0x402a53`.
pub fn button_table(model: Option<(u16, u16)>, calibration: &str) -> [u32; 16] {
    let (vid, pid) = model.unwrap_or((0, 0));
    let (gear_up, gear_down) =
        known::lookup(vid, pid)
            .and_then(|w| w.paddles)
            .unwrap_or(if vid == known::LOGITECH {
                (4, 5)
            } else {
                known::GENERIC_PADDLES
            });
    let face = WheelButtons::from_cfg(vid, pid, calibration);

    let mut used = 0u32;
    let mut take = |preferred: &[u8]| -> u32 {
        for &btn in preferred {
            if btn < 32 && (used & (1u32 << btn)) == 0 {
                used |= 1u32 << btn;
                return u32::from(btn);
            }
        }
        for btn in 0u8..32 {
            if (used & (1u32 << btn)) == 0 {
                used |= 1u32 << btn;
                return u32::from(btn);
            }
        }
        0
    };

    let mut slots = [0u32; 16];
    slots[7] = take(&[gear_up]);
    slots[6] = take(&[gear_down]);
    slots[0] = take(&[face.a, face.b, face.x, face.y]);
    slots[1] = take(&[face.b, face.x, face.y, face.a]);
    slots[12] = take(&[face.start, face.back]);
    slots[13] = take(&[face.back, face.start]);
    slots[2] = take(&[face.x, face.y]);
    slots[3] = take(&[face.y, face.x]);
    slots[5] = take(&[6, 7, 8, 9, 10, 11]);
    slots[4] = take(&[6, 7, 8, 9, 10, 11]);
    slots[14] = take(&[10, 11]);
    slots[15] = take(&[10, 11]);
    for slot in &mut slots[8..=11] {
        *slot = take(&[12, 13, 14, 15]);
    }
    slots
}

// Site 1 (VA 0x402647, file offset 0x1a47, 53 bytes): DirectInput controller
// constructor default 7-axis table `[esi + 0x54 .. +0x6c]`.
// Vanilla: `[8 (Off), 8 (Off), 2 (lZ combined), 0 (lX steer), 4 (lRy), 1 (lY menu Y), 3 (lRx)]`.
// Patched: `[2 (lZ gas), 5 (lRz brake), 7 (unassigned combined), 0 (lX steer), 4 (lRy), 8 (Off menu Y), 3 (lRx)]`.
const CTOR_AXES_OFFSET: usize = 0x1a47;
const CTOR_AXES_ORIG: [u8; 53] = [
    0xb8, 0x08, 0x00, 0x00, 0x00, 0xba, 0x01, 0x00, 0x00, 0x00, 0x89, 0x46, 0x54, 0x89, 0x46, 0x58,
    0xc7, 0x06, 0x30, 0x4b, 0x62, 0x00, 0xc7, 0x46, 0x5c, 0x02, 0x00, 0x00, 0x00, 0xc7, 0x46, 0x60,
    0x00, 0x00, 0x00, 0x00, 0xc7, 0x46, 0x64, 0x04, 0x00, 0x00, 0x00, 0x89, 0x56, 0x68, 0xc7, 0x46,
    0x6c, 0x03, 0x00, 0x00, 0x00,
];
const CTOR_AXES_NEW: [u8; 53] = [
    0xb8, 0x02, 0x00, 0x00, 0x00, 0x89, 0x46, 0x54, 0xb0, 0x05, 0x89, 0x46, 0x58, 0xb0, 0x07, 0x89,
    0x46, 0x5c, 0x33, 0xd2, 0x89, 0x56, 0x60, 0xb0, 0x04, 0x89, 0x46, 0x64, 0xb0, 0x08, 0x89, 0x46,
    0x68, 0xb0, 0x03, 0x89, 0x46, 0x6c, 0xc7, 0x06, 0x30, 0x4b, 0x62, 0x00, 0x90, 0x90, 0x90, 0x90,
    0x90, 0x90, 0x90, 0x90, 0x90,
];

// Site 2 (VA 0x404082, file offset 0x3482, 82 bytes): Controller Config
// "Default" reset action (`[2, 5, 7, 0, 4, 8, 3]` axes + `$0x738b48` button
// table instead of `0..15` identity buttons and `[8, 8, 2, 0, 4, 1, 3]` axes).
const RESET_AXES_OFFSET: usize = 0x3482;
const RESET_AXES_ORIG: [u8; 82] = [
    0x33, 0xc0, 0x89, 0x44, 0x84, 0x1c, 0x40, 0x83, 0xf8, 0x10, 0x7c, 0xf6, 0x8b, 0x0c, 0x8d, 0xd4,
    0x06, 0x86, 0x00, 0xb8, 0x08, 0x00, 0x00, 0x00, 0x89, 0x04, 0x24, 0x89, 0x44, 0x24, 0x04, 0x8d,
    0x04, 0x24, 0x50, 0x8d, 0x44, 0x24, 0x20, 0xc7, 0x44, 0x24, 0x0c, 0x02, 0x00, 0x00, 0x00, 0xc7,
    0x44, 0x24, 0x10, 0x00, 0x00, 0x00, 0x00, 0xc7, 0x44, 0x24, 0x14, 0x04, 0x00, 0x00, 0x00, 0xc7,
    0x44, 0x24, 0x18, 0x01, 0x00, 0x00, 0x00, 0xc7, 0x44, 0x24, 0x1c, 0x03, 0x00, 0x00, 0x00, 0x8b,
    0x11, 0x50,
];
const RESET_AXES_NEW: [u8; 82] = [
    0x8b, 0x0c, 0x8d, 0xd4, 0x06, 0x86, 0x00, 0xb8, 0x02, 0x00, 0x00, 0x00, 0x89, 0x04, 0x24, 0xb0,
    0x05, 0x89, 0x44, 0x24, 0x04, 0xb0, 0x07, 0x89, 0x44, 0x24, 0x08, 0x33, 0xc0, 0x89, 0x44, 0x24,
    0x0c, 0xb0, 0x04, 0x89, 0x44, 0x24, 0x10, 0xb0, 0x08, 0x89, 0x44, 0x24, 0x14, 0xb0, 0x03, 0x89,
    0x44, 0x24, 0x18, 0x8d, 0x04, 0x24, 0x50, 0x68, 0x48, 0x8b, 0x73, 0x00, 0x8b, 0x11, 0x90, 0x90,
    0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90, 0x90,
    0x90, 0x90,
];

// Sites 3 & 4 (VA 0x402dbf / file 0x21bf for Accelerate, VA 0x402dfb / file
// 0x21fb for Brake, 25 bytes each): `0x402fe0` maps `[min..max]` into signed
// `-32768..+32767`, while vanilla `(eax * 255) / 32767` left `-32768..0` dead.
// Maps the full `-32768..+32767` axis travel to `0..255`.
const GAS_SCALE_OFFSET: usize = 0x21bf;
const BRAKE_SCALE_OFFSET: usize = 0x21fb;
const PEDAL_SCALE_ORIG: [u8; 25] = [
    0x8b, 0xc8, 0x69, 0xc9, 0xff, 0x00, 0x00, 0x00, 0xb8, 0x51, 0xc0, 0xfd, 0x0f, 0xf7, 0xe9, 0xc1,
    0xfa, 0x0b, 0x8b, 0xc2, 0xc1, 0xe8, 0x1f, 0x03, 0xc2,
];
const PEDAL_SCALE_NEW: [u8; 25] = [
    0x05, 0x00, 0x80, 0x00, 0x00, 0x79, 0x02, 0x33, 0xc0, 0x69, 0xc0, 0xff, 0x00, 0x00, 0x00, 0x05,
    0x00, 0xff, 0x00, 0x00, 0xc1, 0xe8, 0x10, 0x90, 0x90,
];

// Site 5 (VA 0x404156, file offset 0x3556, 11 bytes): `License.dat` controller
// record loader (`0x7c2120 + k*0xb0`, where `0x24(%eax)` is `axes[5]`). Skips
// stale pre-0.6.2 `"rea wheel"` records saved with `axes[5] == 1` (`lY` on
// Menu Up/Down and combined Gas/Brake on `lZ`) while preserving custom in-game
// bindings (`axes[5] == 8`).
const LICENSE_SKIP_OFFSET: usize = 0x3556;
const LICENSE_SKIP_ORIG: [u8; 11] = [
    0x74, 0x05, 0x1b, 0xd2, 0x83, 0xda, 0xff, 0x85, 0xd2, 0x75, 0x04,
];
const LICENSE_SKIP_NEW: [u8; 11] = [
    0x75, 0x0d, 0x83, 0x78, 0x24, 0x01, 0x74, 0x07, 0x90, 0x90, 0x90,
];

// Site 6 (VA 0x738b48, file offset 0x337b48, 64 bytes): 16-dword default
// DirectInput button table `[0, 1, 2, 3, 4, 5, 10, 11, 12, 13, 14, 15, 7, 6, 8, 9]`.
const BUTTONS_OFFSET: usize = 0x337b48;
const BUTTONS_ORIG: [u8; 64] = [
    0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0, 5, 0, 0, 0, 10, 0, 0, 0, 11, 0, 0,
    0, 12, 0, 0, 0, 13, 0, 0, 0, 14, 0, 0, 0, 15, 0, 0, 0, 7, 0, 0, 0, 6, 0, 0, 0, 8, 0, 0, 0, 9,
    0, 0, 0,
];

fn encode_buttons(buttons: &[u32; 16]) -> [u8; 64] {
    let mut bytes = [0u8; 64];
    for (i, &btn) in buttons.iter().enumerate() {
        bytes[i * 4..i * 4 + 4].copy_from_slice(&btn.to_le_bytes());
    }
    bytes
}

/// Applies the six DirectInput wheel binding and pedal-scaling sites to a
/// mutable `OR2006C2C.exe` buffer.
pub fn apply_wheel_sites(
    data: &mut [u8],
    model: Option<(u16, u16)>,
    calibration: &str,
) -> Result<usize, PatchError> {
    let buttons = encode_buttons(&button_table(model, calibration));
    let sites = [
        Site {
            name: "wheel default axes (constructor)",
            offset: CTOR_AXES_OFFSET,
            expected: &CTOR_AXES_ORIG,
            patched: &CTOR_AXES_NEW,
        },
        Site {
            name: "wheel default axes and buttons (reset)",
            offset: RESET_AXES_OFFSET,
            expected: &RESET_AXES_ORIG,
            patched: &RESET_AXES_NEW,
        },
        Site {
            name: "wheel separate gas full-range scale",
            offset: GAS_SCALE_OFFSET,
            expected: &PEDAL_SCALE_ORIG,
            patched: &PEDAL_SCALE_NEW,
        },
        Site {
            name: "wheel separate brake full-range scale",
            offset: BRAKE_SCALE_OFFSET,
            expected: &PEDAL_SCALE_ORIG,
            patched: &PEDAL_SCALE_NEW,
        },
        Site {
            name: "skip pre-0.6.2 License.dat combined-pedal record",
            offset: LICENSE_SKIP_OFFSET,
            expected: &LICENSE_SKIP_ORIG,
            patched: &LICENSE_SKIP_NEW,
        },
        Site {
            name: "wheel default DirectInput button table",
            offset: BUTTONS_OFFSET,
            expected: &BUTTONS_ORIG,
            patched: &buttons,
        },
    ];
    patch::apply(data, &sites)
}

/// Patches a clean `tweaks/OR2006C2C.exe` image (`68ceb386…`) with DirectInput
/// wheel bindings and full-range separate pedal scaling (#14). Returns
/// `Ok(None)` without guessing offsets when `exe` is not that exact build
/// (`STANDARDS.md`, "Exact binary identity before patching").
pub fn patch_tweaks_exe(
    exe: &[u8],
    model: Option<(u16, u16)>,
    calibration: &str,
) -> Result<Option<Vec<u8>>, String> {
    if exe.len() != TWEAKS_EXE_LEN || identify::sha256(exe) != TWEAKS_EXE_SHA256 {
        return Ok(None);
    }
    let mut patched = exe.to_vec();
    apply_wheel_sites(&mut patched, model, calibration)
        .map_err(|e| format!("cannot patch OR2006C2C.exe wheel bindings: {e}"))?;
    Ok(Some(patched))
}

/// Exact integer math executed by [`PEDAL_SCALE_NEW`] on a signed
/// `-32768..=32767` DirectInput pedal value from `0x402fe0`.
pub fn scale_separate_pedal(raw: i32) -> u8 {
    let shifted = (raw + 0x8000).max(0);
    (((shifted * 0xff) + 0xff00) >> 16) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use rea_launcher::wheel::{DeviceId, DeviceState, Kind};

    fn device_with(vid: u16, pid: u16, name: &str, kind: Kind) -> Device {
        let state = DeviceState {
            axes: vec![0; 8],
            buttons: vec![false; 16],
        };
        Device {
            id: DeviceId {
                name: name.into(),
                vid,
                pid,
                guid: format!("{{{name}}}"),
            },
            kind,
            axes: 8,
            buttons: 24,
            ffb: kind == Kind::Wheel,
            initial: state.clone(),
            state,
        }
    }

    fn device(kind: Kind) -> Device {
        device_with(0x046d, 0xc266, "Logitech G923", kind)
    }

    fn setup(mode: Mode) -> Setup {
        Setup {
            mode,
            ..Setup::default()
        }
    }

    /// The review of rea-launcher-sdk#5's fix: the shared, SDL-numbered
    /// `wheel.ini` must not reach the layer's `rea_wheel.ini`, where it
    /// would win and never be renumbered (on a wheel without a Z axis the
    /// brake read the wrong axis).
    #[test]
    fn only_the_launchers_own_calibration_reaches_the_layer() {
        let own = "wheel_vid=0eb7\nwheel_pid=0020\nsteer_axis=0\ngas_axis=1\ngas_rest=32767\n\
                   gas_peak=-32768\n";
        assert_eq!(layer_calibration(Some(own.into())), own);
        let ini = runtime_ini(&setup(Mode::On), &layer_calibration(None));
        assert!(!ini.contains("gas_axis"), "{ini}");
    }

    #[test]
    fn auto_shows_the_wheel_only_with_a_wheel_attached() {
        assert!(shown(&setup(Mode::Auto), || vec![device(Kind::Wheel)]));
        assert!(!shown(&setup(Mode::Auto), || vec![device(Kind::Pad)]));
        assert!(!shown(&setup(Mode::Auto), Vec::new));
    }

    #[test]
    fn on_and_off_never_list_the_controllers() {
        let unlisted = || -> Vec<Device> { panic!("listed") };
        assert!(shown(&setup(Mode::On), unlisted));
        assert!(!shown(&setup(Mode::Off), unlisted));
        assert_eq!((mode_value(true), mode_value(false)), ("on", "off"));
    }

    #[test]
    fn decide_picks_attached_or_saved_wheel_model() {
        let t300 = device_with(0x044f, 0xb66e, "Thrustmaster T300RS", Kind::Wheel);
        assert_eq!(
            decide(&setup(Mode::Off), "", || panic!("off never lists")),
            Start {
                shown: false,
                model: None,
            }
        );
        assert_eq!(
            decide(&setup(Mode::On), "", || vec![t300.clone()]),
            Start {
                shown: true,
                model: Some((0x044f, 0xb66e)),
            }
        );
        // Wheel unplugged at launch with `wheel = on`, but calibrated earlier.
        let cal = "wheel_vid=044f\nwheel_pid=b66e\nsteer_axis=0\n";
        assert_eq!(
            decide(&setup(Mode::On), cal, Vec::new),
            Start {
                shown: true,
                model: Some((0x044f, 0xb66e)),
            }
        );
    }

    #[test]
    fn thrustmaster_t300rs_bindings_separate_paddles_from_face_and_menu_buttons() {
        // Issue #14: on Thrustmaster T300RS (044f:b66e), DirectInput buttons
        // 0 and 1 are the shift paddles while Cross=5, Circle=2, Square=4,
        // Triangle=3, Share=6, Options=7.
        let slots = button_table(Some((0x044f, 0xb66e)), "");
        assert_eq!(slots[7], 0, "GearUp on right paddle (0)");
        assert_eq!(slots[6], 1, "GearDown on left paddle (1)");
        assert_eq!(slots[0], 5, "Confirm (A) on Cross (5)");
        assert_eq!(slots[1], 2, "Cancel (B) on Circle (2)");
        assert_eq!(slots[2], 4, "X on Square (4)");
        assert_eq!(slots[3], 3, "Y / View on Triangle (3)");
        assert_eq!(slots[12], 7, "Start on Options (7)");
        assert_eq!(slots[13], 6, "Back / CD Next on Share (6)");
        let mut sorted = slots;
        sorted.sort_unstable();
        for pair in sorted.windows(2) {
            assert_ne!(pair[0], pair[1], "duplicate slot in {slots:?}");
        }
    }

    #[test]
    fn logitech_fanatec_and_custom_wheel_bindings_keep_unique_slots() {
        for (model, cal, want_up, want_down) in [
            (Some((0x046d, 0xc24f)), "", 4, 5), // Logitech G29
            (Some((0x046d, 0xc276)), "", 4, 5), // Logitech RS50
            (Some((0x0eb7, 0x0020)), "", 0, 1), // Fanatec CSL DD
            (None, "btn_a=wheel:9\nbtn_b=wheel:8\n", 0, 1),
        ] {
            let slots = button_table(model, cal);
            assert_eq!((slots[7], slots[6]), (want_up, want_down), "{model:?}");
            for menu in [slots[0], slots[1], slots[12], slots[13]] {
                assert!(
                    menu != want_up && menu != want_down,
                    "{model:?}: menu action {menu} collided with paddles ({want_up}, {want_down})"
                );
            }
            let mut sorted = slots;
            sorted.sort_unstable();
            for pair in sorted.windows(2) {
                assert_ne!(pair[0], pair[1], "{model:?}: duplicate slot in {slots:?}");
            }
        }
    }

    #[test]
    fn separate_pedal_scaling_maps_negative_half_and_rests_at_zero() {
        // Released virtual pedal (-32768) is 0 (below OutRun 2006's >30 threshold),
        // early travel (-24576, 12.5%) already crosses >30, half press (0) is 128,
        // and full press (+32767) reaches 255 (#14).
        assert_eq!(scale_separate_pedal(-32_768), 0);
        assert_eq!(scale_separate_pedal(-24_576), 32);
        assert_eq!(scale_separate_pedal(0), 128);
        assert_eq!(scale_separate_pedal(32_767), 255);
    }

    #[test]
    fn wheel_sites_apply_cleanly_are_idempotent_and_refuse_unknown_bytes() {
        let mut synthetic = vec![0u8; BUTTONS_OFFSET + BUTTONS_ORIG.len() + 16];
        synthetic[CTOR_AXES_OFFSET..CTOR_AXES_OFFSET + CTOR_AXES_ORIG.len()]
            .copy_from_slice(&CTOR_AXES_ORIG);
        synthetic[RESET_AXES_OFFSET..RESET_AXES_OFFSET + RESET_AXES_ORIG.len()]
            .copy_from_slice(&RESET_AXES_ORIG);
        synthetic[GAS_SCALE_OFFSET..GAS_SCALE_OFFSET + PEDAL_SCALE_ORIG.len()]
            .copy_from_slice(&PEDAL_SCALE_ORIG);
        synthetic[BRAKE_SCALE_OFFSET..BRAKE_SCALE_OFFSET + PEDAL_SCALE_ORIG.len()]
            .copy_from_slice(&PEDAL_SCALE_ORIG);
        synthetic[LICENSE_SKIP_OFFSET..LICENSE_SKIP_OFFSET + LICENSE_SKIP_ORIG.len()]
            .copy_from_slice(&LICENSE_SKIP_ORIG);
        synthetic[BUTTONS_OFFSET..BUTTONS_OFFSET + BUTTONS_ORIG.len()]
            .copy_from_slice(&BUTTONS_ORIG);

        let changed = apply_wheel_sites(&mut synthetic, Some((0x044f, 0xb66e)), "").unwrap();
        assert_eq!(changed, 6);
        assert_eq!(
            apply_wheel_sites(&mut synthetic, Some((0x044f, 0xb66e)), "").unwrap(),
            0,
            "idempotent on second pass"
        );

        // Unknown EXE images are skipped without guessing offsets.
        assert_eq!(patch_tweaks_exe(b"not tweaks", None, "").unwrap(), None);

        // Corrupting an expected site is refused without partial writes.
        let mut bad = vec![0xffu8; BUTTONS_OFFSET + BUTTONS_ORIG.len()];
        let snapshot = bad.clone();
        assert!(apply_wheel_sites(&mut bad, None, "").is_err());
        assert_eq!(bad, snapshot);
    }

    #[test]
    fn runtime_ini_round_trips_setup_and_profile() {
        let g923 = device(Kind::Wheel);
        let profile = Profile::guess(g923.id, &g923.initial, None);
        let calibration = profile.to_cfg("# mine\n", "");
        let start = setup(Mode::On);
        let text = runtime_ini(&start, &calibration);
        assert!(text.starts_with(&format!("# {HEADER}\n")), "{text}");
        assert_eq!(Setup::from_cfg(&text), start);
        assert_eq!(Profile::from_cfg(&text), Some(profile), "{text}");
    }
}
