# Draft: AI Reminder System for w1r-port

**Project:** Maxx444/w2rML-w1r-port (w1r-port)  
**Date:** 2026-11-29  
**Status:** Draft for review  
**Priority:** Third subplan (after units & buildings port and unit stats tables)

## Standing, 2026-11-29: waits for its turn (not ONHOLD)

This is the third job and is not started before the first two. It does not wait for Beau's
answer: plugins run in single-player games. One piece is converter work that needs nothing from
the loader, the list of what the computer starts with, written beside each map. It can be
brought forward on Maxx444's word (`TRACKER.md`, "Do it now").

Since 2026-11-29 the port has an interim plugin for rules (list F there). This work goes into
that same plugin when its turn comes, and uses the same file the converter writes for each
map. Two things the loader's plugin guide settles for the design below: the safe calls give
orders only to the local player's own units, and there is no event for each tick. So giving
the computer its orders needs `hooks.raw`, as this plan already expected.

## Purpose

Approximate original Warcraft I computer AI behavior: when a computer player loses a building or fighter that was present at match start, rebuild or retrain it on (or as close as possible to) the original tile/post.

Workers and the two castles are **not** replaced this way.

This cannot live in a plain `.pud`. It requires a W2R Mod Loader plugin.

**Baseline rule:** All rebuild behavior, priorities, and resource checks must be validated against **w1r (Warcraft I Remastered)**.  
OdinWar1 supplies the reverse-engineered reminder/rebuild system as a design reference only.

## Scope

- Know the computer's starting buildings and fighters at match start (from the list the converter writes, not from a snapshot of the game: see the review below).
- Detect when a reminded entity is missing.
- Rebuild buildings on original coordinates when resources and an idle worker are available.
- Retrain fighters and send them to their original posts.
- Skip workers and the two castles.
- Prefer buildings over units when choosing what to rebuild next.

## Review, 2026-11-29

*Reviewed 2026-11-29 against the working folder, the game tests of 2026-11-28/29, OdinWar1 and War1Edit (`docs/plan-review-2026-11-29.md`).*

- **Order settled (Maxx444, 2026-11-29):** this is the third job, after the units port and the
  unit numbers. It is no longer parked.
- **The mechanism is already read from the program** (`docs/formats.md`, "Reminders of the
  lost"), so this plan does not rest on OdinWar1 alone:
  - every unit placed while a level is set up gets a "was there at the start" mark (`0x0400`);
  - when such a unit of the computer dies, its record becomes a reminder (`0x0200`, routine
    `00509B20`) that keeps what it was and where its post was;
  - buildings are rebuilt from reminders (`005057B0`, `00506A5B`); a new unit takes a
    reminder's post (`00506040`);
  - workers and unit types 48 and 49 lose the mark, so they are never brought back.
- **Let the converter write the starting list.** The plugin's safe calls hide what the fog
  hides from the local player, so `game.read` alone cannot snapshot the computer's base. The
  converter already knows every unit the computer starts with. It should write that list beside
  each map, keyed by the map's hash (a map sent to other players may not carry unknown
  sections). The plugin then needs only "did it die" and "build it again".
- That changes milestone 1: a logging-only plugin that reads the converter's list and reports
  which entries are gone, instead of one that snapshots the game.

## Goal

A converted map played against the computer in W2R shows the computer restoring its starting base instead of permanently losing buildings and fighters. Behavior matches w1r observation as closely as practical.

## Architecture

A 32-bit Rust plugin (cdylib) that:
1. Subscribes to `W2R_EVT_MATCH_START` and `W2R_EVT_MATCH_END`.
2. Reads what the computer starts with from the file the converter writes for each map. The game is not snapshotted: `game.read` cannot see what the fog hides (see the review above).
3. On a periodic check, detects missing reminded entities.
4. If the player has resources + an idle worker, triggers a rebuild/retrain on the original coordinates.

**Capabilities required:**
- `game.read` — poll unit lists and resources. The starting state comes from the converter's file, not from a snapshot.
- `hooks.raw` — almost certainly required to call game create/build functions or detour destruction. Flagged dangerous; needs two maintainer approvals.
- `affects_simulation: true` — changes gameplay for all players.

**Does not require:** `chat.*`, `net.send` (local AI only; multiplayer sync is deferred).

## Data model (sketch)

```rust
#[derive(Clone, Debug)]
pub struct Reminder {
    pub player: u8,
    pub kind: ReminderKind,      // Building or Unit
    pub unit_type: u16,          // W2R type id (mapped from W1)
    pub origin_x: i16,           // tile coords
    pub origin_y: i16,
    pub post_x: Option<i16>,     // for units: where to send after train
    pub post_y: Option<i16>,
    pub active: bool,            // still missing and should rebuild
}

pub enum ReminderKind { Building, Unit }

pub struct ReminderTable {
    pub reminders: Vec<Reminder>,
}
```

Pure logic (snapshot, mark missing, pick next rebuild) lives in a unit-testable module. Host glue is separate.

## Phased implementation

1. **Logging-only milestone**
   - Plugin that reads the converter's starting list and only logs which entries are gone (`game.read` only, no hooks).
   - Confirm in-game that the list matches the converted map.

2. **Single rebuild**
   - Add the least-dangerous path the maintainers will accept to create one building on its original tile.
   - Gate on resources + idle worker.
   - Validate on one official map.

3. **Full reminder table**
   - Buildings first, then fighters.
   - Skip workers and the two castles.
   - Rate-limit to roughly the original AI’s rebuild quota.

4. **Integration with unit stats tables**
   - Pull costs and unit type IDs from the single source established in subplan 2.
   - Use footprint sizes from the units port so placement is exact.

5. **Shared plugin with later AI**
   - Design so attack-route logic can live in the same DLL and share unit snapshots and resource checks.

## Validation plan

- Pick 2–3 official levels where the computer’s starting base is attacked early in w1r.
- Observe rebuild behavior in w1r (which buildings return, roughly when).
- After implementation, play the converted maps in W2R and compare.
- Document mismatches; treat w1r as the authority.

## Open questions

- Symbol availability: does the host expose unit lists, building lists, or player resources by name? Prefer named symbols over hard-coded addresses.
- Creation path: is there a safe host function to create a unit/building, or must we detour the game’s own create/build routines?
- Coordinate system: tile vs pixel, and whether W2R’s build placement accepts the exact original cell.
- Priority & rate: original AI has a quota (~2/3 workers on repair/rebuild). Start with “one rebuild at a time when idle worker exists”.
- Multiplayer: if `affects_simulation`, every client must run the same plugin. Peer messages may be needed later for consistency.
- Mapping: W1 type IDs → W2R type IDs must stay in sync with the units port and stats tables.

## Dependencies

- Units & buildings port (subplan 1) for real unit type IDs and footprint sizes.
- Unit stats, priorities & production tables (subplan 2) for costs and authoritative type data.
- Feeds attack routes (subplan 4) via a shared plugin and unit snapshots.

## Suggested first milestone

Plugin that reads the converter's starting list and only logs which buildings and units are gone (game.read only, no hooks). Once logging works in-game, add the actual rebuild via the least-dangerous path the maintainers will accept.

---

*Subplan for Maxx444/w2rML-w1r-port. Expands the earlier reminder plugin sketch; derived from TRACKER §6 and the broader plan.*
