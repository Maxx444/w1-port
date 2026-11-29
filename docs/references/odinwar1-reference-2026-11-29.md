# OdinWar1 (guffzilla/war1): what it is, the permission, and how the port uses it

Read on 2026-11-29 from https://github.com/guffzilla/war1 (two commits, both 2026-11-28).

## What it is

A rebuild of Warcraft I, and beside it Warcraft II, written in Odin with Go services for
multiplayer, ladder and replays ("Arena"). It plays from the player's own installed game files.
The Warcraft I part is `games/warcraft1/` (91 files): the simulation, the computer player
(construction, production, routes, spells, targets), walls, harvesting, vision, the campaign,
a map editor of its own.

**It is taken from the same program the port reads.** Its comments cite routine and table
addresses in Warcraft I Remastered's `Warcraft.exe`, and they are the addresses the port found
on its own:

| Address | OdinWar1 calls it | The port's own reading |
|---|---|---|
| `005095A0` | unit creation; starts a summoned creature's lifetime at 255 | unit creation; sets the "was there at the start" mark during level set-up (`docs/formats.md`) |
| `00708288` | summoned creature lifetime interval | 45 for the five summoned kinds (withering) |
| `0070842C`, `00708464` | gold and lumber, in tens | the same tables, the same unit |
| `004EB6B0` | level loader; keeps the pointer to the routes | level loader |
| `00506040` | the computer's new unit, route draw | the computer's new unit |

So a claim in OdinWar1 can be checked by opening the address it names.

## Licence and provenance

- The repository has **no licence file**.
- Its own `SOURCE-PROVENANCE.md` says public-release clearance "is not established", that
  tables in it are values taken out of the executable, and that it should not be called a
  clean-room implementation.
- Its author says it is unfinished and that much of it is untested.

## The permission

Guffzilla gave it to Maxx444 in a direct message on **2026-11-28**: Maxx444 may "do whatever you
want with it", and the project can go on as Maxx444's own. He made the repository public the
same day so that others could read it too. On 2026-11-29 he added that our tools may be pointed
at his repository to learn from it, and offered to work on the port himself.

What that covers: his own writing. What it cannot cover: anything in it that is Blizzard's (the
tables taken from the executable). And it is his word in a message, not a licence file; if his
code is ever copied into this repository in bulk, ask him to add a `LICENSE` to his first.

## How the port uses it

1. **As an index.** Take the address and the description from OdinWar1; read the behaviour and
   the numbers from the program ourselves. With matching addresses this costs minutes.
2. **Nothing counts until read by us.** The table in the broader plan ("What we take from
   OdinWar1") gets a date when a routine has been read in the program. Without a date it is a
   lead.
3. **Code may be ported** where it fits and has been checked that way, with a note of where it
   came from. Its tables are not copied: the port reads them from the player's own install.
4. **The Warcraft II part is not used.** The port runs inside Warcraft II Remastered and needs
   no rebuilt Warcraft II.

## Files most useful to the port

| Need | File in `games/warcraft1/` |
|---|---|
| The computer's attack routes | `native_ai_routes.odin` (`00505F00` choose, `00505FC0` next point, `00506760` waiting at a point) |
| What the computer builds and when | `native_ai_production.odin`, `native_ai_construction.odin` (timers from the level header) |
| Unit numbers and the hit rule | `rules.odin` |
| Sight and fog | `native_vision_data.odin` (fog tables at `0070A508`) |
| Walls being attacked and built | `native_wall_attack.odin`, `native_wall_construction.odin` |
| Order of a unit's animation frames | `animation.odin` (the script runner, `004F3500`), `native_motion.odin` |
| Voices and alerts | `native_scenario_events.odin` |
| The campaign | `campaign.odin` |
