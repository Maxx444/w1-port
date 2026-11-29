# Draft: Units & Buildings Port for w1r-port

**Project:** Maxx444/w2rML-w1r-port (w1r-port)  
**Date:** 2026-11-29  
**Status:** Draft for review  
**Priority:** First subplan (before stats tables, AI, or missions)

## Purpose

Replace the current Warcraft II stand-in units and buildings with real Warcraft I units and buildings inside Warcraft II Remastered, delivered through the W2R Mod Loader’s extension format (`.w2rx` or equivalent).

This is the largest remaining content gap. Correct building sizes also let the map writer stop shifting units off building footprints.

**Baseline rule:** All visual, size, name, and behavioral details must be checked against **w1r (Warcraft I Remastered)**.

## Scope (from TRACKER §5)

- Warcraft I unit art (HD and classic)
- Warcraft I building art at Warcraft I sizes (Town Hall 3×3, Blacksmith 2×2, etc.)
- Names, tooltips, portraits
- Sounds
- Spells and summoned creatures with timed life
- Upgrades
- (Parked) Warcraft I balance switch
- (Needs Beau) Terrain art delivered by the loader instead of disk swaps

## Goal

A converted map loads in W2R and shows authentic W1 units and buildings:
- Correct sprites / models for both graphics modes
- Correct footprint sizes so placement is exact
- Correct names, tooltips, and portraits
- Basic sounds and the most important spells/upgrades working

Everything else (full AI, briefings, multiplayer) can follow once units are real.

## Architecture

- Converter continues to write `.pud` files with unit type IDs that the port maps to W1 units.
- A Mod Loader extension (or data pack) supplies:
  - Art assets (sprites, portraits)
  - Metadata (names, tooltips, sizes, sounds, spells)
- Map writer reads the port’s declared building sizes and places units without the current stand-in size workarounds.

## Phased implementation

1. **Inventory & mapping**
   - Confirm the full unit/building list (types 0–51 already named in the converter).
   - Map each W1 type to a W2R extension entry.
   - Record footprint sizes from w1r.

2. **Sizes & placement**
   - Feed real building sizes back into the map writer.
   - Stop the current “move men off building ground” workaround once sizes are authoritative.
   - Validate on a few official maps (Human mission 1, Lands End, etc.).

3. **Art pipeline (classic first, then HD)**
   - Extract or recreate classic sprites/portraits.
   - HD variants second.
   - Keep assets out of the repo; deliver via the extension or install step.

4. **Names, tooltips, portraits**
   - Replace stock W2R strings with W1 names and tooltips.
   - Wire portraits.

5. **Sounds**
   - Select / attack / death / building sounds.
   - Match w1r where practical.

6. **Spells & upgrades (minimal set)**
   - Timed summons and the most visible spells.
   - Key upgrades.
   - Full spell suite can expand later.

7. **Integration & validation**
   - Load a converted map in W2R with the extension active.
   - Confirm units look, name, and size correctly.
   - Confirm the map writer no longer needs stand-in size adjustments.

## Validation plan

- Pick 3–5 official levels that show a representative mix of units and buildings.
- Compare screenshots / in-game appearance against w1r.
- Check footprint: a Town Hall occupies 3×3, a Blacksmith 2×2, etc.
- Document any remaining stand-in workarounds that can be removed.

## Open questions

- Exact Mod Loader extension format details for units/buildings (art slots, size fields, string overrides). Needs confirmation with the loader maintainer or existing examples.
- Source of art assets: extraction from w1r files vs. recreation. Must stay legal and out of the public repo.
- How many spells/upgrades are required for a first playable pass vs. later completeness.
- Whether classic and HD can share the same metadata and only swap art packs.

## Dependencies

- Foundation maps already convert and load (mostly done).
- Feeds directly into the next subplan (unit stats / priorities), because real unit IDs and sizes must exist before stats tables are finalized.

---

*Subplan for Maxx444/w2rML-w1r-port. Derived from TRACKER §5 and the broader plan.*
