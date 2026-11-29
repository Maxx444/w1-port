# w1port Broader Plan vs OdinWar1

**Project:** Maxx444/w2rML-w1port (w1port)  
**Reference:** OdinWar1 (guffzilla/war1)  
**Date:** 2026-11-28  
**Status:** Draft for review

## Purpose

This document provides a structured comparison between **w1port** (the Rust converter that lets Warcraft I content run inside Warcraft II Remastered via the W2R Mod Loader) and **OdinWar1** (the Odin/SDL3 + Go from-scratch recreation of Warcraft I and II).  

It identifies what can be reused, what must be adjusted, and how the comparison informs a phased plan. Subplans for individual topics (AI reminder system, attack routes, unit tables, etc.) can be derived from this document later.

## Baseline

**w1r (Warcraft I Remastered) is the functional baseline.**  
All behavior, stats, AI (reminders, rebuilds, routes, focus, production), unit rules, terrain handling, and conversion output must be checked against w1r.  

OdinWar1 (guffzilla/war1) is a useful reference for reverse-engineered native logic and recovered tables from classic **war1**, but it is not the authority. Every concrete claim taken from it must be validated against w1r before it is treated as correct for w1port.

## Comparison Table

| Aspect | w1port (Maxx444/w2rML-w1port) | OdinWar1 (guffzilla/war1) | Reuse / Value for w1port | Adjustments / Notes | Use Cases |
|--------|-------------------------------|---------------------------|--------------------------|---------------------|-----------|
| **Primary goal** | Converter: play W1 content inside W2R via Mod Loader (PUDs + tilesets + .w2rx) | Full from-scratch recreation of W1 + W2 (Odin/SDL3 + Go services) | High-level AI behavior reference; unit/building priority tables | Different runtime target (W2R engine vs own engine) | W1 campaign/custom maps in W2R; parity reference |
| **Architecture** | Rust Cargo workspace (CLI converter + formats lib) | Odin client + Go multiplayer/account services | Patterns for data-driven AI, reminder system | Keep Rust; plugin for runtime behavior | Conversion pipeline + future plugin |
| **Content loading** | Reads W1R files (.bin, .vmp, tilesets); writes PUDs + tileset files | Native loaders + editors | Format insights already used; attack route tables | Already largely independent | Level conversion (71 levels) |
| **Tilesets / terrain** | Exports classic + HD (forest/swamp/dungeon); road/wall/tree tables | Own rendering + editors | Validation of tile classes, edge cases | Already advanced in w1port | In-game visual parity |
| **Unit stats / balance** | Embeds HP, armor, damage, cost into PUDs; stand-ins today | Recovered native tables + production weights | Priority tables, original stats for fidelity | Move to .w2rx / plugin later | Accurate combat numbers |
| **AI — reminder / rebuild** | Not yet implemented (parked, plan item 4) | Native reconstruction: reminder records, rebuild on original coords, retrain to posts | **Direct reference** for the plugin design | Must live in plugin (cannot be in PUD) | Computer keeps starting base |
| **AI — routes / focus / production** | Routes present in level files; not yet consumed | Weighted attack routes, focus/target selection, worker allocation | Route data + priority logic | Routes may need triggers or plugin | Authentic computer attacks |
| **Map editing** | Converter + PUDForge for validation | Integrated map editors | Placement rules, stacked unit handling | Spreading already done for units | Clean PUDs |
| **Multiplayer** | Via W2R (stock + Mod Loader). Must preserve all existing **w1r** multiplayer functions; only add to or enhance them. Goal: keep using the W2R multiplayer system. | Custom authoritative services (Go) separate from the client; full multiplayer reimplementation for OdinWar1. | Less direct (different stack). w1port stays on the W2R path so **w1r** multiplayer behavior is retained and can be extended. | Single-player / computer AI first; multiplayer later via existing W2R systems. No loss of **w1r** multiplayer features. | Custom games and campaigns against computer or other players inside W2R, with full **w1r** multiplayer compatibility |
| **Status / maturity** | Converter strong on terrain/maps; AI and full units pending | Advanced AI reverse-engineering; full engines WIP | Provenance-tracked native behavior | Cite source of borrowed ideas/code; port allowed under license | Evidence for design decisions |

## Broader Plan

### 1. Foundation (current focus)
- Finish converting all 71 official Warcraft I levels.
- Resolve remaining terrain edge cases (rock table blasts, wall runs, dungeon doors).
- Address stacked buildings (currently written as piles; game keeps only one).
- Keep the existing unit-spreading logic for stacked men.

### 2. Units & content fidelity
- Extract unit stats, priorities, costs, and production weights from OdinWar1 native tables.
- Align them with what w1port currently embeds in PUDs.
- Prepare the data for the future .w2rx extension (art, sounds, names, spells) so numbers live in one place.

### 3. Computer AI (plugin path)
- Implement the AI Reminder System first (design already drafted).
  - Snapshot starting buildings and fighters on match start.
  - Rebuild on original coordinates / retrain fighters to posts.
  - Skip workers and the two castles.
- Layer attack routes and focus/target selection afterward, using OdinWar1 as the behavioral spec.
- All runtime AI that cannot live in a PUD goes into a W2R Mod Loader plugin (`game.read` + likely `hooks.raw`, `affects_simulation: true`).

### 4. Missions & packaging
- Encode mission goals, victory conditions, and **campaign briefings / cinematics**.
- Briefings and cinematics are content that sit on top of the converted maps; they can be authored once the maps load cleanly and do not block unit or AI work.
- Package as a Mod Loader total conversion (or campaign data pack once terrain/art path is settled with the loader maintainer).
- Fog of war (campaign): optional one-time prompt at total-conversion install (“keep current W2R fog” vs “prefer w1r-style while conversion is active”). If the prompt is not built or fails, fall back to the player’s current W2R setting. Detailed w1r-style fog parity deferred. Multiplayer does not override the host’s options.

### 5. Cross-project reference process
- Maintain a living “What we take from OdinWar1” section (or companion doc) so later subplans stay aligned.
- Note the source of any borrowed ideas or ported code so they can be checked against w1r. Code from OdinWar1 may be used or ported under its license and with Guffzilla’s permission, provided it does not contain leaked PlayStation source code.

## Suggested Subplans (ordered)

1. **Units & buildings port** (art, sizes, names, tooltips, portraits, sounds, basic spells/upgrades) — highest priority; establishes real W1 units and correct placement sizes.
2. **Unit stats, priorities & production tables** — data fidelity for HP/armor/damage/cost and production weights (feeds converter and AI).
3. **AI Reminder System** (design draft already exists) — first runtime AI piece.
4. **Attack routes consumption** (draft exists) — second runtime AI piece.
5. **Campaign briefings & cinematics** — mission presentation layer (goals, briefings, cutscenes). Can start once maps are playable; does not block units or AI.
6. **Tileset edge-case checklist** & **Full 71-level conversion status tracker** — supporting / parallel work.
7. **Multiplayer** — preserve every existing w1r multiplayer function and only add to or enhance it, using the W2R multiplayer system. Comes after single-player content (units, AI, missions) is solid so nothing is lost. Multiplayer defaults to the match host’s options without interference from the conversion.

## Notes
- This is a planning document only. No code or repo changes are implied until explicitly requested.
- OdinWar1 code may be used or ported where it fits w1port’s architecture, under its license and with Guffzilla’s permission. Exclude any leaked PlayStation source code. All behavior must still be validated against w1r.

## Credits / Acknowledgments

- **Warcraft I Remastered (w1r)** — functional baseline for all behavior, stats, AI, and conversion output.
- **OdinWar1 (guffzilla/war1)** — reference for reverse-engineered native AI logic (AI Reminder System, attack routes, focus, production priorities) and recovered data tables from classic war1. Relevant logic and code may be ported where it fits w1port’s architecture and is validated against w1r. Guffzilla has given permission to use the source as we see fit under the license, excluding any leaked PlayStation source code.
- **W2R Mod Loader** — runtime platform for playing converted w1port content inside Warcraft II Remastered.

---

*Draft for Maxx444/w2rML-w1port. Comparison and plan based on project TRACKER.md, plan docs, and prior review of OdinWar1 / guffzilla/war1.*
