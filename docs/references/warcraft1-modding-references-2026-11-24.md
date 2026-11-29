# Warcraft I modding references (read 2026-11-24)

Eight links from Maxx444, read for the Warcraft I port (`w2rML-w1r-port`), with the
links found inside them. Rule for all of it: forum posts and unlicensed tools are **hints**. A fact
goes into the port only after it is checked against the installed game, and no code is copied.

## What was read and what was not

| Link | Result |
|---|---|
| forum.war2.ru topic 3128, "Warcraft 1 modding" (2017-2021, 7 pages) | read in full |
| forum.war2.ru topic 4925, "Warcraft 1 custom missions" (2019) | read in full |
| ftp.war2.ru/war2/ | folder listing read, some sub-folders listed; nothing downloaded |
| ftp.war2.ru/war2/other/WarCraft1 related/ | listing read: two archives, **not to be used** (see below) |
| gamebanana.com/mods/403699, "First War Returns (FWR)" | read through the site's public data; nothing downloaded |
| discord.gg/b98J6ND7ya | the invite page only: server "war2 mods warehouse", Maxx444's own invite, 19 members. Channels need a login, so nothing inside was read |
| vogons.org t=84521 and t=66499 | **not read**: the site refuses automated readers, in the browser pane and through the fetch tool. To add them, paste the text or save the pages |

## Facts worth having

### Checked against our own files (true)

- **The "number lists" in a level are the computer's attack routes.** Zelya (topic 3128,
  2019-08-27) describes the data after the palette animation as two arrays: route entries
  `{i16 chance, u16 offset}` ended by -1, then for each route points `{i16 units, i16 x, i16 y}`
  ended by -1, the whole ended by a double -1. Checked 2026-11-24 on all 70 level files: 20 have
  routes, and in every one the chances add up to exactly 100 and every point lies on the map
  (0-63). One correction to the post: the offset counts 16-bit words from the start of this
  data, not bytes. Example, `human05`: 70% via (25,19) (35,24) (26,32) (15,42) (30,47) (35,48);
  30% via the same first four points, then (21,56) (29,58) (33,57).
- Zelya also names two header fields: 0xA2 is how many units make an attack group now (1 in the
  levels looked at) and 0xC0 the most it grows to (6 or 7). Read from the files; their effect
  is his claim, not checked.
- **A gold mine record** `52 6A 32 04 FE 1E` (Szwagier, 2017-09-25): x, y, type 0x32, owner 4,
  `FE`, amount. Same as what our reader found. He adds that positions are even numbers only.
- **Owner values** (Szwagier): 0 the player, 1-3 computer, 4 "you take control if you touch the
  unit". Matches how `human04` plays (Lothar and the wounded are owner 4).
- **The "Dragon" unit**: an invisible unit with the Ogre's icon, 250 hit points, cannot attack
  (Szwagier 2017-07-09, Zelya 2018-06-01). Matches the name table and hit-point table; "invisible"
  explains why no sprite could be found for those slots.

### Not checked yet (hints)

- **Cave exit.** Doomer's map tutorial (2019-07-14) marks cells "E = Cave exit. Heroes must step
  on it to end mission", beside T for trees and W for collision, in the second map file (our
  `.vcm`). That fits our value 32, the lit floor where the player starts in every dungeon
  mission. If right, it is the goal test for the dungeon missions.
- Doomer (2019-08-08) says bridges and doors are not in the passability file as shipped and
  had to be added by hand in his Tiled files.
- Level data is a structure of 0xBB8 bytes, also found inside a save file from offset 0x5AA
  (Zelya). A save is therefore a level plus live state.
- Limits and behaviour, from Szwagier's experiments: at most 200 units and buildings; the
  computer rebuilds a Barracks added to its start; removing its Lumber Mill stops it training
  archers and spearmen.
- Fonts are resources 213 and 214: header `first character, width in bytes (4 pixels each),
  height, 2`, then 2 bits per pixel (Zelya, 2019-08-13).
- Daemons take damage from a Cleric's healing; after killing Medivh the level still has to be
  played to its end (Zelya, 2018-05-28).
- DOS multiplayer runs over IPX; DOSBox as IPX server works without Hamachi.

## Projects and tools met

| What | By | Licence | Use for the port |
|---|---|---|---|
| war1gus (github.com/Wargus/war1gus) | Wargus team | GPL-2.0 | already our format reference: read, never copy |
| WinWar | Zelya | none seen; no download or source link in the thread, only videos | a C# rewrite made from the DOS program's disassembly, network-compatible with the original. His posts are hints; nothing else is available |
| First War Returns, FWR (gamebanana.com/mods/403699) | dannyldd; plugin work credited to edo-gorod / Mistral, upscaled art to InCos | CC BY-NC-ND 4.0: asking is needed to reuse or change any part | the closest thing to this project: Warcraft I remade inside classic Warcraft II (War2Combat), with its own Forest, Dungeon and Swamp tilesets. Alpha, first 5 Human missions, v2.0 from 2023-10. **Look, do not take**: its tilesets and art cannot go into ours |
| Danny's Insane Edition, DIE (gamebanana.com/mods/288701) | dannyldd | CC BY-NC-ND 4.0 | a Warcraft II campaign mod; the Mod Loader already offers it as a data pack |
| Tiled (mapeditor.org) + Tiled to Binary Converter 2 (gamephase.itch.io) | Thorbjørn Lindeijer; GamePhase | open source; not stated | how Doomer drew Warcraft I maps by hand. Not needed: we convert existing maps |
| WarDraft 1.4a | (artho.com link, old) | not stated | the classic tool for swapping entries in `DATA.WAR`. Not needed with the Remaster's loose files |
| WARCEDIT (cd.textfiles.com/gigagames5/DOS/EDITORS/WARCEDIT.ZIP) | BJ Pollard, mid-1990s | not stated | a fan map editor that writes `.sav` files; old fan maps were shared that way. Not fetched |
| ftp.war2.ru `Map related software` | various | mostly none stated | Warcraft II map tools (PUDDraft, PudBrowse, puddle, war2xed, udtaed, War2 Trigger Editor, warmaker). PUDForge covers our needs |
| ftp.war2.ru `Modding/Graphics` | various | mostly none stated | `GRP_Format.pdf`, palette editors, GRP converters, "Tile_Edit_by_Edo". The GRP document may help when unit sprites are converted. Not fetched |

## Not to be used

- `ftp.war2.ru/war2/other/WarCraft1 related/warcraft1.rar` and `warcraft1.22h.rar`: by their
  names and sizes these are copies of the game itself. Maxx444 owns Warcraft I; the port reads
  that install and nothing else.
- Szwagier's "hard campaign" (a changed `DATA.WAR` on files.fm): Blizzard's data file, altered.
- The FWR package's art, tilesets and plugins: see the licence above.

## Links inside the pages that could not be opened

- gamehacking.org thread 4436 (save-game hex values for units and buildings): certificate error.
- Three archived fan pages with Warcraft I `.sav` maps (geocities Colosseum/1334, members.aol.com
  heiska/ewc1, panesu.esu14.k12.ne.us dpelster) and oocities.org/tokyo/2077: the archive site is
  closed to the fetch tool, and the last one refused the connection.
- Doomer's Tiled files attached to the forum posts: attachments need a forum login.
- YouTube videos (WinWar progress, hard-campaign playthroughs, FWR demos): not watched.

## What this changes for the port

1. The attack routes can be carried into the converted maps' AI later; until now they were
   kept as numbers with no meaning.
2. The dungeon missions' goal ("bring them out") probably hangs on the value-32 cells.
3. Doors and bridges may need care: a second source says the shipped passability file leaves
   them out.
4. FWR shows the idea has been tried on classic Warcraft II with hand-made tilesets. Ours
   differs: Warcraft II Remastered, the Remaster's own Warcraft I art, converted from the
   player's install.

## Added later on 2026-11-24: the Vogons threads, fan maps, tools

Maxx444 pasted both Vogons threads, so they are read now.

### Vogons t=84521, "WinWar a Dos to WIN Sourceport for Warcraft 1" (2021)

- WinWar is Zelya's program; home page zelya.war2.ru (did not load on 2026-11-24), announced on
  the GOG forum (gog.com/forum/warcraft_orcs_and_humans/winwar, read). Windows and Android.
  Needs the player's own game files; the GOG version works, the floppy version does not.
- Its author says "rewritten from scratch"; MrFlibble, who followed it, says it is the DOS
  program decompiled and converted from assembly to C#, accurate enough to play in a network
  game against the original. No source and no licence were found anywhere; a GOG poster asked
  for GitHub and got none.
- Change log 2020-09 to 2021-06 (0.5.5 to 0.6.9; 0.7.2 by 2021-11) mentions a **Map Editor**
  from 0.6.2, and fixes to AI rebuilding, walls, scores, sound.

### Vogons t=66499, "Warcraft 1 user-made maps" (MrFlibble, 2019-2021)

- Blizzard released no map tools for Warcraft I, only the unit editor. BJ Pollard worked out
  the map format in 1995 and published an editor (WARCEDIT); its maps are ordinary **save files**
  and were passed around as such, some on PC Gamer cover discs.
- Where surviving maps are (all checked 2026-11-24, pages read, nothing downloaded):

| Source | Holds | Form |
|---|---|---|
| Internet Archive, item `MicrobossSuperFunLevels` (a 1996 shareware disc, ISO 36.6 MB) | folder `SUPERFUN/WAR1` with about 40 folders `MB1W` ... each one `.SAV` plus a text note | every save is exactly 68,122 bytes |
| Melle's Warcraft page (web.archive.org, geocities Colosseum/1334, 1999) | 39 zips, each described on the page: abbey, amazing, bullseye, center, dasmoat, deamons, demons, doomsday, fortres, freepeon, front, hellfort, hostage, jansaves, knight, lands, lothar, master, moat, never, no_rest, orcwrath, settle, spells, stand, thewall, traitors, ultimate, unholy, wall, save2, save3, save7, revenge1, revenge2, greatwar, dgrounds, torture, hordes | zip with a text file each |
| "Warcraft I - SAVs" (web.archive.org, members.aol.com/heiska, 1999) | 18: abbey, beware, bullseye, center, dasmoat, demons, fortress, freepeon, front, gemein, hellfort, jangames, landsend, master, settle, spells, traitors, walls | ARJ and zip |
| Kenny Chong (web.archive.org, geocities Tokyo/2077, 2000) | 4 Warcraft I levels (`kenny1_1` to `kenny1_4`), and 23 Warcraft II maps | zip |
| dpelster page | names only, downloads lost | - |

  The lists overlap heavily; roughly 50 to 60 different Warcraft I levels in all. Known authors
  from the pages: Cort Stowe (Abbey, Fortress, Traitors, The Settlement, The Eastern Front,
  Hell's Fortress, Demon Knight), Radboud Platvoet (The Ultimate Game), Louis Timmer (Revenge 1
  and 2, "a totally new map"), "Fredl" (Beware), BJ Pollard (Never Give Up, No Rest).
- Notes from Melle's page that matter for converting: a few levels (knight, spells, unholy) say
  they need `war_edit` settings "to play at the max", meaning changed unit numbers.
- The same thread points at 38 Warcraft II map pages (attachment `war2pages.txt`) and at the
  Polish game Polanie; neither is about Warcraft I's files.
- The user's own collection already has this disc's `WAR2` folder (under `Broken\Super Fun
  Levels`), but no Warcraft I saves were found on the PC.

### What it would take to add fan maps as customs

They are save files, not level files. Zelya's note (above) says a save holds the level
structure from offset 0x5AA; the map's tiles and passability must be in the save too, since
fan maps have their own terrain. So: a save reader (new work, all saves are one fixed size
which helps), then the same route as the stock levels. Nothing is built yet.

### Tools: are any of use to the port?

| Tool | Verdict |
|---|---|
| Doomer's Tiled files (attached to forum.war2.ru topic 3128, posts of 2019-07-14 and 2019-08-08; need a forum login) | **Worth getting.** They are the campaign and multiplayer maps with doors and bridges marked in the passability layer by hand, the one thing we know the shipped files lack |
| `GRP_Format.pdf` (ftp.war2.ru Modding/Graphics) | worth reading when unit sprites are converted |
| WinWar and its map editor | could show how a fan save plays; closed program from an unknown build, home page down. Not a source for us |
| WARCEDIT (1995) | 16-bit, will not run on this Windows; we only need to read what it wrote |
| WarDraft, Tiled, Tiled to Binary Converter | for editing DOS data by hand; not needed |
| ftp.war2.ru map tools (PudBrowse, puddle, war2xed, udtaed, trigger editor) and graphics tools | Warcraft II tools; PUDForge and our own writer cover what they do |
| ipxnet | DOS network play; not relevant |

Downloads are left to Maxx444: programs and archives from these sites are not fetched or run
by the assistant.

## Added later on 2026-11-24: the fan levels were downloaded

At the user's word ("You download them"). Data files only, no programs, nothing run.

- **Where:** `C:\Users\<you>\W1-fan-maps` (outside the git projects), laid out like the Warcraft II
  map collection. Guide: `mapcheck\w1-map-check-guide.md`. Hash list:
  `mapcheck\w1-map-hashes-2026-11-24.csv`.
- **What:** 44 different levels, all 68,122-byte saves.
  - 38 from the *Super Fun Levels* CD's `SUPERFUN\WAR1` folder (archive.org, file by file out of
    the ISO; 72 files kept, about 2.6 MB), in `Map Packs\Super Fun Levels\SUPERFUN\WAR1`.
  - 6 only on the fan pages (Wayback Machine): Beware (Fredl), Das ist so gemein! (heiska),
    Kenny Chong missions 1, 3, 4, HORDES (mbullis), in `Usable\Community\<author>\Single Player`.
  - 60 archives from Melle's (38 of 39), heiska's (18) and Kenny Chong's (4) pages are kept as
    downloaded in `holding\2026-11-24\downloads`; their saves are byte-for-byte the CD's, so the CD
    is in effect a copy of Melle's page.
- **Missing:** `no_rest.zip` (never saved by the Wayback Machine); Kenny Chong's mission 2 (the
  saved `kenny1_2.zip` holds mission 1 again); Doomer's Tiled files (forum login needed).
- **Mistake to know about:** two 627-byte files on the CD with no extension (`MB19W`, `MB32W`)
  turned out to be PKLITE-packed DOS programs. They came down with the rest, were not run, and
  were deleted.
- **Not tried:** none of the saves has been loaded in a game, and the save format is still not
  decoded, so "Usable" means "right size" only.

## Added 2026-11-26: the forum attachments (topic 3128)

Maxx444 signed in to the forum in the browser pane. Signed in, the topic shows 12 attachments;
the files themselves are served by direct link without the sign-in.

- **Downloaded (with Maxx444's yes):** `WarED.zip` (256,207 bytes), `WARmaps.zip` (393,811) and
  `SAVE5.SAV` (68,122). No program inside either zip. Filed in `C:\Users\<you>\W1-fan-maps`
  (see its guide): the two zips under `Map Packs\Doomer Tiled maps`, the save under
  `Usable\Community\shesycompany`. The collection now has 45 different levels.
- **Not downloaded:** `WE.EXE` (an old save editor, a program) and seven screenshots.
- **What Doomer's maps are:** the 24 campaign and 12 custom terrain maps as Tiled `.tmx` files
  with a terrain layer and a passability layer. In them a tile's number is the game's tile number
  and a passability tile's number is the game's value.
- **Checked against Warcraft I Remastered's files:** all 36 equal the game's `.vmp` and `.vcm`
  cell for cell (147,456 cells, no difference). So the "missing bridges and doors info" he added
  in 2019 is what the Remaster's files already hold: 12 on doors, 16 on bridges and shore. Nothing
  new for the port, but an independent confirmation of how we read those two values.
- **From his tutorial post (hints, not checked):** in the old DOS data the passability file marks
  E = cave exit (heroes must step on it to end the mission), T = trees, W = collision; the Tiled
  tilesets hold wall and road pictures only so maps display, they are not for drawing with.

## Added 2026-11-26: `WE.EXE` and the save format

Maxx444 downloaded `WE.EXE` himself (it is a program, so Claude did not) and asked for it to be
looked at with REA. Kept, never run, in
`C:\Users\<you>\W1-fan-maps\holding\2026-11-26\programs\WE`.

- It is "Warcraft Saved Game Editor v1.1" by Brad J. Pollard, the shareware editor the 1995-96
  fan levels were made with: 16-bit Windows, Visual Basic 3.
- REA refused it ("unsupported NE executable"), and Visual Basic 3 code is bytecode, so only its
  text was read. That gave the editor's own rules: forest maps only, 200 men and buildings at
  most, the header carries the computer's instructions and limits and can be moved between saves.
- More useful was testing those hints on the 45 saves: the map's tiles sit at 0x1362 in the
  game's own `.vmp` layout, passability at 0x3362, and the units are 200 records of 92 bytes from
  0xB362. Written up in `w2rML-w1r-port\docs\formats.md`, "Saved games". Nothing is built yet.
