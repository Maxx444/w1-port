# w2rML-w1r-port

Warcraft: Orcs & Humans inside Warcraft II Remastered, loaded through the W2R Mod Loader. MIT licensed.
Development build by Maxx444. Work in progress: it builds every Warcraft I level and tileset as
Warcraft II Remastered maps and tilesets, and eleven units, of which the first nine were **seen
in a game on 2026-12-05** (in Arcade games) and the Raider and Spearman are built but not yet
seen; missions, buildings and the computer's behaviour are not done. `TRACKER.md` says what has
been seen working.

It converts from **your own installed games**. No Blizzard art, sound or maps are in this repository,
and nothing it produces may be committed or hosted (see `.gitignore`).

## What works

```
cargo run -p w1r-port -- check                       # read every level, list what each uses
cargo run -p w1r-port -- info human01                # resources, units, roads, objective
cargo run -p w1r-port -- render human01              # out\human01.png: the map as a picture
cargo run -p w1r-port -- render one_f01 --variant 3  # custom maps have several possible starts
cargo run -p w1r-port -- units                       # every unit type: hit points, size, sight, walking pace, shot, where it is used
cargo run -p w1r-port -- goals                       # every mission's kind of goal, rescue count and objective text
cargo run -p w1r-port -- tileset forest              # a tileset as Warcraft II files (classic, tables, HD, minimap), in out\
cargo run -p w1r-port -- pud human01                 # a level as a Warcraft II map with Warcraft I's unit numbers, in out\maps
cargo run -p w1r-port -- all                         # every level and every start of every custom map: 187 maps
cargo run -p w1r-port -- unit human                  # Footman, Peasant, Catapult, Knight, Archer and Lothar in place of Warcraft II's, as one Mod Loader extension folder in out\ext
cargo run -p w1r-port -- unit orc                    # Grunt, Peon and Catapult the same way, and the Raider and Spearman in place of the Ogre and the Troll Axethrower
cargo run -p w1r-port -- unit footman                # one unit alone
cargo run -p w1r-port -- unit footman --new-slot 20  # the same art as a new unit beside Warcraft II's
cargo run -p w1r-port -- icons                       # those units' card pictures in copies of Warcraft II's portrait sheets, in out\icons
cargo run -p w1r-port -- save <file.SAV>             # say what a saved game of the 1994 game (a fan level) holds
cargo run -p w1r-port -- pud <file.SAV>              # a fan level as a Warcraft II map, in out\fan-maps
cargo run -p w1r-port -- install --copy <test copy> forest dungeon icons   # copy built tilesets, card pictures and maps into a TEST COPY of Warcraft II
cargo run -p w1r-port -- frames <sheet.json> --list  # look inside a picture sheet of either game; name frames to cut them out
cargo run -p w1r-port -- pngbench <sheet.png>        # how fast a sheet decodes, as it is and with each encoder setting
cargo run -p w1r-port -- logs                        # after a game sitting: what the port's plugin wrote, and its lines in the Mod Loader's log, into out\logs
```

**The `unit` commands write Mod Loader extensions (`.w2rx` once packed), and those are for
multiplayer only at this time.** The loader runs an extension only in an Arcade game; a
single-player game does not carry one. Nine units of `unit human` and `unit orc` were seen in
Arcade games on 2026-12-05; what was found wrong there is in `TRACKER.md`. Single player will get
the units by a different route (the port's plugin, handing the game the files in memory). For
rules a map cannot carry (building requirements, goals that end a mission, spell costs,
speed) the port uses a plugin of its own in the meantime, decided on 2026-11-29. Its first
version only looks and logs, and was first loaded in a game on 2026-12-03. The plugin
(`crates/w1r-plugin`) is not in this repository yet (Maxx444, 2026-12-05). See `TRACKER.md`.

`seam` and `fit` are measuring tools for HD tile sheets (see `docs/formats.md`).

`out\` holds what the tools write and `share\` pictures kept to show other modders. Both are made
from Blizzard's art and are ignored by git.

`--game <folder>` points at Warcraft I Remastered (default `C:\Program Files (x86)\Warcraft I Remastered`).

## Layout

| Path | What |
|---|---|
| `crates/w1-formats` | readers: tileset, terrain, level, tile tables, resource numbers, picture; writers: Warcraft II tileset and map |
| `crates/w1r-port` | the command-line tool |
| `docs/formats.md` | each file format and the evidence for it |
| `docs/phase0-findings.md` | what is possible through the Mod Loader, and what is not |
| `docs/resource-ids.tsv` | the game's resource number -> file table |
| `TRACKER.md` | the build tracker: a checklist of what is done, what was seen working, and what is next |
| `docs/plan/warcraft-1-port-plan.md` | the overall plan, what is decided and what is still open |
| `docs/references/` | notes on other people's Warcraft I and II modding work that was read for this project, with licences |

## References and licences

- **Our own code and notes are under the MIT licence** (`LICENSE`). That covers what is written
  in this repository. It does not cover Blizzard's games or anything made from their files, and
  it does not change the terms of other people's projects named below.
- Our code is written fresh from the game files. Format knowledge was also read from the Wargus project
  (`war1gus`, GPL-2.0); no code is copied or translated from it.
- Warcraft II side: PUDForge (MIT) and Beau's `w2r-sdk` (MIT) may be linked or ported, with credit.

## License

MIT, see [LICENSE](LICENSE). Each crate also carries a `LICENSE-MIT`.
