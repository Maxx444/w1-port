# WC2Wilson's GitHub repositories: what is there, and what helps the Warcraft I port

Read 2026-11-25 from https://github.com/wc2wilson. Read only: each README,
each file list, and four source files as text (`war2_dat_editor.py`, `war2_ai_bin_editor.py`,
its user guide, `pud_core.py`, Trigger Studio's getting-started guide). Nothing was downloaded as
a program and nothing was run. No code has been copied into any project.

## The eleven repositories

| Repository | Licence | What it is | Use for the port |
|---|---|---|---|
| `war2-dat-editor` | MIT | Editor for `unitdato.dat` / `unitdata.dat` / `upgrades.dat`, with the field layout | **High.** Same layout as a map's `UDTA` and `UGRD` sections: see below |
| `war2-ai-studio` | MIT | Editor for `AI.BIN` (83 computer-player profiles: program, build list, waits) | **High.** Names the profiles a map's `AIPL` numbers pick |
| `war2-trigger-studio` | MIT | Triggers, objectives, briefings, custom abilities, from a `.w2trig.json` file beside the map. A Python program that attaches to the running game | Medium: a reference for what a mission goal needs. Not a way to ship |
| `war2-unit-forge` | MIT | Custom units at run time: stats, graphics, icons, buttons, by writing into the running game | Medium: knowledge for the port's own units later |
| `war2-remastered-table-editor` | MIT | Run-time editor for upgrade steps, missiles, spell ranges and costs | Low for now; useful when spells are ported |
| `war2-command-card-builder` | MIT | Unit button layouts ("command cards") | **Not used** for the port (2026-11-29): its card catalog is not a source we take from. Warcraft II's buttons and requirements are to be read from the game itself or through the names the Mod Loader publishes |
| `war2-tome-studio` | MIT | Editor for `TOME.1`-`TOME.4` archives | **Not used.** The port reads the Remasters' loose files, not these archives |
| `war2-extended-map-lab` | MIT | Maps up to 256 x 256 at run time | None: Warcraft I maps are 64 x 64 |
| `war2-256x256-w2pf-plugin` | MIT | The same for the old Battle.net Edition | None |
| `pud-studio` | **none** | A full map editor in Python | Hints only (no licence): its owner-type names agree with ours |
| `war2-unit-limit-runtime` | **none** | Raises the unit limit at run time | None |

All the run-time tools are for game build **1.0.2.2818 x86**, which is the build installed here
(checked: `Warcraft II.exe` file version 1.0.2.2818).

## Checked against the game's own files (true)

Checked on the 48 maps in the test copy's `x86\Data\Maps` and `Campaign` folders.

1. **A map's `UDTA` section is a 2-byte word followed by the unit data file.** 5696 = 2 + 5694
   (`unitdato.dat`); the larger kind 5950 = 2 + 5948 (`unitdata.dat`, one more graphics table).
   `UGRD` 782 = 2 + 780 (`upgrades.dat`, 52 rows). The files themselves are in
   `x86\Data\Rez\` (`unitdato.dat`, `unitdata.dat`, `upgrades.dat`, `ai.bin`).
   The first word is 1 in all 48 maps. (From the published PUD format, not checked here: 1 means
   "use the game's own data", 0 means "use what follows".)
2. **The layout, in order** (110 units; values read back correctly for Footman, Peasant, Ballista,
   Archer, Farm, Town Hall, Gold Mine):

   | Field | Size | Note |
   |---|---|---|
   | build group | 110 x u16 | |
   | graphics: always, summer, snow, swamp (and orc swamp in the larger kind) | 127 x u16 each | 0xFFFF = none |
   | **sight** | 110 x u32 | Wilson's editor calls this "Unmask". Footman 4, Ballista 9, Town Hall 4 |
   | hit points | 110 x u16 | Footman 60, Town Hall 1200 |
   | starting mana, build time | 110 x u8 each | |
   | gold, lumber, oil cost, each / 10 | 110 x u8 each | Footman 60 = 600 gold |
   | **size in tiles** | 110 x (u16 width, u16 height) | Farm 2x2, Town Hall 4x4, Gold Mine 3x3 |
   | **box in pixels** | 110 x (u16, u16) | Footman 31x31 |
   | attack range, computer's reaction range, player's reaction range | 110 x u8 each | |
   | armor, multi-select, kill priority, basic damage, piercing damage | 110 x u8 each | Footman armor 2, damage 6 + 3 |
   | attack upgrade, armor upgrade, missile, movement class, decay, repair priority | 110 x u8 each | |
   | right-click action | 58 x u8 | units only |
   | score | 110 x u16 | |
   | allowed targets | 110 x u8 | |
   | flags | 110 x u32 | 0x20 building, 0x100 worker, 0x1000 town hall, 0x400000 gold mine ... |

   **One correction to Wilson's layout:** size and box are stored as a width-height pair per unit,
   not as a list of all widths followed by a list of all heights. Read his way, a Farm comes out
   1x3; read as pairs it is 2x2. The byte offsets of every other field are the same either way.
3. **`AIPL` numbers are profile numbers in `ai.bin`.** The 48 maps use only 0, 25 and 26, which
   AI Studio names "Default land", "Default sea", "Default air". Profile 1 is "Human 3A
   (passive)": so the 1 we write for a side that should stand still is the campaign's passive
   computer, as hoped. (The other 80 names are campaign missions; the names are Wilson's.)
4. **`OWNR` values** in the 48 maps: 2, 3, 4, 5. PUD Studio names them 2 passive computer, 3 unused,
   4 computer, 5 person, 6 rescue (passive), 7 rescue (active): the same as ours.

## What this changes for the port

- **Warcraft I's unit numbers can travel inside each map.** Writing our own `UDTA` (hit points,
  damage, armor, range, sight, cost, build time) gives the stand-in units Warcraft I's numbers
  for anyone who has the map: no art, no loader, no change to the game. It does not rename units
  or change their look, and Warcraft I's damage rule still differs. Not built yet; first thing to
  try is whether the game honours a first word of 0 in a custom game.
- **The Orcs in mission 1.** `AIPL` can only pick one of the 83 ready-made profiles. Warcraft I's
  attack routes (groups sent along set paths) are not one of them, so they need triggers or a
  loader plugin, not a map setting.
- **Mission goals** ("build 6 farms and a barracks"): Trigger Studio shows it can be done from
  outside the game, but by a separate program writing into the running game. For players the
  route stays the loader. See the earlier triggers research session.

## Cautions

- **Run-time tools write into the running game's memory.** Here the game only starts through
  Battle.net, signed in. Wilson's own notes say offline or private testing only and none is
  marked safe for multiplayer. Do not run them without Maxx444 saying so.
- **`war2-tome-studio` is not used.** It edits archives the port does not read: the port works
  from the Remasters' loose files.
- **Treat everything in these repositories as a hint to check against the game's own files**,
  never as the authority, and take no names or tables from them.
- The unit-data layout above stands on its own: every field was read back from the game's own
  maps, and the same order has been public since the 1990s in the PUD format descriptions (from
  memory; worth confirming against one of those documents so the record does not rest on his tool).
- **`pud-studio` and `war2-unit-limit-runtime` have no licence:** hints only, never copied.
- Programs in the repositories (`War2CardEditor.exe`, `War2CardRuntime.exe`, the `.w2p` plugin)
  were not downloaded.
