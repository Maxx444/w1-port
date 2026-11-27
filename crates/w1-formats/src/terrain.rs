//! A map's terrain: `<name>.vmp` (which tile is where) and `<name>.vcm` (where units may walk).
//! Both are 64x64 u16 values, row by row. `.vcm` values over all 36 maps: 0 open ground, 16 no
//! building (walkable), 64 water, 128 blocked; dungeons also have 12 and 32 (not worked out).
//! A tile number nearly always carries the same value (see `w2tileset::tile_classes`).

use crate::{u16le, Error, Result};

pub const MAP_SIZE: usize = 64;

pub struct Terrain {
    /// Tile numbers into the tileset's `.vmx`, `MAP_SIZE * MAP_SIZE` of them.
    pub tiles: Vec<u16>,
    /// Passability values from `.vcm`, same layout.
    pub passability: Vec<u16>,
}

impl Terrain {
    pub fn parse(vmp: &[u8], vcm: &[u8]) -> Result<Terrain> {
        let want = MAP_SIZE * MAP_SIZE * 2;
        if vmp.len() != want {
            return Err(Error::BadSize { what: ".vmp", len: vmp.len(), want: "8192 bytes (64x64 u16)" });
        }
        if vcm.len() != want {
            return Err(Error::BadSize { what: ".vcm", len: vcm.len(), want: "8192 bytes (64x64 u16)" });
        }
        let read = |b: &[u8]| (0..MAP_SIZE * MAP_SIZE).map(|i| u16le(b, i * 2)).collect::<Vec<u16>>();
        Ok(Terrain { tiles: read(vmp), passability: read(vcm) })
    }

    pub fn tile(&self, x: usize, y: usize) -> u16 {
        self.tiles[y * MAP_SIZE + x]
    }

    pub fn blocked(&self, x: usize, y: usize) -> bool {
        self.passability[y * MAP_SIZE + x] != 0
    }
}
