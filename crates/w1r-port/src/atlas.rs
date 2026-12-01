//! Picture sheets as both remasters store them: a PNG plus a TexturePacker JSON that names each
//! frame and says where it is (`"frames": { "dung_0": { "frame": { "x", "y", "w", "h" } } }`).
//! Used for HD terrain (`hd/bgs/bgs_Dung`), portraits and unit sprites.

use std::collections::BTreeMap;
use std::path::Path;

type AnyError = Box<dyn std::error::Error>;

#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

/// A decoded picture, 4 bytes per pixel (red, green, blue, alpha).
pub struct Rgba {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

impl Rgba {
    pub fn new(width: usize, height: usize) -> Rgba {
        Rgba { width, height, data: vec![0; width * height * 4] }
    }

    pub fn pixel(&self, x: usize, y: usize) -> [u8; 4] {
        let o = (y * self.width + x) * 4;
        [self.data[o], self.data[o + 1], self.data[o + 2], self.data[o + 3]]
    }

    pub fn set(&mut self, x: usize, y: usize, p: [u8; 4]) {
        let o = (y * self.width + x) * 4;
        self.data[o..o + 4].copy_from_slice(&p);
    }

    pub fn read_png(path: &Path) -> Result<Rgba, AnyError> {
        let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info()?;
        let size = reader.output_buffer_size().ok_or("the picture is too large")?;
        let mut buf = vec![0u8; size];
        let info = reader.next_frame(&mut buf)?;
        let (width, height) = (info.width as usize, info.height as usize);
        let data = match info.color_type {
            png::ColorType::Rgba => buf[..width * height * 4].to_vec(),
            png::ColorType::Rgb => buf[..width * height * 3].as_chunks::<3>().0.iter().flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
            png::ColorType::GrayscaleAlpha => {
                buf[..width * height * 2].as_chunks::<2>().0.iter().flat_map(|c| [c[0], c[0], c[0], c[1]]).collect()
            }
            png::ColorType::Grayscale => buf[..width * height].iter().flat_map(|&c| [c, c, c, 255]).collect(),
            other => return Err(format!("{}: colour type {other:?} is not handled", path.display()).into()),
        };
        Ok(Rgba { width, height, data })
    }

    /// Writes the picture as small as the encoder's usual settings make it. For files where
    /// size matters more than the time to open them: an extension package has a size limit.
    pub fn write_png(&self, path: &Path) -> Result<(), AnyError> {
        self.write_png_with(path, None)
    }

    /// Writes the picture so that it decodes as fast as it can, at the cost of a larger file.
    /// For the sheets the game opens at the start of every match (terrain, water, card
    /// pictures): measured with `w1r-port pngbench`, the light compression with the "sub" row
    /// filter decodes in about half the time of the usual settings (`docs/formats.md`, "Load
    /// times"). The pixels are the same either way.
    pub fn write_png_fast(&self, path: &Path) -> Result<(), AnyError> {
        self.write_png_with(path, Some((png::Compression::Fast, png::Filter::Sub)))
    }

    fn write_png_with(&self, path: &Path, settings: Option<(png::Compression, png::Filter)>) -> Result<(), AnyError> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), self.width as u32, self.height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        if let Some((compression, filter)) = settings {
            encoder.set_compression(compression);
            encoder.set_filter(filter);
        }
        encoder.write_header()?.write_image_data(&self.data)?;
        Ok(())
    }

    /// Writes the red channel as an 8-bit grey picture (PNG colour type 0), the form both games
    /// keep their player's-colour mask sheets in. Written to decode fast, as the game opens
    /// it at the start of every match.
    pub fn write_gray_png(&self, path: &Path) -> Result<(), AnyError> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), self.width as u32, self.height as u32);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        encoder.set_filter(png::Filter::Up);
        let grey: Vec<u8> = self.data.as_chunks::<4>().0.iter().map(|p| p[0]).collect();
        encoder.write_header()?.write_image_data(&grey)?;
        Ok(())
    }

    pub fn crop(&self, f: Frame) -> Rgba {
        let mut out = Rgba::new(f.w, f.h);
        for y in 0..f.h {
            let from = ((f.y + y) * self.width + f.x) * 4;
            out.data[y * f.w * 4..(y + 1) * f.w * 4].copy_from_slice(&self.data[from..from + f.w * 4]);
        }
        out
    }

    /// Copies `src` in with its top-left corner at (`x`, `y`).
    pub fn paste(&mut self, src: &Rgba, x: usize, y: usize) {
        for sy in 0..src.height.min(self.height.saturating_sub(y)) {
            let n = src.width.min(self.width.saturating_sub(x)) * 4;
            let to = ((y + sy) * self.width + x) * 4;
            self.data[to..to + n].copy_from_slice(&src.data[sy * src.width * 4..sy * src.width * 4 + n]);
        }
    }

    /// The picture at another size. Each new pixel is the average of the area it covers in the
    /// old picture (edge pixels counted by the part covered), which is the right way to shrink.
    pub fn resized(&self, width: usize, height: usize) -> Rgba {
        // for each new position: the old pixels it covers and how much of each
        let spans = |old: usize, new: usize| -> Vec<Vec<(usize, f64)>> {
            let step = old as f64 / new as f64;
            (0..new)
                .map(|i| {
                    let (from, to) = (i as f64 * step, (i as f64 + 1.0) * step);
                    (from.floor() as usize..(to.ceil() as usize).min(old))
                        .map(|p| (p, (to.min(p as f64 + 1.0) - from.max(p as f64)).max(0.0)))
                        .filter(|(_, weight)| *weight > 0.0)
                        .collect()
                })
                .collect()
        };
        let (across, down) = (spans(self.width, width), spans(self.height, height));
        let mut out = Rgba::new(width, height);
        for (y, rows) in down.iter().enumerate() {
            for (x, columns) in across.iter().enumerate() {
                let mut sum = [0f64; 4];
                let mut total = 0f64;
                for &(sy, wy) in rows {
                    for &(sx, wx) in columns {
                        let p = self.pixel(sx, sy);
                        (0..4).for_each(|i| sum[i] += p[i] as f64 * wx * wy);
                        total += wx * wy;
                    }
                }
                out.set(x, y, std::array::from_fn(|i| (sum[i] / total).round().clamp(0.0, 255.0) as u8));
            }
        }
        out
    }
}

/// A picture stored as palette indexes: one byte per pixel and a palette of up to 256 colours
/// (PNG colour type 3). Both games' classic sheets are stored this way, and the game uses the
/// indexes themselves, so such a picture must be written back in the same form.
pub struct Indexed {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
    /// Red, green, blue for each palette entry.
    pub palette: Vec<u8>,
}

impl Indexed {
    pub fn read_png(path: &Path) -> Result<Indexed, AnyError> {
        let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
        decoder.set_transformations(png::Transformations::IDENTITY);
        let mut reader = decoder.read_info()?;
        let size = reader.output_buffer_size().ok_or("the picture is too large")?;
        let mut buf = vec![0u8; size];
        let info = reader.next_frame(&mut buf)?;
        if info.color_type != png::ColorType::Indexed || info.bit_depth != png::BitDepth::Eight {
            return Err(format!(
                "{}: expected a picture of 8-bit palette indexes, found {:?} at {:?} bits",
                path.display(),
                info.color_type,
                info.bit_depth
            )
            .into());
        }
        let palette = reader.info().palette.as_ref().ok_or("the picture has no palette")?.to_vec();
        let (width, height) = (info.width as usize, info.height as usize);
        buf.truncate(width * height);
        Ok(Indexed { width, height, data: buf, palette })
    }

    pub fn write_png(&self, path: &Path) -> Result<(), AnyError> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), self.width as u32, self.height as u32);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_palette(self.palette.clone());
        encoder.write_header()?.write_image_data(&self.data)?;
        Ok(())
    }

    pub fn set(&mut self, x: usize, y: usize, index: u8) {
        self.data[y * self.width + x] = index;
    }
}

/// Writes frames as a sheet laid out the way the games' own sheets are: a grid with one spare
/// pixel around every frame, and a JSON in TexturePacker's layout naming each frame.
pub fn write_sheet(path: &Path, frames: &[(String, Rgba)], columns: usize) -> Result<(), AnyError> {
    let (w, h) = (frames[0].1.width, frames[0].1.height);
    let rows = frames.len().div_ceil(columns);
    let mut page = Rgba::new(columns * (w + 2), rows * (h + 2));
    let mut table = serde_json::Map::new();
    for (i, (name, picture)) in frames.iter().enumerate() {
        let (x, y) = (i % columns * (w + 2) + 1, i / columns * (h + 2) + 1);
        page.paste(picture, x, y);
        table.insert(
            name.clone(),
            serde_json::json!({
                "frame": {"x": x, "y": y, "w": w, "h": h},
                "rotated": false,
                "trimmed": false,
                "spriteSourceSize": {"x": 0, "y": 0, "w": w, "h": h},
                "sourceSize": {"w": w, "h": h}
            }),
        );
    }
    let png = path.with_extension("png");
    // these are the terrain and water sheets, which the game opens at the start of every match
    page.write_png_fast(&png)?;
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
    Ok(())
}

pub struct Atlas {
    pub frames: BTreeMap<String, Frame>,
    pub picture: Rgba,
}

/// Reads the frame table of a sheet. `json` may also be given as the `.png` path.
pub fn read_frames(json: &Path) -> Result<BTreeMap<String, Frame>, AnyError> {
    let json = json.with_extension("json");
    let text = std::fs::read_to_string(&json).map_err(|e| format!("{}: {e}", json.display()))?;
    let doc: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))?;
    let mut frames = BTreeMap::new();
    let number = |v: &serde_json::Value, key: &str| v[key].as_u64().map(|n| n as usize);
    let mut add = |name: &str, entry: &serde_json::Value| {
        let f = &entry["frame"];
        if let (Some(x), Some(y), Some(w), Some(h)) = (number(f, "x"), number(f, "y"), number(f, "w"), number(f, "h")) {
            frames.insert(name.to_string(), Frame { x, y, w, h });
        }
    };
    match &doc["frames"] {
        serde_json::Value::Object(map) => map.iter().for_each(|(name, entry)| add(name, entry)),
        serde_json::Value::Array(list) => {
            list.iter().for_each(|entry| add(entry["filename"].as_str().unwrap_or(""), entry))
        }
        _ => return Err(format!("{}: no \"frames\" in it", json.display()).into()),
    }
    Ok(frames)
}

impl Atlas {
    pub fn read(json: &Path) -> Result<Atlas, AnyError> {
        Ok(Atlas { frames: read_frames(json)?, picture: Rgba::read_png(&json.with_extension("png"))? })
    }

    pub fn frame(&self, name: &str) -> Result<Rgba, AnyError> {
        let f = self.frames.get(name).ok_or_else(|| format!("no frame named '{name}' in the sheet"))?;
        Ok(self.picture.crop(*f))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small picture with every channel varying, some of it see-through.
    fn sample() -> Rgba {
        let mut picture = Rgba::new(37, 23);
        for y in 0..picture.height {
            for x in 0..picture.width {
                picture.set(x, y, [(x * 7) as u8, (y * 11) as u8, (x * y) as u8, if (x + y) % 5 == 0 { 0 } else { 255 }]);
            }
        }
        picture
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("w1r-port-test-{}-{name}", std::process::id()))
    }

    #[test]
    fn both_ways_of_writing_a_picture_keep_every_pixel() {
        let picture = sample();
        for (name, fast) in [("small.png", false), ("fast.png", true)] {
            let path = scratch(name);
            if fast { picture.write_png_fast(&path) } else { picture.write_png(&path) }.expect("the picture is written");
            let back = Rgba::read_png(&path).expect("the picture reads back");
            std::fs::remove_file(&path).ok();
            assert_eq!((back.width, back.height), (picture.width, picture.height), "{name}");
            assert_eq!(back.data, picture.data, "{name}");
        }
    }

    #[test]
    fn a_grey_picture_keeps_its_red_channel() {
        let picture = sample();
        let path = scratch("grey.png");
        picture.write_gray_png(&path).expect("the mask is written");
        let back = Rgba::read_png(&path).expect("the mask reads back");
        std::fs::remove_file(&path).ok();
        let red = |p: &Rgba| p.data.as_chunks::<4>().0.iter().map(|c| c[0]).collect::<Vec<u8>>();
        assert_eq!(red(&back), red(&picture));
    }
}
