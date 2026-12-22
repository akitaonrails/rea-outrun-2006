//! The launcher's side of the swarm: the three payloads it can share, and
//! the one toggle that shares them.
//!
//! The owner decision of 2026-12-22 (`AGENTS.md`, "Owner decisions") makes
//! the game, the OutRun2006Tweaks files and the HD texture pack shareable
//! player-to-player: when the sites that host them disappear, the players
//! who already have them are the source. The torrents
//! (`packaging/*.torrent`) are metadata — names, sizes, piece hashes —
//! committed to the repository; the bytes travel between players at run
//! time, and the launcher only ever announces a payload it has already
//! identified:
//!
//! - **game**: the installed folder, and only when `edition::identify`
//!   knows its build (an unknown or modified copy is never announced —
//!   its pieces would fail everyone else's check);
//! - **tweaks**: the `tweaks\` folder the package shipped, file for file;
//! - **HD pack**: the installed pack, its `.complete` marker matching the
//!   HTTPS pin.
//!
//! Discovery is the engine's, configured for it (`rea_launcher_torrent`):
//! DHT through the public bootstrap nodes, the pin's open trackers, peer
//! exchange, and a UPnP port mapping so a home-NAT player is connectable.
//! The listen port is fixed (`PORT`), so a forwarded port keeps working
//! across runs. Sharing is tied to the launcher's lifetime: the window
//! open, or the game running.

use std::path::{Path, PathBuf};

use rea_launcher_torrent::{Options, State, Status, Swarm, Torrent};

/// The port the launcher listens on for other players. Fixed so a router
/// forward keeps working; each player maps it (UPnP) or forwards it once.
pub const PORT: u16 = 42600;

/// How the engine reaches the network while the launcher runs: as much
/// discovery as the player's consent (the `seed` toggle) allows.
pub fn options() -> Options {
    Options {
        dht: true,
        trackers: true,
        // The toggle is the consent: map the port so players behind home
        // NAT can actually be reached.
        upnp: true,
        listen_port: Some(PORT),
    }
}

/// One shareable payload: the pin next to the launcher and where its
/// bytes live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Payload {
    /// The infohash's swarm identity, for the log and the status line.
    pub key: &'static str,
    /// What the player reads.
    pub label: &'static str,
    /// The pinned `.torrent`, shipped beside the launcher.
    pub torrent: &'static str,
}

/// The three payloads, in the order the status line names them.
pub const PAYLOADS: &[Payload] = &[
    Payload {
        key: "game",
        label: "the game",
        torrent: "game.torrent",
    },
    Payload {
        key: "tweaks",
        label: "the Tweaks files",
        torrent: "tweaks.torrent",
    },
    Payload {
        key: "hd-pack",
        label: "the HD pack",
        torrent: "hd-pack.torrent",
    },
];

/// The pinned torrent `file` beside the launcher, when the package ships
/// it.
pub fn torrent(launcher_dir: &Path, file: &str) -> Option<Torrent> {
    let path = launcher_dir.join(file);
    if !path.is_file() {
        return None;
    }
    Torrent::from_file(&path)
        .map_err(|e| {
            eprintln!("{}: {e}", path.display());
            e
        })
        .ok()
}

/// Where each payload's bytes live, when the launcher may announce them.
#[derive(Debug, Clone, Default)]
pub struct Folders {
    /// The player's installed game, only for a known edition.
    pub game: Option<PathBuf>,
    /// The package's `tweaks\` folder.
    pub tweaks: Option<PathBuf>,
    /// The installed HD pack (`download::installed`).
    pub pack: Option<PathBuf>,
}

/// What is being shared, for the window and the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sharing {
    /// Payload keys this launcher is announcing.
    pub keys: Vec<&'static str>,
    /// The players connected, summed over the payloads.
    pub peers: u32,
    /// The bytes sent, summed over the payloads.
    pub sent: u64,
    /// One line per payload for the log aside from the summary.
    pub each: Vec<(&'static str, String)>,
}

impl Sharing {
    /// "Sharing the game and the HD pack with 3 players (1.2 GB sent)", or
    /// "Sharing the game; waiting for other players".
    pub fn text(&self) -> String {
        let names = self
            .keys
            .iter()
            .filter_map(|key| PAYLOADS.iter().find(|p| p.key == *key))
            .map(|p| p.label)
            .collect::<Vec<_>>();
        let what = match names.as_slice() {
            [] => "nothing".to_owned(),
            [one] => (*one).to_owned(),
            [a, b] => format!("{a} and {b}"),
            [init @ .., last] => format!("{}, and {last}", init.join(", ")),
        };
        if self.peers == 0 {
            format!("Sharing {what}; waiting for other players")
        } else {
            format!(
                "Sharing {what} with {} player{} ({:.1} GB sent)",
                self.peers,
                if self.peers == 1 { "" } else { "s" },
                self.sent as f64 / 1e9
            )
        }
    }
}

/// One engine sharing every payload the launcher may announce. Dropping
/// it — or `stop` — ends all of them: nothing outlives the window or the
/// game run.
pub struct Seeding {
    swarm: Swarm,
    ids: Vec<(&'static str, String)>,
}

impl Seeding {
    /// Starts sharing the payloads present in `folders`, from the pins
    /// beside the launcher. `Err` says why nothing could start (no pin,
    /// no engine); a payload that is absent is simply left out.
    pub fn start(launcher_dir: &Path, folders: &Folders) -> Result<Seeding, String> {
        let mut ready = Vec::new();
        for payload in PAYLOADS {
            let Some(folder) = (match payload.key {
                "game" => folders.game.clone(),
                "tweaks" => folders.tweaks.clone(),
                "hd-pack" => folders.pack.clone(),
                _ => None,
            }) else {
                continue;
            };
            let Some(torrent) = torrent(launcher_dir, payload.torrent) else {
                continue;
            };
            ready.push((*payload, folder, torrent));
        }
        if ready.is_empty() {
            return Err(
                "there is nothing to share yet: install the game, the Tweaks files or \
                        the HD pack first"
                    .into(),
            );
        }
        let swarm = Swarm::start(options())
            .map_err(|e| format!("the sharing engine could not start: {e}"))?;
        let mut ids = Vec::new();
        for (payload, folder, torrent) in ready {
            match swarm.add(
                &torrent,
                rea_launcher_torrent::Add {
                    folder,
                    peers: Vec::new(),
                },
            ) {
                Ok(id) => ids.push((payload.key, id)),
                Err(e) => {
                    // One payload the engine refuses must not stop the
                    // others: the pack may still be shared.
                    eprintln!("{}: {e}", payload.label);
                }
            }
        }
        if ids.is_empty() {
            return Err("the sharing engine refused every payload".into());
        }
        Ok(Seeding { swarm, ids })
    }

    /// Where the sharing is, summed over the payloads; `None` when the
    /// engine holds nothing.
    pub fn status(&self) -> Option<Sharing> {
        let mut sharing = Sharing {
            keys: Vec::new(),
            peers: 0,
            sent: 0,
            each: Vec::new(),
        };
        for (key, id) in &self.ids {
            let Some(status) = self.swarm.status(id) else {
                continue;
            };
            sharing.keys.push(key);
            sharing.peers = sharing.peers.saturating_add(status.peers);
            sharing.sent = sharing.sent.saturating_add(status.uploaded);
            sharing.each.push((key, describe(&status)));
        }
        (!sharing.keys.is_empty()).then_some(sharing)
    }
}

/// "sharing with 2 players (300 MB sent)", "checking what is already
/// there…", for one payload's log line.
fn describe(status: &Status) -> String {
    match &status.state {
        State::Sharing => {
            if status.peers == 0 {
                "sharing; waiting for other players".to_owned()
            } else {
                format!(
                    "sharing with {} player{} ({:.0} MB sent)",
                    status.peers,
                    if status.peers == 1 { "" } else { "s" },
                    status.uploaded as f64 / 1e6
                )
            }
        }
        State::Checking => "checking what is already there…".to_owned(),
        State::Fetching => "fetching (this is a fetch, not a share)".to_owned(),
        State::Paused => "paused".to_owned(),
        State::Failed(reason) => format!("failed: {reason}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_line_names_what_is_shared() {
        let sharing = |keys: Vec<&'static str>, peers: u32| Sharing {
            keys,
            peers,
            sent: 1_200_000_000,
            each: Vec::new(),
        };
        assert_eq!(
            sharing(vec!["game"], 0).text(),
            "Sharing the game; waiting for other players"
        );
        assert_eq!(
            sharing(vec!["game", "hd-pack"], 1).text(),
            "Sharing the game and the HD pack with 1 player (1.2 GB sent)"
        );
        assert_eq!(
            sharing(vec!["game", "tweaks", "hd-pack"], 3).text(),
            "Sharing the game, the Tweaks files, and the HD pack with 3 players (1.2 GB sent)"
        );
        assert_eq!(
            sharing(Vec::new(), 0).text(),
            "Sharing nothing; waiting for other players"
        );
    }

    #[test]
    fn a_payload_without_its_pin_is_never_announced() {
        // No pins beside the launcher: nothing to share, and saying so is
        // better than starting an engine that announces nothing.
        let empty = std::env::temp_dir().join(format!("or-swarm-empty-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(&empty).unwrap();
        let reason = Seeding::start(&empty, &Folders::default())
            .err()
            .unwrap_or_default();
        assert!(reason.contains("nothing to share"), "{reason}");
        std::fs::remove_dir_all(&empty).unwrap();
    }

    #[test]
    fn the_payloads_present_are_shared_and_named() {
        // A synthetic payload as the pack's stand-in: a tiny tree torrented
        // over, pinned beside a temp "launcher folder". The real pack is
        // 3.2 GB; this proves the wiring (pin found, folder shared, status
        // named) without it.
        let base = std::env::temp_dir().join(format!("or-swarm-share-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let tree = base.join("pack");
        std::fs::create_dir_all(&tree).unwrap();
        std::fs::write(tree.join("a.pak"), vec![7u8; 300 * 1024]).unwrap();
        let created = rea_launcher_torrent::create(&tree, &[], Some(64 * 1024)).unwrap();
        let launcher = base.join("launcher");
        std::fs::create_dir_all(&launcher).unwrap();
        std::fs::write(launcher.join("hd-pack.torrent"), &created.bytes).unwrap();
        let folders = Folders {
            game: None,
            tweaks: None,
            pack: Some(tree.clone()),
        };
        let seeding = Seeding::start(&launcher, &folders).unwrap();
        let status = seeding.status().expect("a sharing status");
        assert_eq!(status.keys, ["hd-pack"]);
        assert!(
            status.text().starts_with("Sharing the HD pack"),
            "{}",
            status.text()
        );
        drop(seeding);
        let cleanup = |path: &Path| {
            for _ in 0..40 {
                if std::fs::remove_dir_all(path).is_ok() {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        };
        cleanup(&base);
    }

    #[test]
    fn the_options_ask_for_discovery_and_a_fixed_port() {
        let options = options();
        assert!(options.dht && options.trackers && options.upnp);
        assert_eq!(options.listen_port, Some(PORT));
    }
}
