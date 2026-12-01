# Draft: Multiplayer for w1r-port

**Project:** Maxx444/w2rML-w1r-port (w1r-port)  
**Date:** 2026-11-29  
**Status:** Draft for review  
**Priority:** Seventh subplan (after single-player content is solid)

## Standing, 2026-11-29: waits for its turn (not ONHOLD)

The seventh job. It does not wait for Beau's answer: the extension packages (`.w2rx`) already
work in Arcade games and stay the multiplayer route. One small ask is with Beau, a test lobby
that is not listed to other players.

Since 2026-11-29 the port has an interim plugin for rules (`TRACKER.md`, "Do it now", list
F), single player first. A plugin that changes rules has to be on every machine of a
multiplayer game and to declare that it affects the simulation, so each of its rules needs
this looked at before it is switched on outside single player.

## Purpose

Preserve every existing Warcraft I Remastered multiplayer function and only add to or enhance it, using the Warcraft II Remastered multiplayer system.

w1r-port stays on the W2R path so w1r multiplayer behavior is retained and can be extended. No custom authoritative server is planned.

**Baseline rule:** All multiplayer behavior must be checked against **w1r (Warcraft I Remastered)**. Nothing that works in w1r multiplayer may be lost.

## Scope

- Custom games and campaigns against other players (or computer) inside W2R.
- Race/side selection, map transfer, and starting conditions that already work in w1r.
- Any w1r-specific multiplayer rules or options that must continue to function.
- Future enhancements (balance tweaks, extra options) only after parity is confirmed.
- Explicitly out of scope: replacing W2R’s multiplayer stack with a custom service.

## Review, 2026-11-29

*Reviewed 2026-11-29 against the working folder, the game tests of 2026-11-28/29, OdinWar1 and War1Edit (`docs/plan-review-2026-11-29.md`).*

- **List what Warcraft I Remastered offers first.** This plan promises to keep every existing
  w1r multiplayer function without naming one. The game's files have `two_*` maps and a
  two-player goal flag (0x20). Write down what exists before promising parity.
- **Facts from the game.** With the port, multiplayer means Arcade games: every machine needs
  the mod, and the lobby is listed to players with it. A map sent to other players may not
  carry unknown sections, nor units numbered 34, 36, 37, 48 or 54.
- On a two-player custom map today, the game gives player 2 to the computer.

## Goal

A player can host or join a W2R multiplayer game using a converted w1r-port map and experience the same multiplayer functions that exist in w1r, with the option to add enhancements later.

## Architecture

- Rely on stock W2R multiplayer + Mod Loader.
- Converted PUDs and any extension (units, briefings) must load correctly for every client.
- AI plugins (reminder/rebuild, attack routes) that set `affects_simulation: true` must be deterministic or host-authoritative so all clients stay in sync.
- No new netcode; peer messages only if the loader already provides a safe channel and they are required for consistency.

## Phased implementation

1. **Parity inventory**
   - List every multiplayer function observed in w1r (lobby options, race selection, map sharing, victory conditions, etc.).
   - Note which already work with converted maps in W2R and which need verification.

2. **Converted-map multiplayer smoke test**
   - Host a custom game with a converted official map.
   - Confirm all clients load the same tileset, units, and starting state.
   - Record any desync or missing option.

3. **Plugin determinism**
   - Ensure reminder/rebuild and attack-route logic produce identical results on every client when `affects_simulation` is set.
   - Prefer pure functions of shared game state over local randomness or unsynced timers.

4. **Enhancements (later)**
   - Only after parity: optional balance switches, extra lobby options, or quality-of-life features that do not remove existing w1r behavior.

5. **Documentation**
   - Note in the tracker and packaging docs that multiplayer uses the W2R system and that all w1r functions are preserved.

## Validation plan

- Side-by-side: same map in w1r multiplayer vs. converted map in W2R multiplayer.
- At least one 2-player custom game and one game that includes a computer opponent.
- Confirm no loss of lobby options, race handling, or victory detection that exist in w1r.

## Open questions

- Exact list of w1r multiplayer features that must be explicitly re-tested (needs a short play session or notes).
- Whether any Mod Loader extension requires extra sync steps for art or briefing data.
- How strictly AI plugins must avoid unsynced state when `affects_simulation: true`.
- Whether future enhancements should be exposed as lobby options or as in-game toggles.

## Host options

Multiplayer games default to the match host’s options without interference from the conversion. Any conversion-specific settings (including fog of war) are applied only for single-player / campaign use and do not override the host’s lobby choices. Fog-of-war style is decided at total-conversion install for campaign play; multiplayer leaves the host in control.

## Dependencies

- Foundation maps and tilesets must load for all clients.
- Units & buildings port and any extension must be present on every client.
- Reminder/rebuild and attack-route plugins should be deterministic before they are enabled in multiplayer.
- Campaign briefings are optional for custom multiplayer games.
- Comes last so single-player content is already solid and nothing is lost.

---

*Subplan for Maxx444/w2rML-w1r-port. Derived from the broader plan multiplayer row and the requirement to preserve all w1r multiplayer functions.*
