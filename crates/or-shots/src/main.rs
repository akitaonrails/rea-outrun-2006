//! Renders the settings window's tabs to `docs/images/` — the README's
//! screenshots — with no window and no Wine: egui_kittest draws the same
//! window the launcher draws, on the GPU, offscreen.
//!
//! The tabs get the state a *player* sees, not an empty first run where
//! that is the point of the picture:
//! - **Play**: no game yet — the "Get the game from" links, which is what
//!   a player without the game sees first;
//! - **HD Pack**: nothing downloaded yet, the swarm present — Download,
//!   *From other players* and the *Share with other players* row;
//! - **Picture**, **Controls**, **Extras**: the recommended (Coast to
//!   Coast) values, a connected pad and a found game folder, as on a
//!   tuned install.
//!
//! ```sh
//! cargo run -p or-shots --features shots
//! ```
//! Writes JPEGs at `docs/images/launcher-<tab>.jpg`, each under 1 MB
//! (STANDARDS, "Screenshots follow the window"). The game's name is kept
//! out of the pictures: the folder field shows a neutral path.

fn main() {
    imp::run();
}

#[cfg(not(feature = "shots"))]
mod imp {
    pub fn run() {
        eprintln!("or-shots: build with the renderer: cargo run -p or-shots --features shots");
        std::process::exit(2);
    }
}

#[cfg(feature = "shots")]
mod imp {
    use std::path::PathBuf;
    use std::sync::Arc;

    use or_launcher::config;
    use or_launcher::window::{METRICS, PALETTE, Platform, Setup, Tab, Window};
    use rea_launcher::download::{Job, Pin};
    use rea_launcher::wheel::rig::{Fixed, WheelDevices};
    use rea_launcher_ui::egui::vec2;
    use rea_launcher_ui::testing::{self, Harness};

    /// The system's side of the window, doing nothing: these pictures are
    /// not a running session.
    struct Idle {
        wheels: Fixed,
    }

    impl Platform for Idle {
        fn pick_folder(&self, _title: &str) -> Option<PathBuf> {
            None
        }
        fn open_url(&self, _url: &str) {}
        fn test_rumble(&self, _percent: u32) -> usize {
            1
        }
        fn pads(&self) -> usize {
            1
        }
        fn buttons(&self) -> u16 {
            0
        }
        fn download(
            &self,
            _pin: Pin,
            _root: PathBuf,
            _job: Arc<Job>,
            _done: Box<dyn FnOnce() + Send>,
        ) {
        }
        fn download_from_players(
            &self,
            _torrent: rea_launcher_torrent::Torrent,
            _root: PathBuf,
            _job: Arc<Job>,
            _peers: Arc<std::sync::Mutex<u32>>,
            _done: Box<dyn FnOnce() + Send>,
        ) {
        }
        fn download_directx(
            &self,
            _pin: Pin,
            _root: PathBuf,
            _job: Arc<Job>,
            _done: Box<dyn FnOnce() + Send>,
        ) {
        }
        fn wheel_devices(&mut self) -> &mut dyn WheelDevices {
            &mut self.wheels
        }
    }

    /// A scratch folder: the launcher's home, its own folder (holding the
    /// three swarm pins, so the HD Pack tab offers both ways in) and a
    /// stand-in Windows folder with `d3dx9_29.dll`, so the Play tab shows a
    /// machine that already has DirectX 9 rather than a warning.
    fn folders(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("or-shots-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let home = root.join("home");
        let launcher = root.join("launcher");
        let sys = root.join("syswow64");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&launcher.join("tweaks")).unwrap();
        std::fs::create_dir_all(&sys).unwrap();
        std::fs::write(sys.join("d3dx9_29.dll"), b"stand-in").unwrap();
        for torrent in ["game.torrent", "tweaks.torrent", "hd-pack.torrent"] {
            let src = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../packaging")
                .join(torrent);
            if src.is_file() {
                std::fs::copy(&src, launcher.join(torrent)).unwrap();
            }
        }
        // The Tweaks files, when a package's were unpacked beside this
        // checkout (`.work/shots/launcher/tweaks`, from the screenshot
        // session): the "game found" pictures use that EXE.
        let tweaks =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.work/shots/launcher/tweaks");
        if tweaks.is_dir() {
            for entry in std::fs::read_dir(&tweaks).unwrap().flatten() {
                let to = launcher.join("tweaks").join(entry.file_name());
                std::fs::copy(entry.path(), to).ok();
            }
        }
        (home, launcher, sys)
    }

    fn setup(home: &std::path::Path, launcher: &std::path::Path, sys: &std::path::Path) -> Setup {
        Setup {
            path: home.join("launcher.cfg"),
            // A first run: no `launcher.cfg` yet, the recommended look.
            saved: None,
            home: home.to_path_buf(),
            launcher_dir: Some(launcher.to_path_buf()),
            system_dirs: vec![sys.to_path_buf()],
            linux: false,
            wine: false,
            screen: Some((2560, 1440)),
        }
    }

    fn open(setup: Setup) -> Harness<'static, Window> {
        let window = Window::new(
            setup,
            Box::new(Idle {
                wheels: Fixed::default(),
            }),
            None,
        );
        testing::harness_sized(&PALETTE, &METRICS, vec2(880.0, 1000.0), window, |ui, w| {
            w.draw(ui)
        })
    }

    /// Renders `tab` and writes `docs/images/launcher-<name>.jpg`.
    fn shot(ui: &mut Harness<'static, Window>, tab: Tab, name: &str) {
        ui.state_mut().tab = tab;
        ui.run();
        let image = ui.render().expect("the window renders offscreen");
        let out = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/images")
            .join(format!("launcher-{name}.jpg"));
        // JPEG at 90: a few hundred KB for the window's size (the
        // STANDARDS cap is ~1 MB).
        let rgb = image::DynamicImage::ImageRgba8(image).to_rgb8();
        let mut bytes = Vec::new();
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 90);
        encoder
            .encode_image(&rgb)
            .expect("the frame encodes as JPEG");
        std::fs::write(&out, &bytes).expect("the screenshot is written");
        println!("{} ({} KB)", out.display(), bytes.len() / 1024);
    }

    pub fn run() {
        let (home, launcher, sys) = folders("main");
        // The Play tab: a player without the game sees the curated links.
        let mut no_game = open(setup(&home, &launcher, &sys));
        shot(&mut no_game, Tab::Play, "play");

        // The rest with a game folder chosen and recognised: a neutral,
        // Windows-looking path (the picture is about the window, not the
        // owner's disk), holding the Tweaks EXE the launcher knows, so the
        // tab bar and the footer show a ready install.
        let game = r"Games\OutRun 2006";
        let (_home2, launcher2, sys2) = folders("tuned");
        // The launcher resolves a Windows-looking path component by
        // component under its own folder on Linux (`config::resolve_folder`),
        // so the stand-in folder is created the same way.
        let game_dir = game
            .split(['/', '\\'])
            .filter(|part| !part.is_empty())
            .fold(launcher2.clone(), |dir, part| dir.join(part));
        std::fs::create_dir_all(&game_dir).unwrap();
        std::fs::copy(
            launcher2.join("tweaks/OR2006C2C.exe"),
            game_dir.join("OR2006C2C.exe"),
        )
        .unwrap();
        let text = config::set_key(&config::template(), "game", game);
        let mut setup = setup(&_home2, &launcher2, &sys2);
        setup.saved = Some(text);
        let mut tuned = open(setup);
        shot(&mut tuned, Tab::HdPack, "hdpack");
        shot(&mut tuned, Tab::Picture, "picture");
        shot(&mut tuned, Tab::Controls, "controls");
        shot(&mut tuned, Tab::Extras, "extras");

        std::fs::remove_dir_all(home.parent().unwrap_or(&home)).ok();
        std::fs::remove_dir_all(_home2.parent().unwrap_or(&_home2)).ok();
    }
}
