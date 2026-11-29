# Draft: Attack Routes Consumption for w1r-port

**Project:** Maxx444/w2rML-w1r-port (w1r-port)  
**Date:** 2026-11-29  
**Status:** Draft for review  
**Priority:** Fourth subplan (after units port, stats tables, and reminder/rebuild plugin)

## Purpose

Warcraft I levels contain attack route data (waypoints / weighted routes the computer uses to send groups against the player).  
w1r-port already reads these from the level files but does not consume them.  
This subplan turns that data into runtime computer attacks inside Warcraft II Remastered via a W2R Mod Loader plugin.

**Baseline rule:** All route selection, timing, and force behavior must be checked against **w1r (Warcraft I Remastered)**.  
OdinWar1 supplies the reverse-engineered structure and weighting logic as a design reference; every concrete claim is validated against w1r before use.

## Scope

- Load route data for computer player(s) at match start.
- Periodically choose a route (weighted, matching original behavior as closely as possible).
- Gather a force and issue move / attack-move orders along the waypoints.
- Re-evaluate or switch routes when the current force is destroyed, blocked, or a cooldown expires.
- Do not send workers or the two castles on attack routes.
- Prefer the same plugin as the reminder/rebuild logic so unit snapshots and resource checks are shared.

Related systems (focus/target selection, full production priorities) sit next to routes but are out of scope for the first pass.

## Goal

On a converted map the computer periodically sends forces along the original routes toward the player, matching w1r observation as closely as practical.

## Architecture

Extend the computer-AI plugin (same DLL as the reminder/rebuild logic):

1. On `W2R_EVT_MATCH_START`, load route data for computer sides (from a sidecar the converter writes or from data the plugin can read).
2. Maintain a small state machine per computer player:
   - Idle / building
   - Gathering force for a route
   - Marching along the route
   - Engaging / retreating
3. Use `game.read` to inspect unit positions, resources, and the player’s base.
4. Use `hooks.raw` (or any safer host function that appears later) to issue move / attack-move orders.

**Capabilities required:**
- `game.read` — unit lists, positions, resources.
- `hooks.raw` — almost certainly needed to issue orders or call pathing. Flagged dangerous; needs two maintainer approvals.
- `affects_simulation: true` — changes gameplay for all players.

Multiplayer sync of AI decisions is deferred; first target is single-player / computer-vs-human parity with w1r.

## Data model (sketch)

```rust
#[derive(Clone, Debug)]
pub struct AttackRoute {
    pub player: u8,
    pub waypoints: Vec<(i16, i16)>, // tile coordinates
    pub weight: u16,                // selection weight
    pub min_force: u8,              // optional gate
}

#[derive(Clone, Debug)]
pub struct RouteState {
    pub current_route: Option<usize>,
    pub waypoint_index: usize,
    pub force_ids: Vec<u32>,        // unit handles currently assigned
    pub phase: RoutePhase,          // Gathering | Marching | Engaging
}
```

The converter already has (or can easily emit) the raw route tables. The plugin loads them at match start.

## Phased implementation

1. **Data plumbing**
   - Confirm the exact on-disk layout of routes in w1r level files.
   - Make the converter write a simple sidecar (JSON or binary) the plugin can load.
   - Validate a few official levels against w1r observation (which routes the computer actually takes).

2. **Single-route march**
   - Load one route for one computer player.
   - On a timer, gather a small force and issue move orders along the waypoints.
   - Confirm in-game that the units follow the path and reach the player’s side of the map.

3. **Weighted selection**
   - Implement the selection logic matching OdinWar1’s recovered weights (validated against w1r).
   - Switch routes when the current force dies or a cooldown expires.

4. **Integration with reminder/rebuild**
   - Share the same plugin so rebuild logic and attack logic use the same unit snapshots and resource checks.
   - Do not send workers or the two castles on attack routes.
   - Pull unit type IDs and costs from the stats tables (subplan 2).

5. **Focus / target refinement (later)**
   - Once basic routes work, layer the focus and target-selection rules from OdinWar1.

## Validation plan

- Pick 3–5 official levels that show clear computer attacks in w1r.
- Record (or observe) which routes are used and roughly when.
- After implementation, play the converted maps in W2R and compare.
- Document mismatches; treat w1r as the authority.

## Open questions

- Exact binary layout of route records in the original level files (needs a short RE pass or confirmation from existing notes).
- Whether the plugin should own force selection or simply consume a “send group N along route X” command that another system issues.
- Safest way to issue move orders without `hooks.raw` if a host function becomes available.
- Multiplayer: later, AI decisions must be deterministic or host-authoritative so all clients stay in sync.
- How route data should be packaged so the plugin can load it without hard-coded level knowledge.

## Dependencies

- Units & buildings port (subplan 1) for real unit type IDs.
- Unit stats, priorities & production tables (subplan 2) for force composition and costs.
- Reminder / rebuild plugin (subplan 3) for shared plugin infrastructure, unit snapshots, and resource checks.
- Does not block campaign briefings; can proceed once the reminder plugin skeleton exists.

---

*Subplan for Maxx444/w2rML-w1r-port. Expands the earlier attack-routes sketch; derived from the broader plan and prior review of OdinWar1.*
