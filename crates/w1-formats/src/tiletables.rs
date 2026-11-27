//! The four small tables each tileset has for tiles the game puts down itself: walls
//! (`n?_wall.bin`), rubble (`n?_rubb.bin`), roads (`n?_road.bin`) and trees (`n?_tree.bin`).
//! They say which tile numbers are walls, rubble, roads and trees, and so what those tiles are,
//! although no terrain file contains them. (Warcraft II has the same kind of file, with the same
//! layout: its `nf_tree.bin` even begins with the same numbers.)
//!
//! Layout, from the game's loader at 00507B51 and the routines that use the tables (00508010
//! walls and roads, 00507710 rubble, 00507DE0 trees; see `docs/formats.md`):
//!
//! - `u16` columns, `u16` rows (counting a heading row), then rows x columns `u16` values.
//! - The low 12 bits of a value are a row number; row `r` stands for tile `first + r - 1`.
//! - Tiles come in this order: 0-9 the fog edges, then all wall rows, rubble rows, road rows,
//!   tree rows. So forest has walls 10-40, rubble 41-55, roads 56-70, trees 71-95.
//! - A value may carry the mark 0x1000. In the wall table a row whose own entry (first column)
//!   is marked still stands and blocks; unmarked rows are what is left of a wall, and the game
//!   clears the cell's blocking bits when it puts one down. In the tree table it is the other way
//!   round: the marked row is the stumps, and the game clears the blocked bit there.

use crate::{u16le, Error, Result};

/// Tiles 0..10 of every tileset are the fog: black, and nine edge pieces.
pub const FOG_TILES: usize = 10;

/// Which piece a road cell gets, by which of its four neighbours hold a road too: add 1 for the
/// cell above, 2 for the one to the left, 4 right, 8 below (routine 00508010). The value is a
/// row of the road table. From `Warcraft.exe` at 0070F9E8.
pub const ROAD_PIECE: [u16; 16] = [13, 4, 3, 7, 1, 5, 13, 9, 2, 6, 15, 10, 12, 8, 14, 11];
/// The same for walls (0070F9C8), a row of the wall table.
pub const WALL_PIECE: [u16; 16] = [2, 2, 9, 3, 9, 1, 9, 5, 12, 12, 11, 6, 8, 4, 10, 7];

pub struct TileTable {
    pub columns: usize,
    /// All rows, the heading row first.
    pub rows: Vec<Vec<u16>>,
}

impl TileTable {
    pub fn parse(b: &[u8]) -> Result<TileTable> {
        if b.len() < 4 {
            return Err(Error::BadSize { what: "tile table", len: b.len(), want: "at least 4 bytes" });
        }
        let (columns, rows) = (u16le(b, 0) as usize, u16le(b, 2) as usize);
        if columns == 0 || b.len() != 4 + columns * rows * 2 {
            return Err(Error::BadSize { what: "tile table", len: b.len(), want: "4 bytes + columns x rows x 2" });
        }
        let rows = (0..rows).map(|r| (0..columns).map(|c| u16le(b, 4 + (r * columns + c) * 2)).collect()).collect();
        Ok(TileTable { columns, rows })
    }

    /// How many tiles the table covers (its rows without the heading row).
    pub fn tiles(&self) -> usize {
        self.rows.len().saturating_sub(1)
    }

    /// Whether row `row` (1-based, as the table's values number them) has its own entry marked.
    pub fn marked(&self, row: usize) -> bool {
        self.rows.get(row).is_some_and(|r| r[0] & 0xF000 != 0)
    }
}

/// What a tile is, when the game's tables say so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileRole {
    /// One of the ten fog tiles: never part of the terrain.
    Fog,
    /// A piece of wall. `standing` is false for what is left once it is destroyed.
    Wall { standing: bool },
    /// Rubble where a building stood.
    Rubble,
    Road,
    /// A piece of forest. `stump` is true for the cut-down tile.
    Tree { stump: bool },
    /// Ordinary terrain: not in any of the tables.
    Terrain,
}

/// The role of every tile of a tileset with `tile_count` tiles.
pub fn roles(wall: &TileTable, rubble: &TileTable, road: &TileTable, tree: &TileTable, tile_count: usize) -> Vec<TileRole> {
    let mut out = vec![TileRole::Terrain; tile_count];
    let mut next = 0;
    let mut put = |count: usize, role: &dyn Fn(usize) -> TileRole| {
        for row in 1..=count {
            if let Some(slot) = out.get_mut(next) {
                *slot = role(row);
            }
            next += 1;
        }
    };
    // A table with a single row is a stand-in: the dungeon has no rubble, roads or trees, and its
    // three such tables hold one row each. The tile they would name is ordinary terrain.
    let real = |t: &TileTable| t.tiles() > 1;
    put(FOG_TILES, &|_| TileRole::Fog);
    put(wall.tiles(), &|row| if real(wall) { TileRole::Wall { standing: wall.marked(row) } } else { TileRole::Terrain });
    put(rubble.tiles(), &|_| if real(rubble) { TileRole::Rubble } else { TileRole::Terrain });
    put(road.tiles(), &|_| if real(road) { TileRole::Road } else { TileRole::Terrain });
    put(tree.tiles(), &|row| if real(tree) { TileRole::Tree { stump: tree.marked(row) } } else { TileRole::Terrain });
    out
}
