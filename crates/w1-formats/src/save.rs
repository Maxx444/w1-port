//! Saved games of the 1994 game (`SAVE1.SAV` ... `SAVE7.SAV`, always 68,122 bytes). The fan
//! levels of 1995-96 are saved games changed with an editor, so this is the reader for them.
//!
//! Worked out on 45 fan levels (2026-11-26, `docs/formats.md`, "Saved games"). A save is the
//! game's memory written out: the level's header as in a level file, the map as in a `.vmp`, the
//! running passability map, and 200 unit records in the layout the Remastered program still uses
//! in memory (type at 0x1B, owner at 0x1E, hit points at 0x16).

use crate::level::{Unit, GOLD_MINE};
use crate::terrain::{Terrain, MAP_SIZE};
use crate::{u16le, u32le, Error, Result};

pub const SAVE_SIZE: usize = 68_122;
/// The five letters every save carries at 0x28.
const SIGNATURE: (usize, &[u8]) = (0x28, b"War1C");
/// The level's header, laid out as in a level file (`level::Level`): lumber at +0x5C, gold at
/// +0x70, the two sides at +0x84, the tileset's three resource numbers at +0xD4.
const HEADER_AT: usize = 0x5AA;
const TILES_AT: usize = 0x1362;
const PASSABILITY_AT: usize = 0x3362;
/// For every cell four bytes: where the unit standing there is in the unit list (a multiple of
/// `RECORD`), or FF FF FF FF. A cell names one unit even when several stand on it.
const UNIT_MAP_AT: usize = 0x5362;
const UNITS_AT: usize = 0xB362;
const RECORD: usize = 92;
/// A save has room for this many men and buildings, no more.
pub const MAX_UNITS: usize = 200;

/// Bits of a record's flags word (at 0x10), as the Remastered program uses them
/// (`docs/formats.md`, "The dead").
const FREE: u16 = 0x0001;
/// Killed: dying, or lying dead. The kill routine sets this and leaves the hit points as they were.
const KILLED: u16 = 0x0002;
/// The death is over; the record waits to be released.
const GONE: u16 = 0x0004;
/// A reminder, not a unit: when a computer side loses a unit it means to keep, the record is not
/// freed but left with exactly this flags value, so the side can train or build a replacement
/// (`docs/formats.md`, "Reminders of the lost"). Nothing stands on the map for it.
const REMINDER: u16 = 0x0200;
/// What the record of a man becomes when he has finished dying: a dead body on the ground, owned
/// by the neutral side (4), which a Necrolyte can raise. Never a unit to place on a map.
pub const DEAD_BODY: u8 = 51;

/// The tileset numbers a forest save carries (the 1994 data file's numbering, not the
/// Remaster's). All 45 saves read so far are forest: the fan editor edited nothing else.
const FOREST_TILESET: [u16; 3] = [191, 192, 193];

pub struct Save {
    pub title: String,
    /// The map. Passability keeps the bits the running game adds (roads and walls in the low
    /// four bits, more in the high byte) on top of the `.vcm` values.
    pub terrain: Terrain,
    /// Every living man and building (the dead are counted in `bodies` and `dead`), at its own tile (`x`, `y` are in half tiles, as in a
    /// level file). Gold mines carry their gold.
    pub units: Vec<Unit>,
    /// Sides of players 0 and 1 (0 Human, 1 Orc), starting gold and lumber: from the header.
    pub race: [u16; 2],
    pub gold: [u32; 5],
    pub lumber: [u32; 5],
    pub tileset_numbers: [u16; 3],
    /// Units standing on a cell where the save's own map names another unit: stacked there with
    /// the editor, or inside a building.
    pub stacked: usize,
    /// Units below their type's full hit points.
    pub wounded: usize,
    /// Records that are in use but could not be read as a unit (type or place out of range).
    pub unreadable: usize,
    /// Dead bodies lying on the map when the game was saved. Not among `units`.
    pub bodies: usize,
    /// Other records of the dead, not among `units` either: a unit in the middle of dying, a body
    /// that has rotted away, a unit that leaves no body (an Ogre, a catapult).
    pub dead: usize,
    /// Reminders a computer side keeps of units it lost and means to replace. Not among `units`.
    pub reminders: usize,
}

impl Save {
    pub fn parse(b: &[u8], numbers: &crate::program::Numbers) -> Result<Save> {
        if b.len() != SAVE_SIZE {
            return Err(Error::BadSize { what: "saved game", len: b.len(), want: "68,122 bytes" });
        }
        if &b[SIGNATURE.0..SIGNATURE.0 + SIGNATURE.1.len()] != SIGNATURE.1 {
            return Err(Error::Layout("not a Warcraft I saved game: the letters War1C are missing at 0x28".into()));
        }
        let title: String = b.iter().take_while(|c| **c != 0).map(|&c| if (0x20..0x7F).contains(&c) { c as char } else { '?' }).collect();

        let cells = MAP_SIZE * MAP_SIZE;
        let tiles = (0..cells).map(|i| u16le(b, TILES_AT + i * 2) & 0x07FF).collect();
        let passability = (0..cells).map(|i| u16le(b, PASSABILITY_AT + i * 2)).collect();

        let (mut units, mut stacked, mut wounded, mut unreadable) = (Vec::new(), 0, 0, 0);
        let (mut bodies, mut dead, mut reminders) = (0, 0, 0);
        for k in 0..MAX_UNITS {
            let r = &b[UNITS_AT + k * RECORD..UNITS_AT + (k + 1) * RECORD];
            let (flags, hit_points) = (u16le(r, 0x10), u16le(r, 0x16));
            if r.iter().all(|x| *x == 0) || flags & FREE != 0 {
                continue;
            }
            let (x, y, kind, player) = (u16le(r, 0x0A) as usize, u16le(r, 0x0C) as usize, r[0x1B], r[0x1E]);
            // The dead keep their records for a while, and a killed unit keeps its last hit
            // points, so it is the flags that tell, not the hit points.
            if flags & REMINDER != 0 {
                reminders += 1;
                continue;
            }
            if kind == DEAD_BODY && flags & KILLED != 0 {
                bodies += 1;
                continue;
            }
            if kind == DEAD_BODY || flags & (KILLED | GONE) != 0 || hit_points == 0 {
                dead += 1;
                continue;
            }
            if x >= MAP_SIZE || y >= MAP_SIZE || kind > DEAD_BODY || player > 4 {
                unreadable += 1;
                continue;
            }
            if u32le(b, UNIT_MAP_AT + (y * MAP_SIZE + x) * 4) as usize != k * RECORD {
                stacked += 1;
            }
            if hit_points < numbers.hit_points(kind) {
                wounded += 1;
            }
            units.push(Unit {
                x: (x * 2) as u8,
                y: (y * 2) as u8,
                kind,
                player,
                value: None,
                exact_gold: (kind == GOLD_MINE).then(|| u32le(r, 0x54)),
            });
        }

        Ok(Save {
            title,
            terrain: Terrain { tiles, passability },
            units,
            race: [u16le(b, HEADER_AT + 0x84), u16le(b, HEADER_AT + 0x86)],
            gold: std::array::from_fn(|i| u32le(b, HEADER_AT + 0x70 + i * 4)),
            lumber: std::array::from_fn(|i| u32le(b, HEADER_AT + 0x5C + i * 4)),
            tileset_numbers: std::array::from_fn(|i| u16le(b, HEADER_AT + 0xD4 + i * 2)),
            stacked,
            wounded,
            unreadable,
            bodies,
            dead,
            reminders,
        })
    }

    /// Which tileset the save uses, by the name `w1r-port` knows it under.
    pub fn tileset_name(&self) -> Result<&'static str> {
        if self.tileset_numbers == FOREST_TILESET {
            Ok("forest")
        } else {
            Err(Error::Layout(format!(
                "the save's tileset numbers are {:?}; only forest saves ({FOREST_TILESET:?}) have been seen so far",
                self.tileset_numbers
            )))
        }
    }
}
