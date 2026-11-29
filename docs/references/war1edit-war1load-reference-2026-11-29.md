# War1Edit and War1Load: what they are and what the port can take from them

Looked at on 2026-11-29, on Maxx444's request. Two folders dropped beside the repo
(`War1Edit Discord Beta 11`, `War1Load Beta 4`; both are in `.gitignore` and must stay out of
the repository).

**They were not run or installed.** Everything below comes from reading the files on disk: the
programs' name lists, their text, and their named constants (REA for the inventories; two small
scripts for the lists). Where a claim was tested against the game's own files it says so.

## What they are

| | War1Edit 0.9.9.1 | War1Load 0.9.9.0 |
|---|---|---|
| Publisher (installer manifest) | RTS Classic Tools | RTS Classic Tools |
| Kind | .NET 10 desktop program, ClickOnce installer | the same |
| Does | a map editor for **Warcraft I Remastered**: terrain, units, roads, walls, mission settings, the computer's settings and attack routes, unit numbers, briefings, sprites, sounds, videos | starts a custom map (`.w1m`) in a Warcraft I Remastered game that is already running |
| Shared parts | `War1MapFormat.dll` (level file and project format), `War1GameIntegration.dll` (finds the running game and writes into it) | the same two files, byte for byte |

- A `.w1m` project is a zip: `manifest.json`, `map.bin`, `terrain.vmp`, `overlay.vcm`,
  `unitstats.json`.
- War1Load and the editor's "Test Map" **write into the running game's memory** (code patches,
  unit tables, map paths). Their own text says they never start the game themselves. That is
  their business with Warcraft I Remastered; the port does nothing of the kind.
- **Licence: none found** in the files, and these are Discord beta builds. So the same rule as
  for other unlicensed work: **hints only**. No code, no tables copied. A name or a number from
  them goes into the port only after it has been found in the game's own files.

## Where they overlap the port

They go the other way from us: they make Warcraft I Remastered play new maps; we carry
Warcraft I into Warcraft II Remastered. Two overlaps:

- The editor has **"Export Map as Warcraft II PUD"**. Its text says dungeon maps cannot be
  exported "because Warcraft II has no dungeon tileset", so it writes onto Warcraft II's stock
  tilesets. The port builds its own tilesets, dungeon included. Its export is not needed, but
  its unit pairing (Warcraft I type to Warcraft II type) could be compared with ours one day.
- It reads **Warcraft I Remastered's own saved games** (different from the 1994 saves the fan
  levels are made of: a unit record is 96 bytes there, not 92).

## What helps: names for level-file fields the port had not understood

`docs/formats.md` listed header bytes 0x3A-0x5B, 0x88-0x93, 0x98-0xC9, 0xCC, 0xCE and the
terrain markers 12 and 32 as not understood. The editor names all of them. Its "mission
configuration" is 70 bytes starting at 0x84 of the level file (its "objective text offset" is at
+16, which is our 0x94, so the two line up).

**Tested on the game's files, 2026-11-29** (ten levels: human01, 02, 04, 06, 08, 12, orc01,
04, 08, one_f01):

| Level offset | Editor's name | What the files show |
|---|---|---|
| 0x3A, 16 x u16, then `FFFF` at 0x5A | the computer's 16 building timings | 16 values and the `FFFF` in every level; the first pairs change from level to level (200, 400, 1000 ...), the rest are the same everywhere |
| 0x88, 3 x u16 | who controls each player | `100 101 2` in all ten |
| 0x8E, u8 | **mission flags** | human01 and orc01 `01`; human02 `42`; human04 `04`; human06, 08, 12, orc04 `02`; orc08 `06` |
| 0x92, u16 | heroes that must be rescued | 1 in human04 and orc08, 0 elsewhere: exactly the levels whose flags have `04` |
| 0x96, 6 x u16 | the computer's worker target | `0 4 4 4 0 0` in all ten |
| 0xA2, 5 x u16 | first attack group's size | 1 in early levels, 2 in mission 8, 4 in mission 12 |
| 0xAC, 5 x u16 | attack growth: every how many cycles | 3, and 2 in mission 12 |
| 0xB6, 5 x u16 | attack growth: counter so far | 0 everywhere |
| 0xC0, 4 x u16 | largest attack group | 6, 7 (mission 6), 9 (mission 8), 12 (mission 12) |
| 0xC8, u16 | mission music | 2 to 6 |
| 0xCC, 0xCE, u16 | where the camera starts | values up to 112, so not plain tile numbers (the editor's text speaks of "halving"); units not settled |

The flags fit the missions: `01` is on the two first missions (the build-farms tutorials),
`04` on the two rescue missions together with a rescue count of 1.

**The editor's reading of the mission flags** (its own text, shortened; the first column is
confirmed above, the behaviour is theirs and still to be found in the game's code by us):

| Flag | Their description |
|---|---|
| 01 | tutorial: its own victory test (the build goal); the computer's units start passive and wake when they find a target |
| 02 | victory when the units and buildings of enemy players 1 to 3 are gone |
| 04 | rescue: the required number of Lothar (type 0x0F) or Garona (0x12) must stand on exit cells |
| 10 | leave exactly one building of enemy player 1, destroy the units of players 1 to 3 |
| 20 | two-player handler |
| 40 | the computer also sends single units now and then (first after 6000 scheduler calls, then every 350 or 6000) |
| 80 | an own unit must reach the exit cells (dungeons) |

**Terrain markers (`.vcm`)**, their names: `0x0C` dungeon door (blocks, can be broken), `0x10`
bridge, `0x20` mission exit, `0x40` water, `0x80` tree or wall, `0x13` the road bits. The port
already had water, trees and roads; **12 = door and 32 = exit** are the two it listed as unknown.

**Walls that break**, their description: the top five bits of a `.vmp` cell (bits 11-15) are a
stage counter from 0 to 31, not hit points; the low 11 bits stay the tile number. A wall starts
at 20. A hit takes off `min((d >> 1) + 1, 20)`; at 0 or below the wall goes to its next stage
and 20 is added. Only cells marked as wall in the `.vcm` take this damage.

**A blow**, their formula: `min(255, base + max(0, reduced part - target's armor))`, with hit or
miss decided separately. This is what the port found on its own (`level.rs`, routine
`004DA8FA`).

**Other leads, not tested:**

- A **unit script file** ("Warcraft Object Script": 52 object entries, 12 effect entries, a
  134-byte header): the game's own animation steps, including "Move (pixels), then set animation
  frame" and waits that shorten with the speed upgrade. This is where the true order of a
  unit's walk and attack frames is, which the port's Footman so far has "read by eye". The
  editor changes a unit's movement speed by editing these scripts, so speed seems to live there
  too rather than in a table (our inference from its text).
- **Sight** is not a number per unit either: the game has a table of routines by sight width at
  `0x7082C0` in the program.
- **Upgrades**: 10 research kinds, 5 players; prices are gold only and come from a routine, not
  a table. In a level file the research levels are the 50 bytes at 0x04 (matches our table).
- Bits 23-31 of the allowed-features word at 0x00 are unknown to them too.
- A custom game overwrites the allowed-features word (we saw that: `0x600880`).
- Gold mines of a custom map must be in the always-present block; in a start block the game
  crashes.

## What does not help

- Everything about getting into the running Warcraft I game (most of `War1GameIntegration.dll`:
  byte patterns, patches for 32 x 32 maps, menu steering).
- The `.w1m` project format, the editor's drawing code, its video and sound browsers.

## For the port

1. Give the header fields above their names in the level reader, each checked on all 71 files
   first. The mission flags and the rescue count are what "Goals" in the tracker needs.
2. Mark doors and exits when writing a map (they are in the `.vcm` already).
3. Find the unit script file in the game's resources and read the Footman's walk and attack
   steps from it, instead of trusting the eye.
4. Find the wall-damage routine in the game's code before building breakable walls.
5. The computer's settings (worker target, group sizes, growth, building timings) belong to the
   parked item "how the Warcraft I computer plays": noted, not built.
