//! The community HD texture pack, downloaded when the player asks for it
//! — from its own GitHub release, or from other players.
//!
//! The HTTPS download is the SDK's (`rea_launcher::download`: free-space
//! check, resumable and verified download, safe unzip, `.complete`
//! marker, older versions removed); this module holds OutRun's pin and
//! where the pack lives: `hd-pack\<release>` under the launcher's home
//! folder, the same folder, file names and marker the launcher used
//! before the SDK.
//!
//! The second way in is the swarm (`hd-pack.torrent`, shipped next to
//! the launcher): the engine checks the folder, fetches missing pieces
//! from other players, and the finished folder is byte-identical to the
//! unzipped one — the torrent's payload includes the `.complete`
//! marker, so one code path recognizes both. See
//! `docs/HD_TEXTURES.md` for how the torrent is pinned and the sharing
//! decision recorded.

use std::path::{Path, PathBuf};

use rea_launcher::download::{self, Pin};
use rea_launcher_torrent::{Add, Options, State, Status, Swarm, Torrent};

const PIN: &str = include_str!("../../../packaging/hd-pack.txt");

/// The packs' folder under the launcher's home folder.
pub const FOLDER: &str = "hd-pack";

/// The swarm's pin, shipped next to the launcher: `hd-pack.torrent`,
/// built from the exact folder the HTTPS download unpacks to (its
/// `.complete` marker included, so a pack that arrives from other
/// players is recognized as installed with no zip ever downloaded).
/// `packaging/update-hd-pack-torrent.sh` builds it; until the owner
/// records the decision and runs it, the file is absent and the window
/// offers no "From other players" button.
pub const TORRENT_FILE: &str = "hd-pack.torrent";

/// What the window and `--download-hd-pack` call it.
pub const LABEL: &str = "HD texture pack";

/// The pack `packaging/hd-pack.txt` pins.
pub fn pin() -> Pin {
    Pin::parse(PIN).expect("packaging/hd-pack.txt holds URL SHA-256 size unpacked")
}

/// The download's folder (one per component: older versions there are
/// removed).
pub fn root(home: &Path) -> PathBuf {
    home.join(FOLDER)
}

/// The unpacked pack, when a complete download of the pinned release is
/// there.
pub fn installed(home: &Path) -> Option<PathBuf> {
    download::installed(&pin(), &root(home))
}

/// The pinned torrent, when the package ships one (`launcher_dir` is
/// the launcher's own folder). Absent means no swarm: the window keeps
/// the single Download button. A file that is there but unreadable is
/// our packaging bug: it goes to the log, not the player.
pub fn torrent(launcher_dir: &Path) -> Option<Torrent> {
    let file = launcher_dir.join(TORRENT_FILE);
    if !file.is_file() {
        return None;
    }
    Torrent::from_file(&file)
        .map_err(|e| {
            eprintln!("{}: {e}", file.display());
            e
        })
        .ok()
}

/// How a peer fetch runs: the engine's options, and peers to try before
/// discovery finds any (a friend's seeder; the loopback seeder in
/// tests).
#[derive(Debug, Clone)]
pub struct FromPlayers {
    pub options: rea_launcher_torrent::Options,
    pub first: Vec<std::net::SocketAddr>,
}

impl FromPlayers {
    /// How the window and `--download-hd-pack-from-players` run it: DHT
    /// and the pin's trackers, no router changes, an OS-assigned port.
    pub fn production() -> FromPlayers {
        FromPlayers {
            options: rea_launcher_torrent::Options {
                dht: true,
                trackers: true,
                upnp: false,
                listen_port: None,
            },
            first: Vec::new(),
        }
    }
}

/// Fetches the pack from other players into the same folder the HTTPS
/// download unpacks to. The swarm checks what is already there (its
/// piece check resumes an interrupted fetch at piece granularity),
/// fetches the rest, and the finished folder carries the `.complete`
/// marker, so [`download::installed`] reports it like any install.
/// Progress reports through `job` (`Phase::Downloading`, and
/// `Phase::Verifying` while existing files are checked); Cancel pauses
/// the swarm and ends the fetch. The returned phase is final.
pub fn install_from_players(
    torrent: &Torrent,
    root: &Path,
    free: rea_launcher::download::FreeSpace<'_>,
    job: &download::Job,
    peers: &std::sync::Arc<std::sync::Mutex<u32>>,
    how: &FromPlayers,
) -> download::Phase {
    let result = (|| {
        let pin = pin();
        if let Some(dir) = download::installed(&pin, root) {
            return Ok(dir);
        }
        if let Some(free) = free(root) {
            // No zip is kept on this path: just the unpacked tree.
            let need = pin.unpacked_size + pin.unpacked_size / 20;
            if free < need {
                return Err(format!(
                    "Not enough free space: {:.1} GB needed, {:.1} GB free.",
                    need as f64 / 1e9,
                    free as f64 / 1e9
                ));
            }
        }
        let folder = pin.dir(root);
        std::fs::create_dir_all(&folder)
            .map_err(|e| format!("cannot create {}: {e}", folder.display()))?;
        let mut swarm = Swarm::start(how.options.clone())
            .map_err(|e| format!("the sharing engine could not start: {e}"))?;
        let outcome = fetch(torrent, &folder, &swarm, job, peers, &how.first);
        swarm.stop();
        outcome.map(|_| folder)
    })();
    match result {
        Ok(dir) if download::installed(&pin(), root).is_some() => {
            job.set_phase(download::Phase::Done(dir.clone()));
            download::Phase::Done(dir)
        }
        // The swarm finished without a recognized pack: the pin and the
        // torrent disagree — our bug, not the player's.
        Ok(_) => {
            let phase = download::Phase::Failed(
                "the pack arrived but the launcher does not recognize it".into(),
            );
            job.set_phase(phase.clone());
            phase
        }
        Err(_) if job.cancelled() => {
            job.set_phase(download::Phase::Cancelled);
            download::Phase::Cancelled
        }
        Err(e) => {
            job.set_phase(download::Phase::Failed(e.clone()));
            download::Phase::Failed(e)
        }
    }
}

/// Adds the torrent and polls the swarm until the pack is complete, the
/// player cancels, or it fails; the players connected are kept in
/// `peers` for the window's status line.
fn fetch(
    torrent: &Torrent,
    folder: &Path,
    swarm: &Swarm,
    job: &download::Job,
    peers: &std::sync::Arc<std::sync::Mutex<u32>>,
    first: &[std::net::SocketAddr],
) -> Result<(), String> {
    let id = swarm
        .add(
            torrent,
            Add {
                folder: folder.to_owned(),
                peers: first.to_vec(),
            },
        )
        .map_err(|e| format!("the swarm refused the pack's torrent: {e}"))?;
    loop {
        if job.cancelled() {
            let _ = swarm.pause(&id);
            return Err("cancelled".into());
        }
        let Some(status) = swarm.status(&id) else {
            return Err("the swarm stopped".into());
        };
        *peers.lock().unwrap_or_else(|e| e.into_inner()) = status.peers;
        match status.state {
            State::Checking => {
                job.set_phase(download::Phase::Verifying);
            }
            State::Fetching => {
                job.set_phase(download::Phase::Downloading {
                    done: status.done,
                    total: status.total,
                });
            }
            State::Sharing => return Ok(()),
            State::Paused => return Err("cancelled".into()),
            State::Failed(reason) => return Err(reason),
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

/// The `seed` setting running: the installed pack shared with other
/// players for as long as this is held (the window is open, or the game
/// runs). Only a marker-verified pack is ever announced.
pub struct Seeding {
    swarm: Swarm,
    id: String,
}

impl Seeding {
    /// Starts sharing the installed pack. An error says why it cannot
    /// run (the pack is not installed, the engine could not start).
    pub fn start(torrent: &Torrent, root: &Path) -> Result<Seeding, String> {
        let folder = download::installed(&pin(), root)
            .ok_or("the HD pack is not installed, so there is nothing to share")?;
        let swarm = Swarm::start(Options {
            dht: true,
            trackers: true,
            upnp: false,
            listen_port: None,
        })
        .map_err(|e| format!("the sharing engine could not start: {e}"))?;
        let id = swarm
            .add(
                torrent,
                Add {
                    folder,
                    peers: vec![],
                },
            )
            .map_err(|e| format!("the swarm refused the pack's torrent: {e}"))?;
        Ok(Seeding { swarm, id })
    }

    /// Where the sharing is: "Sharing with 3 players (1.2 GB sent)".
    pub fn status(&self) -> Option<Status> {
        self.swarm.status(&self.id)
    }
}

impl Drop for Seeding {
    fn drop(&mut self) {
        // The engine dies with the sharing: no process, socket or port
        // mapping outlives the window or the game run.
        self.swarm.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rea_launcher::identify::hex;

    /// The pack a second player would have: the same tree the HTTPS
    /// download unpacks to (named as the pin expects, under a root
    /// folder), with its `.complete` marker (the torrent's payload
    /// includes it). The marker holds the real pin's hash, so the
    /// launcher recognizes the synthetic tree like an install.
    fn pack_tree(name: &str) -> (std::path::PathBuf, Vec<(String, Vec<u8>)>) {
        let root = std::env::temp_dir().join(format!("or-hdpack-{name}-{}", std::process::id()));
        let dir = root.join(pin().name());
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(dir.join("textures/load")).unwrap();
        let files = vec![
            ("Readme.txt".to_owned(), b"the pack\n".to_vec()),
            ("textures/load/a.pak".to_owned(), noise(150 * 1024)),
            ("textures/load/b.pak".to_owned(), noise(90 * 1024)),
        ];
        for (file, bytes) in &files {
            std::fs::write(dir.join(file), bytes).unwrap();
        }
        // The marker the HTTPS path writes: the zip's SHA-256, which the
        // torrent carries so a fetched pack is recognized with no zip.
        std::fs::write(dir.join(download::MARKER), hex(&pin().sha256)).unwrap();
        (root, files)
    }

    /// Test cleanup a Windows filesystem can satisfy: an engine still
    /// releasing a handle makes `remove_dir_all` fail with "directory is
    /// not empty" for a moment. Retry briefly, then leave the folder to
    /// the OS; tests assert on behaviour, never on their own scratch
    /// files being removable.
    fn cleanup(path: &std::path::Path) {
        for _ in 0..40 {
            if std::fs::remove_dir_all(path).is_ok() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }

    fn noise(len: usize) -> Vec<u8> {
        let mut x: u32 = 0x2006;
        (0..len)
            .map(|_| {
                x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
                (x >> 24) as u8
            })
            .collect()
    }

    /// The pinned pack would refuse a foreign payload: the real pin's
    /// SHA-256 only matches the real zip. Here a torrent over a
    /// synthetic tree is fetched by another player's engine, and the
    /// folder it lands in is checked like any install — the same code
    /// path, proven with bytes no one owns. No network: the two engines
    /// meet on loopback, DHT and trackers off.
    #[test]
    fn a_pack_fetched_from_another_player_is_installed_like_any_other() {
        let (seeder_root, files) = pack_tree("seed");
        let tree = seeder_root.join(pin().name());
        let created = rea_launcher_torrent::create(&tree, &[], Some(64 * 1024)).unwrap();
        let torrent = Torrent::from_bytes(created.bytes).unwrap();

        // One player, already holding the pack, seeds it.
        let base = 43_100 + (std::process::id() % 200) as u16;
        let mut seeder = Swarm::start(Options {
            dht: false,
            trackers: false,
            upnp: false,
            listen_port: Some(base),
        })
        .unwrap();
        seeder
            .add(
                &torrent,
                Add {
                    folder: tree.clone(),
                    peers: vec![],
                },
            )
            .unwrap();

        // The other player fetches it through the launcher's own path.
        let root = std::env::temp_dir().join(format!("or-hdpack-fetch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let job = download::Job::default();
        let peers = std::sync::Arc::new(std::sync::Mutex::new(0u32));
        let how = FromPlayers {
            options: Options {
                dht: false,
                trackers: false,
                upnp: false,
                listen_port: Some(base + 1),
            },
            first: vec![std::net::SocketAddr::from(([127, 0, 0, 1], base))],
        };
        let phase = install_from_players(&torrent, &root, &|_| None, &job, &peers, &how);
        let fetched = root.join(pin().name());
        assert!(
            matches!(phase, download::Phase::Done(ref dir) if dir == &fetched),
            "{phase:?}"
        );
        for (file, bytes) in &files {
            assert_eq!(&std::fs::read(fetched.join(file)).unwrap(), bytes, "{file}");
        }
        // The marker arrived with the payload: no zip was ever
        // downloaded, and the pack counts as installed.
        assert!(download::installed(&pin(), &root).is_some());

        // Cancel before anything runs: nothing is left, nothing crashes.
        let root2 = std::env::temp_dir().join(format!("or-hdpack-cancel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root2);
        let job2 = download::Job::default();
        job2.cancel();
        let phase = install_from_players(&torrent, &root2, &|_| None, &job2, &peers, &how);
        assert_eq!(phase, download::Phase::Cancelled);

        seeder.stop();
        cleanup(&seeder_root);
        cleanup(&root);
        cleanup(&root2);
    }

    #[test]
    fn sharing_needs_an_installed_pack() {
        // The same synthetic tree, but its marker belongs to another
        // pin, so `Seeding::start` refuses: only a pack the launcher
        // vouches for is ever announced.
        let (root, _) = pack_tree("noseed");
        let tree = root.join(pin().name());
        std::fs::write(tree.join(download::MARKER), hex(&[7; 32])).unwrap();
        let created = rea_launcher_torrent::create(&tree, &[], Some(64 * 1024)).unwrap();
        let torrent = Torrent::from_bytes(created.bytes).unwrap();
        let reason = Seeding::start(&torrent, &root).err().unwrap_or_default();
        assert!(reason.contains("not installed"), "{reason}");
        // With the marker the launcher wrote, sharing starts, reports,
        // and stops with the handle.
        std::fs::write(tree.join(download::MARKER), hex(&pin().sha256)).unwrap();
        let seeding = Seeding::start(&torrent, &root).unwrap();
        assert!(seeding.status().is_some());
        drop(seeding);
        cleanup(&root);
    }

    #[test]
    fn the_pinned_pack_parses() {
        let pin = pin();
        assert_eq!(pin.name(), "OR2-HD-GUI-v0.26.09a");
        assert!(
            pin.url
                .starts_with("https://github.com/envido32/OR2006Sprites/releases/download/")
        );
        assert!(pin.size > 300_000_000 && pin.unpacked_size > 3_000_000_000);
    }

    /// The committed swarm pin and the HTTPS pin describe the same
    /// payload: the torrent's tree is the zip's contents plus the
    /// `.complete` marker, so its size is the pin's unpacked size plus
    /// the marker's bytes. Regenerate the torrent
    /// (`packaging/update-hd-pack-torrent.sh`) whenever the pin moves.
    #[test]
    fn the_committed_torrent_matches_the_https_pin() {
        let bytes = include_bytes!("../../../packaging/hd-pack.torrent");
        let torrent = Torrent::from_bytes(bytes.to_vec())
            .unwrap_or_else(|e| panic!("packaging/hd-pack.torrent: {e}"));
        let pin = pin();
        assert_eq!(
            torrent.name,
            pin.name(),
            "the swarm and the pin must name the same release"
        );
        let marker = hex(&pin.sha256);
        assert_eq!(
            torrent.size,
            pin.unpacked_size + marker.len() as u64,
            "the payload is the unpacked tree plus its {}-byte marker",
            marker.len()
        );
        assert!(
            !torrent.trackers.is_empty(),
            "the pin carries the swarm's rendezvous trackers"
        );
        for tracker in &torrent.trackers {
            assert!(
                tracker.starts_with("udp://") || tracker.starts_with("http://"),
                "{tracker}: the engine is built without TLS"
            );
        }
    }

    #[test]
    fn a_pack_the_launcher_downloaded_before_the_sdk_is_found() {
        // The old launcher's layout: hd-pack/<release>/ with `.complete`
        // holding the zip's SHA-256 in lower-case hex, and an interrupted
        // download as hd-pack/<release>.zip.part.
        let home = std::env::temp_dir().join(format!("or-hdpack-old-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let pin = pin();
        let dir = home.join("hd-pack").join("OR2-HD-GUI-v0.26.09a");
        std::fs::create_dir_all(dir.join("textures/load")).unwrap();
        std::fs::write(home.join("hd-pack/OR2-HD-GUI-v0.26.09a.zip.part"), b"12345").unwrap();
        assert_eq!(installed(&home), None, "no marker: not complete");
        assert_eq!(download::partial(&pin, &root(&home)), 5);
        std::fs::write(dir.join(".complete"), hex(&pin.sha256)).unwrap();
        assert_eq!(installed(&home), Some(dir.clone()));
        download::remove(&pin, &root(&home)).unwrap();
        assert_eq!(installed(&home), None);
        assert_eq!(download::partial(&pin, &root(&home)), 0);
        cleanup(&home);
    }
}
