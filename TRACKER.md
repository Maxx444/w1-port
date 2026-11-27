# Build tracker

Where the Warcraft I port stands, as a checklist. Last updated 2026-11-27.

A box is ticked only when the thing was **seen working**, and the line says how: "in the game"
means played in Warcraft II Remastered, "by the tool" means checked by reading files back.
The plan behind the phases is in `docs/plan/warcraft-1-port-plan.md`; the evidence for each item
is in `docs/formats.md` and `docs/phase0-findings.md`.

## At a glance

| | Total | Built as maps | Played in the game |
|---|---|---|---|
| Warcraft I's own levels | 71 | 2 | 2 |
| Fan levels of 1995-96 | 45 | 45 | 1 |

The 71 are 24 campaign missions, 42 custom maps, 4 demo levels and 1 test level.
By tileset: 27 forest, 26 swamp, 18 dungeon. All 45 fan levels are forest.

**Next up:** the short round of map checks (section 3), then converting all 71 levels (section 4).

## 1. Reading Warcraft I (done)

- [x] Every level file reads cleanly: 71 of 71 (by the tool, `w1port check`)
- [x] Tilesets, terrain files, tile tables for roads, walls, trees and rubble
- [x] Unit types 0-51 named, with hit points, armor, damage, range, cost and build time read
      from the game program
- [x] Warcraft I's damage rule read from the program
- [x] Saved games of the 1994 game (the fan levels): map, units, sides, gold and lumber
- [x] What a dead unit, a dead body and a computer side's "reminder" look like in a unit list

## 2. Writing Warcraft II maps and tilesets

Terrain and tilesets:

- [x] A Warcraft I tileset as Warcraft II tileset files, classic and HD (by the tool; PUDForge
      draws it)
- [x] Forest in the game, HD (2026-11-25)
- [x] Forest in the game, classic graphics, with the water colours fixed (2026-11-25)
- [x] Trees can be cut and leave stumps (in the game, 2026-11-25)
- [x] Dungeon in the game, HD and classic graphics (2026-11-24, Human mission 4)
- [ ] Swamp in the game: never looked at. 26 of the 71 levels use it
- [ ] Rock table: a blast next to rock, in the game
- [x] Roads drawn by Warcraft I's own piece rule (decoration: Warcraft II has no road rule)
- [ ] Wall runs from level files, breakable walls, dungeon doors

Maps:

- [x] A level as a `.pud` the game loads in a custom game (Human mission 1, played to victory
      2026-11-25 and again 2026-11-27)
- [x] Stock Warcraft II units stand in for Warcraft I's
- [x] Buildings placed by their stand-in's real size, men moved off a building's ground, ground
      under buildings made buildable (in the game, 2026-11-27: the Town Hall in "Lands End")
- [x] `w1port install` copies tilesets and maps into a test copy, never the real install
- [ ] The side the map gives you is kept when the setup screen says "Race: Random"

Unit numbers carried inside each map:

- [x] Hit points (in the game, 2026-11-27: Peasant 40, Town Hall 2500, Knight 90, catapult 120)
- [x] Armor and damage (in the game: Knight armor 5, damage 1-14)
- [ ] Footman's damage line read off the screen
- [x] One cost seen: Town Hall 400 gold and 400 lumber
- [ ] Costs and build times checked for the rest
- [ ] Sight and speed (not carried)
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

Open, one game each:

- [ ] **Stacked buildings.** 86 buildings in 17 levels stand on exactly the same spot as another
      (farms on farms). What does the game keep? Level to try: "Cort's Moat!!"
- [ ] **Stacked men.** About 600 men stand on a cell the save's own map gives to another unit.
      Do they all appear?
- [ ] **No room.** 4 levels where a bigger Warcraft II building overlaps a neighbour wherever it
      is put (three Orc Town Halls, one Blacksmith)
- [ ] 4 buildings in 3 levels that reach onto water, trees or a wall
- [ ] "Louis' Revenge": drawn almost wholly with tiles the game's own maps never use

Not known and not blocking:

- [ ] How the computer plays a base it did not build (in "Lands End" it defended and never
      attacked in 80 minutes)
- [ ] Two parts of the save file not worked out (at 0x9362 and 0xFB42)

## 4. All of Warcraft I's own levels as maps

- [x] Human mission 1
- [x] Human mission 4 (dungeon; in the game 2026-11-24: Ogres fight, walls hold, the Lothar
      rescue works)
- [ ] The other 10 Human missions
- [ ] The 12 Orc missions
- [ ] The 42 custom maps (each has several possible starts)
- [ ] Decide what to do with the 4 demo levels and the test level

## 5. Units and buildings port (not started)

Through the Mod Loader's extension format. This is where the stand-ins are replaced.

- [ ] Warcraft I's unit art, HD and classic
- [ ] Warcraft I's building art at Warcraft I's sizes (Town Hall 3 x 3, Blacksmith 2 x 2); the
      map writer then reads the port's sizes and stops moving things
- [ ] Names, tooltips, portraits
- [ ] Sounds
- [ ] Spells, and summoned creatures with a timed life
- [ ] Upgrades
- [ ] The Warcraft I balance switch (**parked**, plan item 5)
- [ ] Terrain art delivered by the loader instead of files swapped on disk (**needs Beau**)

## 6. Missions (not started)

- [ ] Goals (Human mission 1: build 6 farms and a barracks)
- [ ] Orc attack routes
- [ ] How the computer plays: keeps and rebuilds what the level gave it (**parked**, plan item 4)
- [ ] Briefings
- [ ] All 24 missions playable in order

## 7. Packaging (not started)

- [ ] Campaign data pack
- [ ] Offer it to Beau as a total conversion on the Mod Loader page, or install by file

## 8. Housekeeping

- [x] Private repository on GitHub
- [x] No Blizzard art, sound or maps in the repository; everything the tools write is ignored
- [ ] Automated tests: there are none yet
- [ ] Clear the style warnings from the lint
- [ ] Confirm the unit-data layout against a published PUD format description

## Decisions waiting for Maxx444

See "Open questions" in `docs/plan/warcraft-1-port-plan.md`.

- How the computer should play (item 4)
- A Warcraft I balance switch (item 5)
- When to talk to Beau about a total conversion entry (item 3)

## How to keep this file

Tick a box only after seeing it work, and add the date. When a box is ticked from a game, say
which level. Update the two counts at the top whenever a level is built or played.
