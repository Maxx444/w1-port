//! A terrain tileset: `<era>.vmx` (tiles), `<era>.vra` (8x8 pictures), `<era>.ppl` (palette).
//!
//! - `.vra`: 8x8 "mini tiles", 64 bytes each, one palette index per pixel, row by row.
//! - `.vmx`: one 16x16 tile = four u16, for the top-left, top-right, bottom-left and bottom-right
//!   mini tile. `(value & 0xFFFC) * 2` is the byte offset into `.vra`; bit 1 flips the mini tile
//!   left-right, bit 0 flips it top-bottom.
//! - `.ppl`: 128 colours, 3 bytes each (red, green, blue), 6 bits per channel (0..=63).

use crate::{u16le, Error, Result};

pub const MINI: usize = 8;
pub const TILE: usize = 16;

#[derive(Clone, Copy, Debug)]
pub struct MiniRef {
    /// Index of the 8x8 picture in `.vra`.
    pub index: usize,
    pub flip_x: bool,
    pub flip_y: bool,
}

pub struct Tileset {
    pub tiles: Vec<[MiniRef; 4]>,
    minis: Vec<u8>,
    /// 8-bit RGB. Colours no palette file defines are magenta so they stand out.
    pub palette: [[u8; 3]; 256],
    /// The same colours as stored in the files: 6 bits per channel (0..=63).
    pub palette6: [[u8; 3]; 256],
    /// The highest palette index any mini tile uses.
    pub max_colour: u8,
    /// Colours the mini tiles use that no palette file defined.
    pub undefined_colours: Vec<u8>,
}

/// 6-bit colour (0..=63) to 8-bit, filling the low bits so 63 becomes 255.
fn rgb8(c: &[u8]) -> [u8; 3] {
    [c[0] << 2 | c[0] >> 4, c[1] << 2 | c[1] >> 4, c[2] << 2 | c[2] >> 4]
}

impl Tileset {
    /// `ppl` is the tileset's own palette: colours 0..128. `game_ppl` is the in-game palette
    /// (`h_game.ppl` for a Human player, `o_game.ppl` for an Orc one): colours 128..256, shared by
    /// terrain, units and the screen frame.
    pub fn parse(vmx: &[u8], vra: &[u8], ppl: &[u8], game_ppl: Option<&[u8]>) -> Result<Tileset> {
        if !vmx.len().is_multiple_of(8) || vmx.is_empty() {
            return Err(Error::BadSize { what: ".vmx", len: vmx.len(), want: "a multiple of 8" });
        }
        if !vra.len().is_multiple_of(MINI * MINI) || vra.is_empty() {
            return Err(Error::BadSize { what: ".vra", len: vra.len(), want: "a multiple of 64" });
        }
        if !ppl.len().is_multiple_of(3) || ppl.is_empty() || ppl.len() > 768 {
            return Err(Error::BadSize { what: ".ppl", len: ppl.len(), want: "3 bytes per colour, at most 256 colours" });
        }
        let mini_count = vra.len() / (MINI * MINI);
        let mut tiles = Vec::with_capacity(vmx.len() / 8);
        for t in 0..vmx.len() / 8 {
            let mut quad = [MiniRef { index: 0, flip_x: false, flip_y: false }; 4];
            for (q, slot) in quad.iter_mut().enumerate() {
                let v = u16le(vmx, t * 8 + q * 2) as usize;
                let offset = (v & 0xFFFC) * 2;
                let index = offset / (MINI * MINI);
                if !offset.is_multiple_of(MINI * MINI) || index >= mini_count {
                    return Err(Error::OutOfRange { what: ".vmx mini tile", value: index, limit: mini_count });
                }
                *slot = MiniRef { index, flip_x: v & 2 != 0, flip_y: v & 1 != 0 };
            }
            tiles.push(quad);
        }
        let mut palette = [[255u8, 0, 255]; 256];
        let mut palette6 = [[63u8, 0, 63]; 256];
        let mut defined = [false; 256];
        for (i, c) in ppl.as_chunks::<3>().0.iter().enumerate() {
            palette[i] = rgb8(c);
            palette6[i] = [c[0], c[1], c[2]];
            defined[i] = true;
        }
        if let Some(game) = game_ppl {
            if game.len() != 384 {
                return Err(Error::BadSize { what: "game .ppl", len: game.len(), want: "384 bytes (128 colours)" });
            }
            for (i, c) in game.as_chunks::<3>().0.iter().enumerate() {
                palette[128 + i] = rgb8(c);
                palette6[128 + i] = [c[0], c[1], c[2]];
                defined[128 + i] = true;
            }
        }
        let mut used = [false; 256];
        for &c in vra {
            used[c as usize] = true;
        }
        let max_colour = vra.iter().copied().max().unwrap_or(0);
        let undefined_colours = (0..=255u8).filter(|&c| used[c as usize] && !defined[c as usize]).collect();
        Ok(Tileset { tiles, minis: vra.to_vec(), palette, palette6, max_colour, undefined_colours })
    }

    /// The 8x8 mini tiles, 64 palette indices each.
    pub fn minis(&self) -> &[u8] {
        &self.minis
    }

    pub fn colours_in_palette_file(ppl_len: usize) -> usize {
        ppl_len / 3
    }

    /// Draws tile `tile` into an RGBA picture `width` pixels wide, top-left corner at (`px`, `py`).
    pub fn draw_tile(&self, tile: usize, rgba: &mut [u8], width: usize, px: usize, py: usize) {
        let Some(quad) = self.tiles.get(tile) else { return };
        for (q, m) in quad.iter().enumerate() {
            let (ox, oy) = (px + (q % 2) * MINI, py + (q / 2) * MINI);
            let src = &self.minis[m.index * MINI * MINI..(m.index + 1) * MINI * MINI];
            for y in 0..MINI {
                for x in 0..MINI {
                    let sx = if m.flip_x { MINI - 1 - x } else { x };
                    let sy = if m.flip_y { MINI - 1 - y } else { y };
                    let c = self.palette[src[sy * MINI + sx] as usize];
                    let o = ((oy + y) * width + ox + x) * 4;
                    rgba[o..o + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
                }
            }
        }
    }
}
