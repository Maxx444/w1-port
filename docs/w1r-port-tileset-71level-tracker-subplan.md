# Draft: Tileset Edge-Case Checklist & 71-Level Conversion Tracker for w1r-port

**Project:** Maxx444/w2rML-w1r-port (w1r-port)  
**Date:** 2026-11-29  
**Status:** Draft for review  
**Priority:** Sixth subplan (supporting / parallel work)

## Purpose

Finish the foundation work that is still open: remaining tileset and terrain edge cases, plus a clear tracker for converting all 71 official Warcraft I levels.

This work can proceed in parallel with unit ports, stats tables, and AI plugins. It does not block them, but cleaner terrain and a complete level set improve every later test.

**Baseline rule:** All visual and placement results must be checked against **w1r (Warcraft I Remastered)**.

## Scope

**Tileset / terrain edge cases (from TRACKER §2):**
- Rock table: a blast next to rock, verified in-game.
- Wall runs from level files, breakable walls, dungeon doors.
- Any remaining visual mismatches on forest, swamp, or dungeon after the current exports.

**71-level conversion tracker (from TRACKER §4):**
- Human missions (9 remaining after 1, 3, 4).
- 12 Orc missions.
- 42 custom maps (each with possible alternate starts).
- Decision on the 4 demo levels and the test level.
- Stacked buildings still written as piles (game keeps only one); stacked men already spread.

## Goal

- Every remaining terrain edge case either fixed or explicitly documented as matching w1r.
- A living checklist showing which of the 71 official levels convert cleanly, load in W2R, and have been played at least once.
- Stacked-building handling decided or deferred with a clear note.

## Architecture

- Converter continues to emit tileset files and PUDs.
- Edge-case fixes land in the tileset exporter or map writer as needed.
- Tracker lives in `TRACKER.md` (or a companion checklist) and is updated only after in-game or tool verification.

## Phased implementation

1. **Edge-case inventory**
   - List every open terrain item from TRACKER §2.
   - Reproduce each in a minimal test map or an official level that exhibits it.
   - Record the current visual result versus w1r.

2. **Rock table & walls**
   - Fix or confirm the rock-blast case.
   - Implement or document wall runs, breakable walls, and dungeon doors.
   - Validate in-game on the levels that use them.

3. **Stacked buildings**
   - Decide whether to spread, drop extras, or leave as-is for the units port to resolve.
   - Document the decision and any remaining food/placement impact.

4. **71-level sweep**
   - Convert the remaining official levels in batches (Human, then Orc, then custom).
   - For each: confirm the tool writes a valid PUD, the map loads in W2R, and (where practical) play far enough to see terrain and starting units.
   - Update the tracker with date and verification method.

5. **Demo / test levels**
   - Decide keep, convert-for-reference, or skip.
   - Note the decision in the tracker.

## Validation plan

- Rock-blast and wall cases: side-by-side with w1r on the same level.
- At least one newly converted Human mission, one Orc mission, and one custom map loaded and briefly played in W2R.
- Tracker counts at the top of TRACKER.md updated whenever a level moves from “built” to “played.”

## Open questions

- Best way to handle stacked buildings without waiting for the full units port (spread, cull, or leave).
- Whether alternate starts on custom maps need separate PUDs or a single map with notes.
- How much of the wall/door logic can live in the tileset export versus needing runtime help.
- Priority order inside the 71 (campaign first vs. custom maps that stress edge cases).

## Dependencies

- Mostly independent; can run in parallel with subplans 1–5.
- Cleaner terrain and a larger set of playable maps make unit, AI, and briefing tests easier.
- Stacked-building decision may be informed by the units & buildings port (real footprint sizes).

---

*Subplan for Maxx444/w2rML-w1r-port. Derived from TRACKER §§2 and 4 and the broader plan.*
