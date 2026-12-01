//! Draws a level as a picture: the real terrain tiles, with roads, walls, units and buildings as
//! plain coloured marks (their sprites are not read yet). 16 pixels per tile, 1024x1024.

use crate::level::{Placement, Segment, GOLD_MINE};
use crate::program::Numbers;
use crate::terrain::{Terrain, MAP_SIZE};
use crate::tileset::{Tileset, TILE};

pub const SIZE: usize = MAP_SIZE * TILE;

pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

fn player_colour(player: u8) -> [u8; 3] {
    match player {
        0 => [40, 110, 255],  // first side: blue
        1 => [230, 40, 40],   // second side: red
        2 => [40, 200, 80],
        3 => [230, 120, 230],
        _ => [240, 210, 60],  // neutral: gold
    }
}

fn fill(rgba: &mut [u8], x0: i32, y0: i32, w: i32, h: i32, c: [u8; 3], alpha: u32) {
    for y in y0.max(0)..(y0 + h).min(SIZE as i32) {
        for x in x0.max(0)..(x0 + w).min(SIZE as i32) {
            let o = (y as usize * SIZE + x as usize) * 4;
            for k in 0..3 {
                rgba[o + k] = ((c[k] as u32 * alpha + rgba[o + k] as u32 * (255 - alpha)) / 255) as u8;
            }
        }
    }
}

fn outline(rgba: &mut [u8], x0: i32, y0: i32, w: i32, h: i32, c: [u8; 3]) {
    fill(rgba, x0, y0, w, 1, c, 255);
    fill(rgba, x0, y0 + h - 1, w, 1, c, 255);
    fill(rgba, x0, y0, 1, h, c, 255);
    fill(rgba, x0 + w - 1, y0, 1, h, c, 255);
}

/// Half-tile coordinate to pixels.
fn px(half: u8) -> i32 {
    half as i32 * (TILE as i32 / 2)
}

fn segment(rgba: &mut [u8], s: &Segment, c: [u8; 3], alpha: u32) {
    // Runs are straight; draw every tile from one end to the other.
    let (x1, y1, x2, y2) = (s.x1 as i32 / 2, s.y1 as i32 / 2, s.x2 as i32 / 2, s.y2 as i32 / 2);
    let steps = (x2 - x1).abs().max((y2 - y1).abs());
    for i in 0..=steps {
        let (tx, ty) = if steps == 0 { (x1, y1) } else { (x1 + (x2 - x1) * i / steps, y1 + (y2 - y1) * i / steps) };
        fill(rgba, tx * TILE as i32 + 3, ty * TILE as i32 + 3, TILE as i32 - 6, TILE as i32 - 6, c, alpha);
    }
}

pub fn render(placed: &Placement, terrain: &Terrain, tileset: &Tileset, numbers: &Numbers) -> Picture {
    let mut rgba = vec![0u8; SIZE * SIZE * 4];
    for y in 0..MAP_SIZE {
        for x in 0..MAP_SIZE {
            tileset.draw_tile(terrain.tile(x, y) as usize, &mut rgba, SIZE, x * TILE, y * TILE);
        }
    }
    for s in &placed.roads {
        segment(&mut rgba, s, [150, 110, 60], 230);
    }
    for s in &placed.walls {
        segment(&mut rgba, s, [200, 200, 200], 240);
    }
    for u in &placed.units {
        let (tiles_w, tiles_h) = numbers.footprint(u.kind);
        let (w, h) = ((tiles_w * TILE) as i32, (tiles_h * TILE) as i32);
        let c = if u.kind == GOLD_MINE { [240, 210, 60] } else { player_colour(u.player) };
        if (tiles_w, tiles_h) == (1, 1) {
            // a unit: a small solid square in the middle of its tile
            fill(&mut rgba, px(u.x) + 3, px(u.y) + 3, 10, 10, c, 255);
            outline(&mut rgba, px(u.x) + 3, px(u.y) + 3, 10, 10, [0, 0, 0]);
        } else {
            // a building: its footprint, see-through, with a solid edge
            fill(&mut rgba, px(u.x), px(u.y), w, h, c, 120);
            outline(&mut rgba, px(u.x), px(u.y), w, h, c);
            outline(&mut rgba, px(u.x) + 1, px(u.y) + 1, w - 2, h - 2, [0, 0, 0]);
        }
    }
    Picture { width: SIZE, height: SIZE, rgba }
}
