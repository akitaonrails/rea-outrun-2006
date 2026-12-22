# The HD texture pack

The community HD texture pack redraws the game's menus, HUD and 2D sprites
(tachometers, flags, button prompts for Xbox, PlayStation, Switch and
keyboard) at high resolution. It is
[Envido32's compilation](https://github.com/envido32/OR2006Sprites) of the
[Sonic-TV OR2006Sprites](https://github.com/Sonic-TV/OR2006Sprites) work by
many contributors, and it is the pack the OutRun2006Tweaks README points
to.

It is **optional and never bundled**: 326 MB to download, 3.2 GB unpacked,
and published without a licence. The launcher downloads it from the pack's
own GitHub release when the player asks for it.

## Getting it

Open the launcher's **HD Pack** tab and press **Download**. The launcher:

1. checks there is room (about 3.6 GB free),
2. downloads the pinned release over HTTPS, showing progress, speed and time
   left; **Cancel** stops it and **Download** carries on from where it
   stopped, also after closing the launcher,
3. checks the download's SHA-256 against the pin, and throws a damaged one
   away,
4. unpacks it into `%LOCALAPPDATA%\OutRunLauncher\hd-pack\<release>`
   (inside the Wine prefix on Linux), and marks it complete only when every
   file is out,
5. switches the pack on.

**Play** waits while a download runs. The game reads the pack where it was
unpacked; nothing is copied into the launcher's copy of the game.
**Remove** deletes it again (3.2 GB). With the pack on, the launcher also
restores Clarissa's Japanese appearance (`RestoreJPClarissa`), which the
pack's sprites are drawn for.

Without the window (a Steam Deck in Game Mode, scripts):

```sh
OutRunLauncher.exe --download-hd-pack
```

## From other players (BitTorrent)

The pack's GitHub release is one site, and sites go away. Next to
**Download**, the HD Pack tab offers **From other players**: the same
pinned pack, fetched over BitTorrent from the players who already have
it — including this launcher's own players, sharing while the window is
open or the game runs. Two buttons, both always visible; the status
line says players, not a server ("Fetching 120 of 326 MB from 3
players"), and **Cancel** stops it, resuming piece-by-piece next time.

The swarm cannot serve a different pack: the pinned `.torrent`'s
infohash fixes every piece hash, and the finished folder still carries
the same `.complete` marker and passes the same SHA-256 pin as the
HTTPS download — one install path, two ways in. No zip is downloaded
on this path, only the unpacked tree.

```sh
OutRunLauncher.exe --download-hd-pack-from-players
```

The pack is published without a licence, so the swarm ships only by the
owner's recorded decision (`AGENTS.md`, "Owner decisions"): the
`.torrent` file is metadata — file names, sizes and piece hashes, never
pack bytes — and the launcher announces only a marker-verified,
installed pack, never a modified runtime copy.

## Sharing it back

**Share the HD pack** (the `seed` setting, `launcher.cfg` or
`--seed on`) shares the installed pack with other players while the
launcher's window is open or the game runs — often hours. It stops with
the game; nothing runs in the background afterwards, and it only ever
sends the verified pack. The row's status line says who is taking it
("Sharing with 3 players (1.2 GB sent)").

Players who want to seed even when not playing can run the bundled
`rea-seed.exe` (the same engine, no window) pointing at the pack:

```sh
rea-seed.exe --port 4260 hd-pack.torrent "%LOCALAPPDATA%\OutRunLauncher\hd-pack\OR2-HD-GUI-v0.26.09a"
```

A fixed port (`--port`) can be forwarded on the router so players behind
home NAT can reach this seed; discovery itself needs no server: the DHT
and the pin's open trackers find the other players.

downloads, unpacks and switches it on, logging progress to `launcher.log`.

## Using a copy you already have

Under **Already have it?** in the HD Pack tab, choose the folder you
unzipped `OR2-HD-GUI-…zip` into (the folder above `textures`, `textures`
itself or `load` all work). The note under it says whether the folder holds
the pack. In `launcher.cfg`:

```ini
hd_textures = on
hd_textures_folder = D:\Games\OutRun HD pack
```

Under Wine or Proton, give the folder as Wine sees it, e.g.
`Z:\home\you\Games\OutRun HD pack` (the Browse button does this for you).
Without `hd_textures_folder`, a `textures-pack` folder next to
`OutRunLauncher.exe` is used.

If the pack is on but its folder is missing or wrong, the game starts with
its own textures and `launcher.log` says why.

## Moving to a newer pack (maintainers)

`packaging/hd-pack.txt` pins the release: URL, SHA-256, the zip's size and
the unpacked size, on one line. It is compiled into the launcher. To move to
a newer release, download it, then:

```sh
sha256sum OR2-HD-GUI-<version>.zip
stat -c %s OR2-HD-GUI-<version>.zip
unzip -l OR2-HD-GUI-<version>.zip | tail -1   # unpacked bytes
```

Update the line, check the zip still holds `textures/load`, build, and test
a download from the HD Pack tab. Players who had the older pack get the new
one on their next download; the old folder is removed once the new one is
in place.

When the pin moves, the swarm moves with it — as a **new** torrent, never
a rebuilt one (the infohash is the swarm's identity):

```sh
sh packaging/update-hd-pack-torrent.sh
```

The script fetches the pinned zip, unpacks it exactly as the launcher
does (the `.complete` marker included), and writes
`packaging/hd-pack.torrent` with `rea-seed --create-torrent`. Commit the
file, put its infohash in the release notes, and seed the new torrent
(`rea-seed` against the installed folder) so the first players find
someone.
