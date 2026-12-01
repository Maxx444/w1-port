# Review: Warcraft I terrain delivered by the port's plugin

**Project:** Maxx444/w2rML-w1r-port (w1r-port)
**Date:** 2026-11-30 (UTC)
**Status:** A review, asked for by Maxx444 on 2026-11-30. **Nothing here is built.** Decided the
same day: it is a fallback only, to be looked at again only if Beau's answer on a Warcraft I
conversion is a no. For Maxx444's own testing it is never needed: files on disk in a copy of
the game already do the job.

A word on the name: "served by the plugin" means the plugin hands the game Warcraft I's file,
on the player's own computer, at the moment the game opens its own. It has nothing to do with
sending files to other players.

## The question

Should Warcraft I's terrain art reach the game through the port's own plugin, instead of
through files swapped on disk?

One thing first, because the wording is easy to get wrong: the terrain does not come "through
the map" today. A map says which tile goes where and names one of Warcraft II's four tilesets.
The Warcraft I look comes from files put on disk in that tileset's place, in a test copy of the
game (`w1r-port install`). A plugin would change where those files come from. The maps would
stay exactly as they are.

## What a plugin would give

- **Switching per map.** Warcraft I's terrain only when one of the port's maps loads; a stock map
  keeps its own.
- **No crash on stock maps.** With Warcraft I's forest files left in the forest tileset's place,
  a stock forest map crashes when a tree is cut (`docs/formats.md`). Per-map switching removes
  the cause.
- **No second copy of the game.** It would work in the real install, where today the terrain
  needs a separate copy of about 4 GB.

## Why it should be possible

- The Mod Loader does the same thing itself for extension units: its log shows it hooking the
  game's file-opening and texture-reading routines ("extart: hooked SFileOpen", "hooked
  TextureFileRead", "hooked GameMapInit"). So the method works in this game, and the routines
  have names.
- The loader's plugin guide says a hook on a routine that other hooks already sit on joins
  their chain. A hook of ours on the same routines need not fight the loader's.
- A native plugin may read files from a folder of its own. The loader's data folder for plugins
  (64 files, 16 MiB) is too small: the three tilesets are about 60 files and, written to decode
  fast, about 70 MB, almost all of it the three HD sheets.

## What would have to be served

For each of the three tilesets, the files `w1r-port tileset` writes (about 20 each): the classic
tileset files (`.vr4`, `.vx4`, `.cv4`, `.ppl`) and the three tile tables (walls, trees, rock)
under `Art\bgs`; the HD sheet and the water sheet with their frame lists under `Art\hd\bgs`; the
classic-graphics sheet, its frame list and the minimap colours under `Art\hd\classic`.

## What it costs

- **It is the dangerous kind of plugin work** (`hooks.raw`): outside the loader's crash guard,
  and broken by any game patch until the routines are found again.
- **Two paths to get right:** classic graphics and HD read different files by different
  routines.
- **Knowing the map early enough.** The hook has to know that the map being loaded is one of the
  port's before the first tileset file is asked for.
- **Stale pictures between maps.** The game, or the loader, may keep a tileset in memory from one
  map to the next (the loader has an art cache). Going from one of our maps to a stock one must
  not show the wrong ground.
- **Every step needs a look in the game.**
- **It may be thrown away.** The loader already paints a conversion's terrain in memory, for
  Rituals of Rebirth. If Beau accepts a Warcraft I conversion, the loader does all of this and
  the plugin's terrain work is not needed.

## What has to be learned before building

1. Whether the loader gives a plugin those routines by name. The plugin's frame will look the
   names up when it writes its probe file (a lookup only; nothing is hooked or read).
2. In what order the game asks for the tileset files when a map loads, classic and HD, and
   whether the map's path is known by then.
3. Whether a tileset stays in memory between maps, and what clears it.
4. Whether the tree, wall and rock tables are read through the same routine as the pictures.

## How it sits with the plugin's terms

The plugin was started on the term "rules, not art". This review softens that to **"rules
first; terrain under review"**. Unit art stays out of the plugin: it has the extension route in
multiplayer, and a conversion or files on disk for single player.

## A note on load times

Serving terrain from a plugin does not by itself make a map load faster or slower: the game
decodes the same pictures either way. What does matter is how those pictures are written, and
that was changed on 2026-11-30 (`docs/formats.md`, "Load times").
