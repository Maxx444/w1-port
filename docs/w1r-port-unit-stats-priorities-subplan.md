# Draft: Unit Stats, Priorities & Production Tables for w1r-port

**Project:** Maxx444/w2rML-w1r-port (w1r-port)  
**Date:** 2026-11-29  
**Status:** Draft for review  
**Priority:** Second subplan (after units & buildings port)

## Standing, 2026-11-29: DO IT NOW

No part of this plan waits for Beau's answer (see `TRACKER.md`, "Do it now", items 9 to 11).
Proposed order: read the tables from the installed program; then the gaps (sight, speed,
research, spell costs, the Keep and Castle step); then the checks in the game. The computer's
production weights go with the third job and wait for its turn.

**Done 2026-11-29:** the tables are read from the installed program when the tool runs (the
typed numbers are gone; the 187 maps came out byte for byte the same); sight, walking pace,
the equipment upgrade prices and the ten research times are read (`w1r-port units`,
`docs/formats.md`); so are the six spells' research prices and what every spell costs to cast.
Which research slot is which is read from the game's own command buttons. **Still open:** the
checks in the game, and the Keep and Castle step, which is not a Warcraft I number (Warcraft I
never upgrades a Town Hall). Maxx444 decided on 2026-11-29 to take it away altogether
(`docs/formats.md`, "The Keep and Castle step").

**PLUGIN** (the interim choice of the same day; `TRACKER.md`, "Do it now", list F): the
numbers a map cannot carry go into the port's own plugin, which reads them from a file the
converter writes: spell costs, research prices and times, walking speed, and one blow in
five missing. Sight can travel in a map and does not need the plugin.

**The balance module (2026-11-30).** Maxx444 un-parked the balance switch and folded it into
the plugin: every number in this plan is its content, under one switch that defaults to
Warcraft I's numbers on a Warcraft I map. This plan's tables are what the module is fed
from. The maps keep the numbers they carry (decided 2026-11-30); the plugin adds what a map
cannot carry and puts Warcraft II's numbers back when the switch says so. Still to read for it: magic regained over time, food for each farm, gold and lumber
for each trip, the cost of a repair, and the timers of the timed spells in seconds.

## Purpose

Centralize accurate Warcraft I unit and building stats (HP, armor, damage, range, cost, build time, sight, speed) plus production priorities and weights so the converter and any future AI plugin read from one authoritative set of tables.

Today the converter embeds a subset of numbers directly into PUDs. The goal is to move that data into a single source (later consumed by `.w2rx` or the plugin) that matches w1r.

**Baseline rule:** Every number and priority must be checked against **w1r (Warcraft I Remastered)**.  
OdinWar1 supplies reverse-engineered native tables as a design reference only.

## Scope

- **Done:** hit points, armor, both damage parts, range, gold, lumber and time for all 52 types, read from the program's tables; and the hit rule (routine `004DA8FA`: one blow in five misses).
- **Real gaps:** sight (not a number per unit: a routine per sight width, table at `0x7082C0`), speed (in the unit scripts), the ten research kinds' prices and times, spell costs, the Keep/Castle upgrade path, and the computer's production weights (`004DC560`) and timers (level header, 0x3A).
- Production priorities and weights (which units the computer prefers to build, and in what order).
- Alignment with the unit type IDs and footprint sizes established by the units & buildings port.

## Review, 2026-11-29

*Reviewed 2026-11-29 against the working folder, the game tests of 2026-11-28/29, OdinWar1 and War1Edit (`docs/plan-review-2026-11-29.md`).*

- **"Single source" should mean the player's own program.** Today the numbers are typed into
  `crates/w1-formats/src/level.rs`. The cleaner form for a public repository is to read the
  tables from the installed `Warcraft.exe` by address when the tool runs (it needs the install
  anyway), after checking it is the build we know. That also settles "which value when classic
  and w1r differ": the installed game's.
- OdinWar1's tables are an index to the addresses, not a source of numbers (broader plan,
  reuse rule).
- The luck rule cannot live in a map; it belongs to the plugin, as the plan already says.

## Goal

- One data file (or set of tables) that the converter and AI plugin both consume.
- PUDs written with correct stats without hard-coded stand-ins.
- Computer production behavior that can later be driven by the same tables.
- Clear provenance: each value notes whether it came from w1r observation, classic war1, or OdinWar1 reference (and was validated).

## Architecture

- Converter reads the tables when writing unit records into PUDs.
- Future Mod Loader extension or AI plugin reads the same tables for runtime decisions (rebuild costs, production choices).
- Tables live in the repo as data (TOML, JSON, or Rust constants generated from a source file). No Blizzard assets.

## Phased implementation

1. **Inventory existing numbers**
   - List every stat the converter currently embeds.
   - Cross-check against TRACKER notes and in-game observations already recorded.
   - Flag missing or unconfirmed values (sight, speed, remaining costs, etc.).

2. **Extract / confirm from w1r**
   - For each unit/building, record the authoritative w1r values.
   - Note any differences from classic war1 or from OdinWar1 recovered tables.
   - Prefer w1r when they differ.

3. **Production priorities & weights**
   - Recover the computer’s build preferences (from OdinWar1 native tables as reference, validated against w1r behavior).
   - Capture relative weights or ordered lists so the AI plugin can later use them.

4. **Single source of truth**
   - Design a simple table format the converter can load.
   - Replace hard-coded values in the PUD writer with lookups.
   - Keep the tables versioned and easy to diff.

5. **Validation**
   - Re-convert a few official maps.
   - Confirm in-game HP, armor, damage, and cost match w1r.
   - Document any values that cannot live in a PUD (damage luck, certain upgrades) and note they belong in the plugin.

## Validation plan

- Select units that already have in-game checks (Peasant, Town Hall, Knight, catapult) and re-verify after the table change.
- Add 3–5 more units that were previously unconfirmed.
- Compare production order on one or two computer-heavy maps against w1r observation.

## Open questions

- Best on-disk format for the tables (TOML vs JSON vs generated Rust).
- How much of the Keep/Castle upgrade path and spell data belongs here versus the units port or a later plugin.
- Whether production weights should be pure data now or wait until the AI plugin is started.
- Exact source for any value that differs between classic war1 and w1r.

## Dependencies

- Units & buildings port (subplan 1) should supply the final unit type IDs and footprint sizes.
- Feeds the reminder/rebuild plugin (costs and unit types) and later attack-route force selection.
- Does not block art work; can proceed in parallel once IDs are stable.

---

*Subplan for Maxx444/w2rML-w1r-port. Derived from the broader plan and TRACKER unit-stat notes.*
