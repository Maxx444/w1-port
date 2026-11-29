# Plan review, 2026-11-29: suggested edits

Asked for by Maxx444. Read for this: the renamed repository's `main` (20 commits ahead of the
working folder: the eight `docs/w1r-port-*.md` plans and the renamed crate), the working
folder's uncommitted work, `guffzilla/war1` (OdinWar1), the Mod Loader limits note, and this
session's game tests of 2026-11-28 and 29. Each item says which file it is for.

**Applied on 2026-11-29**, on Maxx444's word, to the plan files named below, after reading his
conversation with Guffzilla (the permission is recorded in
`docs/references/odinwar1-reference-2026-11-29.md`). Three items are code work and were only
written into the plans, not built: E16 (read the tables from the installed program), E19 and
E22 (the converter writes the reminder list and the route file). The corrections to the loader
limits note were made in the local copy, which is not in the repository.

## What the review found

1. **The plans were written from an older state than the work.** The sub-plans say nine Human
   missions and all Orc missions remain; the working folder has all 71 levels built (187 maps),
   walls placed, stacked men spread, and a Warcraft I Footman seen in a game. That work is not
   committed, so anyone planning from GitHub plans from a stale tracker.
2. **The two sides have diverged.** GitHub renamed the crate `w1port` to `w1r-port` and edited
   README, TRACKER, `formats.md` and the plan; the working folder edited the same files and
   added `unitart.rs` under the old crate name. They need bringing together once, soon.
3. **OdinWar1 is taken from the same program we read.** Its comments cite routine addresses in
   Warcraft I Remastered's `Warcraft.exe`, and they match ours: `005095A0` (unit creation),
   `00506040` (the computer's new unit), `004EB6B0` (level loader), `0070842C` (gold table),
   `00708288` (summon lifetime). So "check it against w1r" is cheap: open the same address.
4. **OdinWar1 has no licence file**, and its own `SOURCE-PROVENANCE.md` says public-release
   clearance "is not established" and that its tables are values moved out of the executable.
   Our plans say code may be ported "under its license". There is no licence to port under.
5. **Our repository is public now** (its description still says "private"). No private words
   were found on `main` (checked for the Windows folder name, e-mail and keys).
6. **The limits note is sound where it could be checked**, with four corrections from the game
   (below). It was written without the game installed.

## Suggested edits

### All plans: put the real state in first

- **E1 (TRACKER, all sub-plans).** Bring the working folder and GitHub together, then correct
  the counts every sub-plan quotes: 71 of 71 levels built (187 maps, one per possible start),
  6 played; fan levels 45 built; walls placed but not breakable; stacked men spread.
- **E2 (README).** "Today it only reads Warcraft I" is out of date; the description on GitHub
  says private. Say what it does now and that the repository is public.

### Broader plan (`w1r-port-broader-plan-vs-odinwar1.md`)

- **E3. Reword the reuse rule.** Replace "may be used or ported under its license" by what is
  true: OdinWar1 has no licence; Guffzilla has given permission (record where and when he said
  it, in `docs/references/`); his permission cannot cover what is Blizzard's in it (the tables).
  Working rule that needs no legal answer: **take the address from OdinWar1, read the behaviour
  and the numbers from the program ourselves.** That is the "validate against w1r" the plan
  already demands, and with matching addresses it costs minutes per routine.
- **E4. Add a checking column.** In "What we take from OdinWar1", one row per routine:
  OdinWar1 file, address, what it claims, "read by us on (date)". A claim without a date is a
  lead, not a fact.
- **E5. Add the second reference.** War1Edit (read 2026-11-29,
  `docs/references/war1edit-war1load-reference-2026-11-29.md`) names the level-header fields:
  mission flags, rescue count, the computer's group sizes and building timings. Ten levels fit.
- **E6. Move mission goals earlier.** The plan puts goals in phase 4. The header's flags byte
  gives every mission's kind of goal (tutorial, destroy, rescue, reach the exit) for all 24 at
  once. Reading it is a small converter job that unblocks the briefings plan.
- **E7. State how things are tested**, once, here: an extension runs only in an Arcade game;
  an Arcade lobby is listed to mod players; the game must be signed in or Create does nothing;
  on the test copy use `W1 ...` maps only.

### Units and buildings (`...units-buildings-port-subplan.md`)

- **E8. Replace the first open question with the answer.** The extension format is known and
  tried: unit fields `slot, name, like, art, art_eras, train, hotkey`; `rules.units`; `sounds`
  by game path; `w2r-loader extensions pack` and `check`. `w1r-port unit footman` builds one.
- **E9. Record the decisions already taken** (Maxx444, 2026-11-28): units **replace** stock
  ones; buildings get Warcraft I's size and cells; both games' units in one match is a separate
  project.
- **E10. Swap phase 3's order.** "Classic first, then HD" costs double. The loader's `pack`
  makes the classic sprite from the HD sheet by itself (seen: "made from the HD art, 60 frames
  of 72x72"). Do HD; classic comes free.
- **E11. Do not drop the placement workaround in phase 2.** An extension cannot change a
  building's footprint (limits note L22). Until a hook or a loader field exists, the map writer
  must keep placing by the stand-in's size. Make phase 2 depend on that answer.
- **E12. Add a step before converting more units: read the frame order from the game's unit
  script**, not by eye. Both OdinWar1 (`animation.odin`, routine `004F3500`) and War1Edit point
  at it. Thirty units converted on a guessed order would all need redoing.
- **E13. Portraits and voices: write down the limit.** A new unit in a free number keeps the
  hero's portrait and voice (20 is Alleria's; seen in game). There is no portrait field.
  So: free numbers only for creatures where that is bearable, and portraits go on the list of
  asks to Beau.
- **E14. Sounds are simpler than phase 5 assumes.** Warcraft I has one voice per race (Human:
  five "what", two "yes", three annoyed). Replacing Warcraft II's shared Human and Orc sets does
  every unit at once. The loader takes Warcraft I's 8-bit 11 kHz files as they are (L25).

### Unit stats (`...unit-stats-priorities-subplan.md`)

- **E15. Mark what is done.** Hit points, armor, both damage parts, range, gold, lumber and
  time are read for all 52 types, and the hit rule is found (`004DA8FA`). The real gaps are:
  sight (a routine per width, table at `0x7082C0`), speed (in the unit scripts), the ten
  research kinds' prices and times, spell costs, and the computer's production weights
  (`004DC560`; timers in the level header at 0x3A).
- **E16. Make "single source" mean the player's own program.** Today the numbers are typed into
  `level.rs`. For a public repository the cleaner form is to read the tables from the installed
  `Warcraft.exe` by address at run time (the tool needs the install anyway), with a check that
  it is the build we know. That also answers "which value when classic and w1r differ".

### AI reminder system (`...ai-reminder-system-subplan.md`)

- **E17. Settled 2026-11-29: it is the third job** (Maxx444). The question was: The broader plan makes it the third job; Maxx444
  parked "how the Warcraft I computer plays" earlier (plan, open question 4). One of the
  two has to change.
- **E18. Use what is already read.** `docs/formats.md`, "Reminders of the lost", has the
  mechanism from the program itself: the "was there at the start" mark (`0x0400`), the reminder
  left behind (`0x0200`, routine `00509B20`), the rebuild (`005057B0`, `00506A5B`) and the new
  unit (`00506040`). The sub-plan can cite it instead of "design reference only".
- **E19. Let the converter write the reminder list.** The snapshot at match start is the hard
  part of milestone 1: the safe plugin calls hide what the fog hides (L10), so `game.read` alone
  cannot see the computer's base. But the converter already knows every unit the computer
  starts with. Write that list beside the map, keyed by the map's hash; the plugin then needs
  only "did it die" and "build it again".

### Attack routes (`...attack-routes-subplan.md`)

- **E20. Phase 1 is done; say so.** The layout is in `docs/formats.md`: a first list of
  `{chance, offset}` pairs, then routes of `{units, x, y}` points; 20 levels have routes; the
  chances add up to 100 in all of them.
- **E21. Fix the data model.** A route belongs to the map, not to a player. Each **point**
  carries a unit count, so `min_force` on the route is wrong. Group size comes from the level
  header (first group at 0xA2, largest at 0xC0, growth at 0xAC), not from the route.
- **E22. Write the route file from the converter now.** It costs little and gives the plugin
  work real data from day one.

### Campaign and briefings (`...campaign-briefings-subplan.md`)

- **E23. The inventory step can be a command.** Each level file holds its objective text
  (offset at 0x94) and its goal flags (0x8E). `w1r-port` can print all 24 in one run.
- **E24. Name the blocker plainly.** Triggers run only in Arcade games; a single-player
  campaign ignores them (L1). So campaign goals need either Beau's change or the plugin
  (`MissionWon` exists as a symbol). Put it first in the asks.

### Multiplayer (`...multiplayer-subplan.md`)

- **E25. Start with what Warcraft I Remastered actually offers.** The plan promises to keep
  "every existing w1r multiplayer function" without listing one. The files have `two_*` maps
  and a two-player flag (0x20). List what exists before promising parity.
- **E26. Add the facts from the game.** Multiplayer with the port means Arcade games only;
  maps sent to other players may not carry unknown sections or unit numbers 34, 36, 37, 48, 54.

### Tilesets and the 71 levels (`...tileset-71level-tracker-subplan.md`)

- **E27. Add a shipping rule found by a crash.** With the Warcraft I forest files in place of
  Warcraft II's, a **stock** forest map crashes when a tree is cut (twice, 2026-11-28; the
  routine at `0x4EB464` swaps a tree's tile for its stump). So Warcraft I terrain must be
  switched in per map, never left in place of a stock tileset. That rules out "forest goes in
  the forest slot" as a plain file swap for players.
- **E28. Add one test.** Cut a tree on a Warcraft I map.
- **E29. Close two open questions.** Alternate starts: decided, one map per start. Doors and
  exits: the terrain markers are 12 and 32 (War1Edit's names; to be confirmed in the program).

### Limits note (kept out of the repository): corrections from the game

- **L1.** "Looks and names apply in single-player" is the core's text, but a plain
  Custom Scenario did not carry the extension and its screen offers no way to pick one
  (2026-11-28). Mark the single-player path as not found, not as supported.
- **L5.** Add: a new unit in a free number keeps that number's portrait and voice.
- **L3 / L4.** Add E27: replacing an era's files breaks stock maps of that era.
- **L2.** Confirmed in the log: "not an Arcade game: every mod feature is off".
- **Asks to Beau.** Add a fifth and sixth: a portrait per extension unit; a way to try an
  extension without a listed lobby.

## The three that matter most

1. **E1**: bring the folder and GitHub together, so plans describe the work.
2. **E3**: the reuse rule, because the repository is public and OdinWar1 has no licence.
3. **E19 and E22**: let the converter write the reminder and route lists now. They turn two
   plugin plans from "snapshot the game" into "read a file", and need no loader change.
