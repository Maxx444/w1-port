# Build tracker

Where the Warcraft I port stands, as a checklist. Last updated 2026-11-29.

A box is ticked only when the thing was **seen working**, and the line says how: "in the game"
means played in Warcraft II Remastered, "by the tool" means checked by reading files back.
The plan behind the phases is in `docs/plan/warcraft-1-port-plan.md`; the evidence for each item
is in `docs/formats.md` and `docs/phase0-findings.md`.

## At a glance

| | Total | Built as maps | Played in the game |
|---|---|---|---|
| Warcraft I's own levels | 71 | 71 (187 maps) | 6 |
| Fan levels of 1995-96 | 45 | 45 | 5 |

The 71 are 24 campaign missions, 42 custom maps, 4 demo levels and 1 test level. A custom map
with several possible starts gives one map per start, which is how 71 levels make 187 maps.
By tileset: 27 forest, 26 swamp, 18 dungeon. All 45 fan levels are forest.

**Next up:** the list under "Do it now" just below.

## Do it now (set 2026-11-29)

Notes and questions went to Beau, the Mod Loader's author, on 2026-11-29. His answer decides how
Warcraft I's units, terrain and mission goals reach a **single-player** game. Two flags are used
in this file from here on:

- **DO IT NOW**: does not depend on that answer. The numbered list below, in the order proposed.
- **ONHOLD**: waits for that answer. Not to be built until it comes.

Nothing in the list chooses the single-player route.

**A. Units: work that serves whatever route is chosen**

1. See the first nine units in a game. Open today in an Arcade game with the two packages
   (Maxx444 hosts), or by item 2.
2. A trial of one unit, the Footman, as files on disk in the test copy: its picture sheet, old
   sprite, voice and name. For testing only. It shows a Warcraft I unit in a plain Custom
   Scenario and tells what files on disk can and cannot do, whatever the answer is.
3. The three left out of the first batch: Skeleton (explain the size of its HD sheet), Daemon
   (decode its walking script), Ogre (waits for the stand-in suggestion, item 23).
4. The units that have only a stand-in: Raider, Spearman, Conjurer, Warlock, Cleric, Necrolyte,
   and the summoned Scorpion, Spider and Water Elemental. (The Human Catapult was on this list
   by mistake: it is Warcraft II's Ballista under another name, and was built on 2026-11-29.) Frame rows from the
   unit scripts, then the HD sheet and its masks.
5. Building art: every Warcraft I building as an HD sheet with masks, at Warcraft I's size.
6. The pictures of a worker carrying gold or lumber.
7. Sounds still missing: weapons and buildings.
8. Names and tooltips: Warcraft I's own text for every unit and building, read from the install.

**B. Unit numbers (the second job; no part of it waits on Beau)**

9. ~~Read the number tables from the installed `Warcraft.exe` when the tool runs, in place of
   the numbers typed into `level.rs`, after checking it is the build we know.~~ **Done
   2026-11-29** (section 1).
10. The gaps. **Read 2026-11-29:** sight, walking pace, the equipment upgrade prices and the
    ten research times, the six spells' research prices and what every spell costs to cast
    (section 1). **Still open:** which research slot is which spell, and the Keep and Castle
    step.
11. Checks in the game still open: the Footman's damage line, costs and build times for the rest.

**C. Maps and terrain (alongside)**

12. Start more of the 187 maps in the game: 20 missions and 41 custom maps are not started.
13. The rock table: a blast next to rock, in the game.
14. Walls that can be knocked down, and dungeon doors. How a wall takes damage is read in the
    program first.
15. Stacked buildings: decide whether to spread them, drop the extras or leave them (**Maxx444
    decides**), then build it.
16. Leftovers: the three Orc Town Halls with no room, the farm not accounted for in "Never Give
    Up", "Louis' Revenge", the four custom starts where a Blacksmith has no room, two-player
    custom maps, and whether the demo and test levels are kept.
17. "Race: Random" replaces the side the map gives: look for a way to hold the side from the map
    itself.

**D. Missions: reading only**

18. ~~The kind of goal and the rescue count of all 24 missions, read from the level header
    (0x8E, 0x92) and printed with the objective text by one command.~~ **Done 2026-11-29:**
    `w1r-port goals` (section 6).
19. Doors and exits (terrain markers 12 and 32): confirm them in the program, then write them
    into the map.

**E. Housekeeping**

20. Automated tests for the readers and the map writer. **Started 2026-11-29:** 14 tests
    (section 8). Not yet covered: the terrain and tileset readers, the map writer as a whole.
21. Clear the style warnings from the lint.
22. Confirm the unit-data layout against a published PUD format description.
23. The stand-in suggestion (pull request 1) waits for Maxx444's review. It no longer merges
    cleanly with `main` and needs a small merge by hand.

**ONHOLD, waiting for Beau's answer**

- The route by which units reach single player (section 5).
- Terrain art through the loader instead of files swapped on disk (section 5).
- A unit's card picture delivered by the loader (in a test copy it is done by files on disk,
  see section 5), where the carrying pictures go, and a building's size in the game
  (section 5). The art itself is items 5 and 6.
- Spells, summoned creatures' timed life and upgrades: where such rules live depends on the route.
- A goal that ends a single-player mission, briefings, and the missions played in order
  (section 6). Reading the goals is item 18.
- Packaging (section 7).

**Waiting, but not on Beau**

- How the computer plays (keeps and rebuilds its starting force), and after it the Orc attack
  routes: the third and fourth jobs, in their turn. Two pieces of them are converter work and
  need nothing from the loader (the list of what the computer starts with, and the route file,
  written beside each map); they can be brought forward on Maxx444's word.
- The Warcraft I balance switch: **parked**.
- Warcraft I and Warcraft II units in one match: a separate project.

## 1. Reading Warcraft I (done)

- [x] Every level file reads cleanly: 71 of 71 (by the tool, `w1r-port check`)
- [x] Tilesets, terrain files, tile tables for roads, walls, trees and rubble
- [x] Unit types 0-51 named, with hit points, armor, damage, range, cost and build time read
      from the game program
- [x] Warcraft I's damage rule read from the program
- [x] Saved games of the 1994 game (the fan levels): map, units, sides, gold and lumber
- [x] What a dead unit, a dead body and a computer side's "reminder" look like in a unit list
- [x] **The numbers come from the player's own program when the tool runs** (2026-11-29). No
      table of game numbers is typed into the code any more. `Warcraft.exe` is checked to be
      the build the addresses belong to (1.0.0.2762) and refused otherwise. By the tool: all
      60 type numbers compared equal to the typed ones before those were removed, and the 187
      maps came out byte for byte the same
- [x] Sight: each type uncovers a square 5, 7, 8, 9 or 11 map cells wide (`w1r-port units`)
- [x] Walking pace of every unit, from the unit script (ticks to cross one cell)
- [x] Equipment upgrade prices (750 and 1500 gold) and the ten research times
- [x] What every spell costs to cast, and what its routine does (2026-11-29, `w1r-port units`):
      Healing 3 magic a hit point, Far Seeing and Dark Vision 50, Invisibility and Unholy
      Armor 125, Raise Dead 70 a body, the two great summons 255, Spiders and Scorpions 60
      each, Rain of Fire and Poison Cloud 50
- [x] The six spells' research prices: 750, 1500 and 3000 gold, twice over (slots 3 to 8)
- [ ] Which research slot is which spell; the Keep and Castle step

## 2. Writing Warcraft II maps and tilesets

Terrain and tilesets:

- [x] A Warcraft I tileset as Warcraft II tileset files, classic and HD (by the tool; PUDForge
      draws it)
- [x] Forest in the game, HD (2026-11-25)
- [x] Forest in the game, classic graphics, with the water colours fixed (2026-11-25)
- [x] Trees can be cut and leave stumps (in the game, 2026-11-25)
- [x] Dungeon in the game, HD and classic graphics (2026-11-24, Human mission 4)
- [x] Swamp in the game, HD: ground, roads and trees right (2026-11-28, Human mission 3)
- [x] Swamp in the game, classic graphics (2026-11-28). The road tiles look like grey-green
      speckles on mud, which was first logged as a fault. It is not one: that is Warcraft I's own
      1994 road art, copied pixel for pixel (checked against the tile data; colours at most 8 of
      255 apart). 26 of the 71 levels use swamp
- [ ] **DO IT NOW (13)** Rock table: a blast next to rock, in the game
- [x] Roads drawn by Warcraft I's own piece rule (decoration: Warcraft II has no road rule)
- [x] Wall runs from level files: laid by Warcraft I's own piece rule, as terrain that blocks
      (in the game 2026-11-28, Human mission 9: the walls round the Orc base stand)
- [ ] **DO IT NOW (14)** Walls that can be knocked down, dungeon doors

Maps:

- [x] A level as a `.pud` the game loads in a custom game (Human mission 1, played to victory
      2026-11-25 and again 2026-11-27)
- [x] Stock Warcraft II units stand in for Warcraft I's
- [x] Buildings placed by their stand-in's real size, men moved off a building's ground, ground
      under buildings made buildable (in the game, 2026-11-27: the Town Hall in "Lands End")
- [x] `w1r-port install` copies tilesets and maps into a test copy, never the real install
- [ ] The side the map gives you is kept when the setup screen says "Race: Random". Seen
      2026-11-28: it is not. Random made the player Orc in four games out of five, and then every
      Human unit and building in the map came out as its Orc counterpart

Unit numbers carried inside each map:

- [x] Hit points (in the game, 2026-11-27: Peasant 40, Town Hall 2500, Knight 90, catapult 120)
- [x] Armor and damage (in the game: Knight armor 5, damage 1-14)
- [ ] Footman's damage line read off the screen
- [x] One cost seen: Town Hall 400 gold and 400 lumber
- [ ] Costs and build times checked for the rest
- [ ] Sight and speed (not carried). Both are read now (section 1). Sight could go into a
      map's unit data but is left as it is until it is looked at in a game: Warcraft I's
      units see far less (a Footman 2 cells each way, Warcraft II's 4). Speed cannot go into
      a map: Warcraft II keeps it in its unit script
- [ ] Upgrades (Warcraft II's own still apply on top)
- [ ] Spells and magic
- [ ] Warcraft I's damage luck rule (cannot live in a map)
- [ ] The Keep and Castle upgrades (a Town Hall of 2500 upgrades to a Keep of 1400)

## 3. Fan levels: checks still open

Done:

- [x] 45 levels collected and sorted, with a guide and a list of file fingerprints
- [x] All 45 convert (by the tool)
- [x] The dead and the reminders are left out
- [x] "Lands End" played, 2026-11-27: loads, plays, numbers right, Orc base as its maker drew it

Checked in the game on 2026-11-28 (Claude playing; details in `docs/formats.md`, "Four checks"):

- [x] **Stacked buildings: the game keeps one of each pile.** "Cort's Moat!!" has 19 farms on one
      spot; the food limit showed 9 (a hall and two farms)
- [x] **Stacked men: the game keeps one per cell.** "Never Give Up" showed 84 men where the map
      has 90 with 6 extra on shared cells; "Cort's Moat!!" 53 for 54
- [x] **No room: the building is left out.** "Sir Lothar": the Blacksmith that reaches off the
      map's edge is not there
- [x] Buildings on water are left out ("Never Give Up": three farms piled on water)

So what is still to do:

- [x] **Stacked men are spread out** (decided by Maxx444, 2026-11-28). The first man on a cell
      stays; each further one goes to the nearest free cell he could walk to from there. 552 men
      in 19 levels. In the game the same day: "Never Give Up" starts with all 90 men (84 before)
- [ ] **Stacked buildings are still written as piles**, so the game keeps one of each: a level
      that piled 19 farms starts 72 food short. Left for the units and buildings port
- [x] A big pile, in the game 2026-11-28: "Das Moat New" had 39 Ogres, 10 catapults and 5 Grunts
      of the computer's on one cell. They now stand as one solid block in that corner of the map
- [ ] The three Orc Town Halls with no room (not looked at: they are the computer's, out of sight)
- [ ] One farm in "Never Give Up" unaccounted for (13 food expected, 9 shown)
- [ ] "Louis' Revenge": drawn almost wholly with tiles the game's own maps never use

Not known and not blocking:

- [ ] How the computer plays a base it did not build (in "Lands End" it defended and never
      attacked in 80 minutes)
- [ ] Two parts of the save file not worked out (at 0x9362 and 0xFB42)

## 4. All of Warcraft I's own levels as maps

Built (by the tool, 2026-11-28: `w1r-port all` writes 187 maps, none fails, no unit left out):

- [x] All 12 Human missions
- [x] All 12 Orc missions
- [x] All 42 custom maps, one map per possible start (158 maps)
- [x] The 4 demo levels and the test level (built like the rest; whether they are worth keeping
      is not decided)

Started in the game (it loads, the ground, buildings and units are right at the start):

- [x] Human mission 1 (played to victory twice)
- [x] Human mission 3 (swamp, 2026-11-28)
- [x] Human mission 4 (dungeon; 2026-11-24: Ogres fight, walls hold, the Lothar rescue works)
- [x] Human mission 9 (swamp, two computer sides, walls; 2026-11-28)
- [x] Orc mission 1 (swamp, the player is Orc; 2026-11-28)
- [x] Custom map one_d01 (dungeon; 2026-11-28)
- [ ] The other 20 missions and 41 custom maps: built, not started in the game
- [ ] Any mission played through other than Human mission 1

Known gaps in these maps:

- [ ] 4 custom-map starts where a Human Blacksmith has no room (one_f01 starts 2 and 4, one_s01
      starts 1 and 3): the game will leave it out
- [ ] Two-player custom maps make the second player a computer

## 5. Units and buildings port (started 2026-11-28)

This is where the stand-ins are replaced. So far it is built through the Mod Loader's extension
format (`.w2rx`).

**Decided by Maxx444 on 2026-11-29: the extension route is not the way for single player.** An
extension runs only in an Arcade game, which is a multiplayer game. It keeps its uses in
multiplayer for now. Single player (the campaign, a custom scenario against the computer) needs
a different approach. **Which one is not chosen yet**, and nothing is built for it. What carries
over whatever the route: the converted art, the frame order read from the unit scripts, the
voice lists and the numbers.

Decided by Maxx444 on 2026-11-28:

- **Units replace the stock Warcraft II ones** (the loader renames and redraws a stock unit),
  because the maps, the computer's scripts and the buttons all name stock units. Adding them as
  new units beside Warcraft II's is for a separate project (both games' units in one match),
  which has its own session. The art is built once and serves both.
- **Buildings get Warcraft I's size and the cells Warcraft I gives them** (Town Hall 3 x 3,
  Blacksmith 2 x 2), not the stand-in's.

First trial, one unit (the Human Footman):

- [x] How the loader takes a unit with its own art, read from its sample extension: an HD sheet,
      a sheet of team-colour masks, and a classic sprite it can make itself from the HD sheet
- [x] Warcraft I's Footman art rebuilt in Warcraft II's frame layout (`w1r-port unit footman`):
      60 frames and 60 masks, checked by eye as a grid
- [x] The loader's own tool packs it and reads it back, both ways: as a replacement ("Renames
      Footman to Footman with its own art") and as a new unit (`--new-slot 20`: "Adds Footman
      (Warcraft I) (type 20, like Footman), trained at Barracks, with its own art")
- [x] Size beside Warcraft II's Footman, as a mock-up at game scale
      (`out\game-test\2026-11-28-footman-size-mockup.png`): shorter (248 pixels against 321,
      facing down) but wider (285 against 225); the two read as much the same size
- [x] **Seen in the game, 2026-11-29** (an Arcade game on `W1 human06` against the computer,
      hosted with Maxx444): the Barracks has a fifth button, W, "Train Footman (Warcraft I)",
      400 gold; the unit comes out with 60 hit points, Warcraft I's art and the player's colour
      on its shield. Pictures in `out\game-test\2026-11-29-*.jpg`
- [x] Size beside a Warcraft II Footman in the game: the two stand the same size, Warcraft I's
      wider and squatter, as the mock-up said
- [x] The order of the frames now comes from the two games' unit scripts, not from the eye
      (2026-11-29). The by-eye order had two walking rows the wrong way round (9 and 11). The
      trial package in the loader's folder (0.3.0) still has the old order
- [x] **Card pictures for the nine units, built (2026-11-29). UNTESTED IN THE GAME.** The
      face in the selection panel and on the train button. `w1r-port icons` puts Warcraft I's
      nine pictures and their player's-colour masks into copies of Warcraft II's portrait
      sheets, HD and classic, in the frames of the stock units they replace; `install ... icons`
      puts the four sheets into the test copy (done; the copy's own are kept in `stock-backup`).
      Checked by eye as a grid, `out\game-test\2026-11-29-icons-*.png`. Which picture a unit
      shows was read from both programs' tables
- [ ] The nine card pictures seen in a game, HD and classic, with the player's colour
- [ ] **ONHOLD** The card pictures for players: files on disk work only in a copy of the game.
      The loader's extension format refuses `icon` and `portrait` in a unit entry (asked of its
      tool, 2026-11-29); its conversion bundles do carry portrait sheets
- [ ] **ONHOLD** **Portrait.** As a new unit in number 20 it wears Alleria's portrait: 20 is her number,
      and the loader (tool 2.3.0) has no setting for a unit's portrait. As a replacement it will
      wear the Warcraft II Footman's. A Warcraft I portrait needs something from the loader.
      Maxx444 asked on 2026-11-29 to try Danath's number, 46, for a footman-like face:
      `w1r-port unit footman --new-slot 46`, package 0.3.0, installed; not seen in a game yet
- [x] **Voice.** In number 20 it spoke with Alleria's nine lines (Maxx444, 2026-11-29). Fixed in
      the package: Warcraft I's Human lines go over them (`w1-footman-new` 0.2.0, "Replaces 9
      game sounds"). The replacement package puts them over Warcraft II's shared Human voice
      (22 files). Not heard in a game yet

After the trial:

- [x] **Units with a true Warcraft II counterpart, first batch, built (2026-11-29). UNTESTED IN
      THE GAME:** Footman, Peasant, Knight, Archer, Lothar (`w1r-port unit human`) and Grunt,
      Peon, Catapult (`w1r-port unit orc`), each in place of its counterpart, with Warcraft I's
      voice and numbers. The tick is for building: the loader's tool packs both packages and
      reads them back, and nothing more is known
- [x] **The Human Catapult joins the batch, built (2026-11-29). UNTESTED IN THE GAME.** It takes
      the place of Warcraft II's Ballista: the same unit number (4), and Warcraft II's own sprite
      file for the Ballista is named `catapult.grp`. `w1r-port unit hcatapult`, and part of
      `unit human` (package 0.5.0, six units; the loader's tool reads it back as "Renames
      Ballista to Catapult with its own art")
- [x] **Its shot is the stone, not the Ballista's bolt** (by the tool, 2026-11-29). Both of
      Warcraft I's catapults throw the same stone. A map's own unit data holds what each unit
      shoots, so every map now gives the Ballista the Catapult's shot (13 in place of 14; read
      back from a built map). The 187 maps are rebuilt; the 45 fan maps are not. The package
      says it as well, for Arcade games on any map: the loader's rules take a `missile` number,
      and its tool reads ours back ("missile 13")
- [ ] The stone seen flying from the Human Catapult in a game
- [ ] **DO IT NOW (1, 2)** **Seen in a game:** none of the nine yet. As extensions they can only
      be seen in an Arcade game (multiplayer) with both packages added
- [ ] **ONHOLD** **A route for single player** for these units (see the decision of 2026-11-29
      above): not chosen, not started. Four routes were put to Beau on 2026-11-29: files on disk
      in a copy of the game, a Warcraft I conversion in the loader (preferred), a plugin of our
      own, and extensions made to apply in single player
- [ ] **DO IT NOW (3)** Left out of the first batch: Ogre (it shares a stand-in with the Raider;
      a suggestion is open), Skeleton (its HD sheet has a size the rule does not explain), Daemon
      (Warcraft II's flies, and its walking script is not decoded)
- [ ] A worker carrying gold or lumber: separate sprites, no place for them in a unit entry.
      **DO IT NOW (6)** for the pictures; **ONHOLD** for where they go
- [ ] **DO IT NOW (4)** The units with only a stand-in (Raider, Spearman, Conjurer, Warlock,
      Cleric, Necrolyte ...): their rows can be worked out the same way
- [ ] **DO IT NOW (4)** Warcraft I's unit art, HD and classic, for all of them
- [ ] Warcraft I's building art at Warcraft I's sizes and cells (decided, see above); the map
      writer then reads the port's sizes and stops moving things. **DO IT NOW (5)** for the art.
      **ONHOLD** for the size in the game: an extension has no setting for it, and Beau was asked
- [ ] Names, tooltips, portraits. **DO IT NOW (8)** for names and tooltips. Portraits: the
      nine built units have theirs (above); the rest follow with their units
- [ ] Sounds. Built and not heard in a game: the Human and Orc voices, in the first batch's two
      packages. **DO IT NOW (7)** for what is missing: weapons and buildings
- [ ] **ONHOLD** Spells, and summoned creatures with a timed life
- [ ] **ONHOLD** Upgrades
- [ ] The Warcraft I balance switch (**parked**, plan item 5)
- [ ] **ONHOLD** Terrain art delivered by the loader instead of files swapped on disk (**needs
      Beau**; asked 2026-11-29)

## 6. Missions (not started)

- [ ] Goals (Human mission 1: build 6 farms and a barracks). Lead, 2026-11-29: the level header
      has a mission-flags byte (0x8E) and a rescue count (0x92); the flags fit ten levels
      (tutorial, destroy, rescue). See `docs/references/war1edit-war1load-reference-2026-11-29.md`.
      **Read for every level, 2026-11-29** (`w1r-port goals`): the goal byte fits all 24
      missions and all 71 levels (the two tutorials, the two rescues, "save tower" in Orc
      mission 6, every two-player map, every dungeon custom map). What the game does for
      each bit is still War1Edit's description, not read in the program. **ONHOLD** for a goal that ends the mission: triggers
      run only in an Arcade game
- [ ] **DO IT NOW (19)** Dungeon doors and mission exits (terrain markers 12 and 32, same
      reference)
- [ ] Orc attack routes (the fourth job, in its turn)
- [ ] How the computer plays: keeps and rebuilds what the level gave it. **Third job** after the
      units port and the unit numbers (Maxx444, 2026-11-29; plan item 4;
      `docs/w1r-port-ai-reminder-system-subplan.md`)
- [ ] **ONHOLD** Briefings
- [ ] **ONHOLD** All 24 missions playable in order

## 7. Packaging (not started)

- [ ] **ONHOLD** Campaign data pack
- [ ] **ONHOLD** Offer it to Beau as a total conversion on the Mod Loader page, or install by
      file. Whether he would accept a Warcraft I conversion was asked on 2026-11-29

## 8. Housekeeping

- [x] Repository on GitHub: `Maxx444/w2rML-w1r-port`, public since 2026-11-29, our code under
      the MIT licence
- [x] Plans reviewed and corrected, 2026-11-29 (`docs/plan-review-2026-11-29.md`; the sub-plans
      are `docs/w1r-port-*.md`)
- [x] No Blizzard art, sound or maps in the repository; everything the tools write is ignored
- [x] Claude can drive the game itself for tests (2026-11-28). It needed the "run as
      administrator" compatibility setting taken off Battle.net, and clicks sent as press, short
      wait, release
- [ ] Automated tests: 14 since 2026-11-29 (`cargo test`). Seven need no game: the frame
      rows, the walking pace, and a map's unit data (numbers going in, the Human Catapult's
      shot, a building's fields). The others read the installed game where there is one
      (every level file reads with nothing left over, the goal bytes, the program's numbers)
      and pass idle where there is none. Not covered: terrain, tilesets, the map writer as a
      whole
- [ ] Clear the style warnings from the lint
- [ ] Confirm the unit-data layout against a published PUD format description

## Decisions waiting for Maxx444

See "Open questions" in `docs/plan/warcraft-1-port-plan.md`.

- ~~How the computer should play (item 4)~~ decided 2026-11-29: the third job
- A Warcraft I balance switch (item 5)
- ~~When to talk to Beau about a total conversion entry (item 3)~~ done 2026-11-29: notes and
  questions sent; his answer is awaited
- Stacked buildings: spread them, drop the extras or leave them ("Do it now", item 15)
- The stand-in suggestion in pull request 1 ("Do it now", item 23)

## How to keep this file

Tick a box only after seeing it work, and add the date. When a box is ticked from a game, say
which level. Update the two counts at the top whenever a level is built or played.
