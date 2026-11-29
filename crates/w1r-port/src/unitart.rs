//! A Warcraft I unit's art as a Mod Loader extension folder (`extension.json` + `art/`), for the
//! loader's `extensions pack` to turn into a `.w2rx`. First built 2026-11-28 as a trial with one
//! unit; see `docs/formats.md`, "Unit art".
//!
//! Both remasters keep a unit's HD frames in a sheet (PNG + TexturePacker JSON) with a second
//! sheet of team-colour masks, and both number the frames row by row, five facings to a row
//! (up, up-right, right, down-right, down; the game mirrors the rest). They differ in:
//!
//! - **which row is what.** Warcraft II has all walking rows, then all attack rows, then the
//!   death rows. Warcraft I mixes them: walk, attack, death, walk, attack, death ... (`rows`
//!   below says, for each Warcraft II row, which Warcraft I row to take).
//! - **the frame's canvas.** A Warcraft II frame is a fixed square (608 for a 72-pixel unit) with
//!   the unit at its middle. A Warcraft I frame is only as large as that one frame of the old
//!   sprite (16 HD pixels for each old pixel, plus a border), and where it sits is in the old
//!   sprite file (`art\unit\...\name.grp`: an offset and a size for every frame).
//! - **scale.** One map cell is 259 HD pixels in Warcraft I Remastered and 216 in Warcraft II
//!   Remastered, so the art is shrunk by the same step as the terrain: 16 HD pixels of Warcraft I
//!   become 13.5 of Warcraft II.

use crate::atlas::{Frame, Rgba};
use std::path::{Path, PathBuf};

type AnyError = Box<dyn std::error::Error>;

/// HD pixels per pixel of the old sprite, in Warcraft I Remastered's unit sheets.
const W1_HD_PER_PIXEL: f64 = 16.0;
/// The same Warcraft I pixel in Warcraft II Remastered's HD pixels (a 16-pixel cell is 216).
const W2_HD_PER_W1_PIXEL: f64 = 13.5;
/// The square canvas Warcraft II Remastered uses for a 72 x 72 unit.
const W2_CANVAS: usize = 608;

/// One unit this tool knows how to convert.
pub struct UnitArt {
    /// Name on the command line.
    pub key: &'static str,
    /// The old sprite, relative to the game's `x86` folder, without `.grp`.
    pub w1_sprite: &'static str,
    /// The HD sheet it is in (`hd\units\units_<sheet>_sprites.json`) and its frame-name prefix.
    pub w1_sheet: &'static str,
    pub w1_prefix: &'static str,
    /// The Warcraft II unit whose behaviour and frame layout it takes.
    pub like: &'static str,
    /// For each Warcraft II row of five frames, the Warcraft I row to take.
    pub rows: &'static [usize],
    pub name: &'static str,
    /// Warcraft I's unit type, for its hit points and cost.
    pub w1_kind: u8,
    /// The stock Warcraft II unit number it takes the place of in the port.
    pub w2_slot: u8,
}

/// Footman: Warcraft II has 5 walk rows, 4 attack rows, 3 death rows. Warcraft I has 13 rows in
/// the order walk, attack, death, walk, attack, death, walk, attack, death, walk, attack, walk,
/// attack (read off the frames by eye), so its fifth attack row has no place and is left out.
pub const UNITS: &[UnitArt] = &[UnitArt {
    key: "footman",
    w1_sprite: "data/art/unit/human/grunt",
    w1_sheet: "human",
    w1_prefix: "human/grunt.grp/grunt_",
    like: "Footman",
    rows: &[0, 3, 6, 9, 11, 1, 4, 7, 10, 2, 5, 8],
    name: "Footman",
    w1_kind: 0,
    w2_slot: 0,
}];

/// Warcraft II's free unit numbers are mostly its heroes' numbers, and the game still gives a
/// unit there the hero's portrait and the hero's own nine voice lines (three "what", three "yes",
/// three annoyed): seen in a game on 2026-11-29 with number 20, which is Alleria's. The loader has
/// no setting for a unit's portrait, but an extension may replace sound files, so the hero's
/// lines are replaced. Folder and file prefix under `Data\Gamesfx`, and how the annoyed lines are
/// spelt. Only number 20 has been heard in a game.
fn hero_voice(slot: u8) -> Option<(&'static str, &'static str, &'static str)> {
    match slot {
        20 => Some(("aleria", "al", "pissd")),
        24 => Some(("khadgar", "kh", "pissd")),
        44 => Some(("turalyon", "tu", "pissd")),
        46 => Some(("danath", "dn", "pisd")),
        _ => None,
    }
}

/// Which Warcraft I voice line (in `data\sound\sfx`, without `.wav`) goes in place of which
/// Warcraft II sound file (path under `Data`, lower case, as the loader wants it).
///
/// Warcraft I has one voice for all Human men: five "what", two "yes", three annoyed. A new unit
/// in a hero's number gets them over the hero's nine lines. A unit that takes a stock unit's
/// place speaks with Warcraft II's shared Human voice, so the whole shared set is replaced, which
/// is what the port wants: every Human man in Warcraft I speaks with this voice.
fn voice_lines(new_slot: Option<u8>) -> Vec<(String, &'static str)> {
    const WHAT: [&str; 5] = ["hwhat1", "hwhat2", "hwhat3", "hwhat4", "hwhat5"];
    const YES: [&str; 2] = ["hyessir1", "hyessir2"];
    const ANNOYED: [&str; 3] = ["hpissed1", "hpissed2", "hpissed3"];
    let mut lines = Vec::new();
    match new_slot {
        Some(slot) => {
            if let Some((folder, prefix, annoyed)) = hero_voice(slot) {
                for n in 0..3 {
                    lines.push((format!("gamesfx/{folder}/{prefix}what{}.wav", n + 1), WHAT[n]));
                    lines.push((format!("gamesfx/{folder}/{prefix}yessr{}.wav", n + 1), YES[n % YES.len()]));
                    lines.push((format!("gamesfx/{folder}/{prefix}{annoyed}{}.wav", n + 1), ANNOYED[n]));
                }
            }
        }
        None => {
            for n in 0..6 {
                lines.push((format!("gamesfx/human/hwhat{}.wav", n + 1), WHAT[n % WHAT.len()]));
            }
            for n in 0..4 {
                lines.push((format!("gamesfx/human/hyessir{}.wav", n + 1), YES[n % YES.len()]));
            }
            for n in 0..7 {
                lines.push((format!("gamesfx/human/hpissed{}.wav", n + 1), ANNOYED[n % ANNOYED.len()]));
            }
            for (theirs, ours) in [("hready", "hready"), ("hhelp1", "hhelp1"), ("hhelp2", "hhelp2"), ("hdead", "hdead"), ("hwrkdone", "hwrkdone")] {
                lines.push((format!("gamesfx/human/{theirs}.wav"), ours));
            }
        }
    }
    lines
}

/// A Warcraft I sound as Warcraft II keeps its own: 16-bit, 22050 a second, one channel.
/// Warcraft I Remastered's effects are 8-bit at 11025; each sample is widened and one is put
/// half-way between every two.
fn widen_sound(bytes: &[u8]) -> Result<Vec<u8>, AnyError> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("not a WAV file".into());
    }
    let (mut at, mut format, mut data) = (12, None, None);
    while at + 8 <= bytes.len() {
        let size = u32::from_le_bytes([bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]]) as usize;
        let body = bytes.get(at + 8..(at + 8 + size).min(bytes.len())).ok_or("a chunk runs past the end")?;
        match &bytes[at..at + 4] {
            b"fmt " => format = Some(body),
            b"data" => data = Some(body),
            _ => {}
        }
        at += 8 + size + (size & 1);
    }
    let (format, data) = (format.ok_or("no format chunk")?, data.ok_or("no data chunk")?);
    if format.len() < 16 {
        return Err("short format chunk".into());
    }
    let kind = u16::from_le_bytes([format[0], format[1]]);
    let channels = u16::from_le_bytes([format[2], format[3]]);
    let rate = u32::from_le_bytes([format[4], format[5], format[6], format[7]]);
    let bits = u16::from_le_bytes([format[14], format[15]]);
    if kind != 1 || channels != 1 {
        return Err(format!("only plain one-channel sound is handled (kind {kind}, {channels} channels)").into());
    }
    let samples: Vec<i16> = match bits {
        8 => data.iter().map(|&b| ((b as i16) - 128) << 8).collect(),
        16 => data.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect(),
        _ => return Err(format!("{bits}-bit sound is not handled").into()),
    };
    let samples: Vec<i16> = match rate {
        22050 => samples,
        11025 => {
            let mut out = Vec::with_capacity(samples.len() * 2);
            for (i, &s) in samples.iter().enumerate() {
                let next = samples.get(i + 1).copied().unwrap_or(s);
                out.push(s);
                out.push(((s as i32 + next as i32) / 2) as i16);
            }
            out
        }
        _ => return Err(format!("a rate of {rate} is not handled").into()),
    };
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + samples.len() as u32 * 2).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&22050u32.to_le_bytes());
    out.extend_from_slice(&44100u32.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(samples.len() as u32 * 2).to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    Ok(out)
}

/// Where each frame of the old sprite sits: offset and size in old pixels, and the sprite's
/// full canvas.
struct OldSprite {
    canvas: (usize, usize),
    frames: Vec<(usize, usize, usize, usize)>,
}

fn read_old_sprite(bytes: &[u8]) -> Result<OldSprite, AnyError> {
    if bytes.len() < 4 {
        return Err("the sprite file is too short".into());
    }
    let count = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    let canvas = (bytes[2] as usize, bytes[3] as usize);
    if bytes.len() < 4 + count * 8 {
        return Err("the sprite file is shorter than its frame table".into());
    }
    let frames = (0..count)
        .map(|i| {
            let o = 4 + i * 8;
            (bytes[o] as usize, bytes[o + 1] as usize, bytes[o + 2] as usize, bytes[o + 3] as usize)
        })
        .collect();
    Ok(OldSprite { canvas, frames })
}

/// One frame of an HD sheet: where its picture is in the sheet, and where that picture sits in
/// the frame's untrimmed canvas.
struct SheetFrame {
    rect: Frame,
    at: (usize, usize),
    source: (usize, usize),
}

struct Sheet {
    picture: Rgba,
    frames: std::collections::BTreeMap<String, SheetFrame>,
}

fn read_sheet(json: &Path) -> Result<Sheet, AnyError> {
    let text = std::fs::read_to_string(json).map_err(|e| format!("{}: {e}", json.display()))?;
    let doc: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))?;
    let number = |v: &serde_json::Value, key: &str| v[key].as_u64().map(|n| n as usize).unwrap_or(0);
    let mut frames = std::collections::BTreeMap::new();
    let entries = doc["frames"].as_object().ok_or_else(|| format!("{}: no \"frames\" table", json.display()))?;
    for (name, e) in entries {
        if e["rotated"].as_bool() == Some(true) {
            return Err(format!("{}: frame {name} is stored turned, which this tool does not undo", json.display()).into());
        }
        let (f, s, full) = (&e["frame"], &e["spriteSourceSize"], &e["sourceSize"]);
        frames.insert(
            name.clone(),
            SheetFrame {
                rect: Frame { x: number(f, "x"), y: number(f, "y"), w: number(f, "w"), h: number(f, "h") },
                at: (number(s, "x"), number(s, "y")),
                source: (number(full, "w"), number(full, "h")),
            },
        );
    }
    Ok(Sheet { picture: Rgba::read_png(&json.with_extension("png"))?, frames })
}

/// A converted frame: the shrunk picture and where its top-left corner goes on the Warcraft II
/// canvas (already cut to what fits on it).
struct Placed {
    picture: Rgba,
    at: (usize, usize),
}

/// Takes one Warcraft I frame to its place on the Warcraft II canvas.
fn place(sheet: &Sheet, name: &str, old: &OldSprite, index: usize) -> Result<Option<Placed>, AnyError> {
    let Some(f) = sheet.frames.get(name) else { return Ok(None) };
    if f.rect.w == 0 || f.rect.h == 0 {
        return Ok(None);
    }
    let (ox, oy, ow, oh) = *old.frames.get(index).ok_or_else(|| format!("the old sprite has no frame {index}"))?;
    // the HD frame is the old frame at 16 to 1 with a border round it: share the difference
    let border = |source: usize, pixels: usize| (source as f64 - pixels as f64 * W1_HD_PER_PIXEL) / 2.0;
    let scale = W2_HD_PER_W1_PIXEL / W1_HD_PER_PIXEL;
    // top-left of the trimmed picture, in Warcraft I HD pixels from the old canvas's middle
    let from_middle = |offset: usize, border: f64, trim: usize, canvas: usize| {
        offset as f64 * W1_HD_PER_PIXEL - border + trim as f64 - canvas as f64 * W1_HD_PER_PIXEL / 2.0
    };
    let x = W2_CANVAS as f64 / 2.0 + from_middle(ox, border(f.source.0, ow), f.at.0, old.canvas.0) * scale;
    let y = W2_CANVAS as f64 / 2.0 + from_middle(oy, border(f.source.1, oh), f.at.1, old.canvas.1) * scale;
    let (w, h) = (((f.rect.w as f64 * scale).round() as usize).max(1), ((f.rect.h as f64 * scale).round() as usize).max(1));
    let shrunk = sheet.picture.crop(f.rect).resized(w, h);
    // cut to the canvas
    let (x, y) = (x.round() as i64, y.round() as i64);
    let (left, top) = ((-x).max(0) as usize, (-y).max(0) as usize);
    let (right, bottom) = (w.min((W2_CANVAS as i64 - x).max(0) as usize), h.min((W2_CANVAS as i64 - y).max(0) as usize));
    if left >= right || top >= bottom {
        return Ok(None);
    }
    let picture = shrunk.crop(Frame { x: left, y: top, w: right - left, h: bottom - top });
    Ok(Some(Placed { picture, at: ((x + left as i64) as usize, (y + top as i64) as usize) }))
}

/// Writes placed frames as a sheet: a grid of cells as large as the largest frame, each frame
/// recorded as trimmed, with its place on the canvas.
fn write_sheet(path: &Path, frames: &[(String, Placed)]) -> Result<(usize, usize), AnyError> {
    let cell_w = frames.iter().map(|(_, p)| p.picture.width).max().unwrap_or(1) + 2;
    let cell_h = frames.iter().map(|(_, p)| p.picture.height).max().unwrap_or(1) + 2;
    let columns = (4096 / cell_w).max(1);
    let rows = frames.len().div_ceil(columns);
    let mut page = Rgba::new(columns * cell_w, rows * cell_h);
    let mut table = serde_json::Map::new();
    for (i, (name, p)) in frames.iter().enumerate() {
        let (x, y) = (i % columns * cell_w + 1, i / columns * cell_h + 1);
        page.paste(&p.picture, x, y);
        table.insert(
            name.clone(),
            serde_json::json!({
                "frame": {"x": x, "y": y, "w": p.picture.width, "h": p.picture.height},
                "rotated": false,
                "trimmed": true,
                "spriteSourceSize": {"x": p.at.0, "y": p.at.1, "w": p.picture.width, "h": p.picture.height},
                "sourceSize": {"w": W2_CANVAS, "h": W2_CANVAS}
            }),
        );
    }
    let png = path.with_extension("png");
    page.write_png(&png)?;
    let doc = serde_json::json!({
        "frames": table,
        "meta": {
            "app": "w1r-port",
            "version": "1.0",
            "image": png.file_name().map(|n| n.to_string_lossy().into_owned()),
            "format": "RGBA8888",
            "size": {"w": page.width, "h": page.height},
            "scale": "1"
        }
    });
    std::fs::write(path.with_extension("json"), serde_json::to_string_pretty(&doc)?)?;
    Ok((page.width, page.height))
}

/// Builds the extension folder for one unit.
///
/// The loader takes a unit entry in two ways (asked of its tool on 2026-11-28). With no `like`
/// and a stock unit's number, that unit is renamed and redrawn: **this is what the port does**
/// (decided by Maxx444 the same day), because the maps, the computer's scripts and the buttons
/// all name stock units. With a `like` and one of the fifteen free numbers (20-25, 34-37, 44,
/// 46-48, 54) it is a new unit beside the stock ones: `new_slot` asks for that, for trying a unit
/// next to its Warcraft II counterpart, and for a later project that keeps both games' units.
pub fn build(root: &Path, key: &str, new_slot: Option<u8>, out: Option<PathBuf>) -> Result<(), AnyError> {
    let unit = UNITS
        .iter()
        .find(|u| u.key == key)
        .ok_or_else(|| format!("'{key}' is not a unit this tool can convert yet: {}", UNITS.iter().map(|u| u.key).collect::<Vec<_>>().join(", ")))?;
    let old_path = root.join(format!("{}.grp", unit.w1_sprite));
    let old = read_old_sprite(&std::fs::read(&old_path).map_err(|e| format!("{}: {e}", old_path.display()))?)?;
    let sheets = root.join("data").join("hd").join("units");
    let sprites = read_sheet(&sheets.join(format!("units_{}_sprites.json", unit.w1_sheet)))?;
    let masks = read_sheet(&sheets.join(format!("units_{}_masks.json", unit.w1_sheet)))?;

    let art = format!("w1{}", unit.key);
    let id = match new_slot {
        None => format!("w1-{}", unit.key),
        Some(_) => format!("w1-{}-new", unit.key),
    };
    let slot = new_slot.unwrap_or(unit.w2_slot);
    let dir = out.unwrap_or_else(|| PathBuf::from("out").join("ext").join(&id));
    std::fs::create_dir_all(dir.join("art"))?;
    let (mut pictures, mut team) = (Vec::new(), Vec::new());
    let mut cut_off = 0;
    for (row, &w1_row) in unit.rows.iter().enumerate() {
        for column in 0..5 {
            let (target, source) = (row * 5 + column, w1_row * 5 + column);
            let name = format!("{}{source}", unit.w1_prefix);
            let placed = place(&sprites, &name, &old, source)?.ok_or_else(|| format!("frame {name} is missing or empty"))?;
            let f = &sprites.frames[&name];
            let scale = W2_HD_PER_W1_PIXEL / W1_HD_PER_PIXEL;
            if placed.picture.width + 1 < (f.rect.w as f64 * scale) as usize || placed.picture.height + 1 < (f.rect.h as f64 * scale) as usize {
                cut_off += 1;
            }
            pictures.push((format!("{art}_{target}"), placed));
            if let Some(mask) = place(&masks, &format!("{name}_team"), &old, source)? {
                team.push((format!("{art}_{target}_team"), mask));
            }
        }
    }
    let size = write_sheet(&dir.join("art").join(format!("{art}.json")), &pictures)?;
    let mask_size = write_sheet(&dir.join("art").join(format!("{art}_masks.json")), &team)?;

    let stats = w1_formats::level::stats(unit.w1_kind).ok_or("no numbers for this unit type")?;
    let (title, shown_name, description, entry) = match new_slot {
        None => (
            format!("Warcraft I {}", unit.name),
            unit.name.to_string(),
            format!("A trial for the Warcraft I port: Warcraft II's {} drawn with Warcraft I's art and given its numbers.", unit.like),
            serde_json::json!({ "slot": slot, "name": unit.name, "art": art }),
        ),
        Some(_) => (
            // the loader allows an extension's name 40 bytes
            format!("Warcraft I {} (new unit)", unit.name),
            format!("{} (Warcraft I)", unit.name),
            format!("A trial: Warcraft I's {} as a new unit, trained at the Barracks beside the Warcraft II one.", unit.name),
            serde_json::json!({
                "slot": slot,
                "name": format!("{} (Warcraft I)", unit.name),
                "like": unit.like,
                "art": art,
                "train": ["Barracks"],
                "hotkey": "w"
            }),
        ),
    };
    // the voice: Warcraft I's own lines over the Warcraft II files this unit would play
    let lines = voice_lines(new_slot);
    let mut sounds = serde_json::Map::new();
    if !lines.is_empty() {
        std::fs::create_dir_all(dir.join("sounds"))?;
    }
    let mut written = std::collections::BTreeSet::new();
    for (theirs, ours) in &lines {
        let name = format!("w1-{ours}");
        if written.insert(name.clone()) {
            let from = root.join("data").join("sound").join("sfx").join(format!("{ours}.wav"));
            let sound = widen_sound(&std::fs::read(&from).map_err(|e| format!("{}: {e}", from.display()))?)
                .map_err(|e| format!("{}: {e}", from.display()))?;
            std::fs::write(dir.join("sounds").join(format!("{name}.wav")), sound)?;
        }
        sounds.insert(theirs.clone(), serde_json::Value::String(name));
    }

    let mut extension = serde_json::json!({
        "schema": 1,
        "id": id,
        "version": "0.3.0",
        "name": title,
        "description": description,
        "author": "Maxx444",
        "units": [entry],
        "rules": { "units": { slot.to_string(): { "hp": stats.hit_points, "gold": stats.gold as u32 * 10 } } }
    });
    if !sounds.is_empty() {
        extension["sounds"] = serde_json::Value::Object(sounds);
    }
    std::fs::write(dir.join("extension.json"), serde_json::to_string_pretty(&extension)?)?;
    std::fs::write(
        dir.join("README.md"),
        format!(
            "# {title}\n\nA trial unit for the Warcraft I port: Warcraft I's own art, rebuilt in Warcraft II's frame layout\nfrom the Warcraft I Remastered files on this computer. Not for sharing: the art is Blizzard's.\n"
        ),
    )?;

    println!("wrote {}", dir.display());
    match new_slot {
        None => println!(
            "  unit       {shown_name} (Warcraft I type {}): takes the place of Warcraft II's {} (unit {slot}), which is renamed and redrawn",
            unit.w1_kind, unit.like
        ),
        Some(_) => println!(
            "  unit       {shown_name} (Warcraft I type {}): a new unit in free slot {slot}, behaving like Warcraft II's {}",
            unit.w1_kind, unit.like
        ),
    }
    println!(
        "  old sprite {} frames on a {} x {} canvas: {} rows of five",
        old.frames.len(),
        old.canvas.0,
        old.canvas.1,
        old.frames.len() / 5
    );
    println!(
        "  frames     {} written ({} rows of five in Warcraft II's order: Warcraft I rows {:?}), {} team-colour masks",
        pictures.len(),
        unit.rows.len(),
        unit.rows,
        team.len()
    );
    let left_out: Vec<usize> = (0..old.frames.len() / 5).filter(|r| !unit.rows.contains(r)).collect();
    if !left_out.is_empty() {
        println!("             Warcraft I rows with no place in Warcraft II's layout, left out: {left_out:?}");
    }
    if cut_off > 0 {
        println!("             {cut_off} frames reach past the {W2_CANVAS} x {W2_CANVAS} canvas and are cut at its edge");
    }
    println!("  sheets     art\\{art}.png {} x {}, art\\{art}_masks.png {} x {}", size.0, size.1, mask_size.0, mask_size.1);
    println!("  numbers    hit points {}, gold {}", stats.hit_points, stats.gold as u32 * 10);
    match (lines.len(), new_slot) {
        (0, Some(slot)) => println!("  voice      none: which voice files unit number {slot} plays is not known"),
        (n, Some(slot)) => println!(
            "  voice      {} Warcraft I lines over the {n} voice files of the hero whose number {slot} is; its portrait stays the hero's (the loader has no setting for it)",
            written.len()
        ),
        (n, None) => println!("  voice      {} Warcraft I lines over {n} files of Warcraft II's shared Human voice (every Human man speaks with it)", written.len()),
    }
    println!("  next       w2r-loader extensions pack \"{}\"", dir.display());
    Ok(())
}
