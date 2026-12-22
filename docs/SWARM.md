# Sharing over BitTorrent (the swarm)

OutRun 2006 is delisted and its community files live on single GitHub
releases. When those disappear, the players who already have the files are
the source. This launcher carries a small BitTorrent peer — the SDK's
`rea-launcher-torrent` (librqbit) — and can **share what it has** with
other players, and take from them what it lacks.

## Owner decision (2026-12-22)

The game, the OutRun2006Tweaks files and the HD texture pack are shared
player-to-player. This is the owner's recorded decision (`AGENTS.md`,
`RESEARCH.md`, `THIRD_PARTY.md`); it is why the launcher may announce
these payloads even though it never bundles or hosts the game itself.

**What ships in the package are `.torrent` files: metadata only** — file
names, sizes and piece hashes. No game data, no Tweaks binary and no pack
bytes are in the repository or in the release zip. The bytes travel from
player to player at run time.

## What is shared, and only when

| Payload | Shared from | Guard |
| --- | --- | --- |
| the game | the player's own installed folder | only a build whose `OR2006C2C.exe` SHA-256 is one this launcher knows (`edition.rs`); an unknown or modified copy is never announced, because its pieces would fail every other player's check |
| the Tweaks files | the package's `tweaks\` folder | the files the package shipped, byte for byte |
| the HD pack | the installed pack | its `.complete` marker must match the HTTPS pin |

Nothing else is ever announced: not the launcher's runtime copy (it is
patched per run), not your saves.

## Turning it on

**HD Pack** tab → **Share with other players** (the `seed` setting;
`launcher.cfg`, or `--seed on`). While the setting is on and the
launcher's window is open — or the game is running, which is often hours —
every payload above is shared. It stops with the launcher: no process,
socket or port mapping is left behind.

## Finding each other

Discovery needs no server of ours:

- **DHT** through the public bootstrap nodes — two players with the same
  torrent find each other anywhere.
- **Trackers**: every pin lists the same open trackers
  (`packaging/swarm-trackers.txt`), so a small swarm meets faster.
- **Peer exchange** between connected players.
- **UPnP**: while sharing, the launcher asks the router for a port
  mapping (port **42600**, fixed, so a forward keeps working) — players
  behind home NAT become connectable. If your router refuses, forward
  TCP 42600 yourself, or accept that you will only reach players who are
  connectable.

Integrity is the torrent's: each pin's infohash fixes every piece hash,
so a swarm cannot serve altered bytes. For the HD pack the fetched tree
also carries the `.complete` marker, so the normal install path accepts
it — no zip is downloaded on that route.

## Taking from other players

**HD Pack** tab → **From other players** (`--download-hd-pack-from-players`
without the window): the same verified pack, fetched from players,
resumed piece by piece. The game itself is not downloaded by the
launcher: for a copy you do not own, use the **Get the game from** links
(the publisher's stores, or the pages that say where the game went) —
those are the sources the owner trusts.

## Always-on seeding

To keep a torrent reachable when you are not playing, run the bundled
seeder against what you have (it only reads):

```sh
rea-seed.exe --port 42600 game.torrent "%USERPROFILE%\Saved Games\OutRun 2006"
rea-seed.exe --port 42600 tweaks.torrent "C:\Path\To\OutRunLauncher\tweaks"
rea-seed.exe --port 42600 hd-pack.torrent "%LOCALAPPDATA%\OutRunLauncher\hd-pack\OR2-HD-GUI-v0.26.09a"
```

Several pairs can be given in one run; Ctrl-C exits. Forward the port on
the router so players behind NAT can reach this seed.

## The pins

| File | Payload | Infohash |
| --- | --- | --- |
| `game.torrent` | the installed game folder (edition `68ceb386…`, 1.1 GB) | `528224fca7d2773eb4384608e0395cd00b362111` |
| `tweaks.torrent` | the package's `tweaks\` folder (8 MB) | `aa2f4f2568525775133e5313d1022778c7f4b93f` |
| `hd-pack.torrent` | the unpacked HD pack + marker (3.2 GB) | `3b594c799dde91b5ff8db195355f8c401844560d` |

Built by `packaging/update-swarm-torrents.sh GAME_DIR` and
`packaging/update-hd-pack-torrent.sh`. The infohash is the SHA-1 of the
torrent's `info` dictionary: it changes when the payload does, not when
the tracker list does. Rebuild a pin only for a new version of its
payload, and record the new infohash here and in the release notes.
