//! A measuring tool: how long a picture sheet takes to decode, as it is and written again with
//! each of the encoder's settings. The game's loading time on one of the port's maps is mostly
//! picture decoding (the Mod Loader's log lists it file by file), and the loader decodes with
//! the same `png` library this tool is built on, so what is measured here is what the game pays.
//! See `docs/formats.md`, "Load times".

use std::io::Cursor;
use std::path::Path;
use std::time::Instant;

type AnyError = Box<dyn std::error::Error>;

/// Decodes `bytes` `times` times and gives the middle time in milliseconds, with the picture's
/// size and its raw pixels from the last pass.
fn decode(bytes: &[u8], times: usize) -> Result<(f64, u32, u32, png::ColorType, Vec<u8>), AnyError> {
    let mut took = Vec::new();
    let mut last = (0, 0, png::ColorType::Rgba, Vec::new());
    for _ in 0..times.max(1) {
        let started = Instant::now();
        let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info()?;
        let mut buf = vec![0u8; reader.output_buffer_size().ok_or("the picture is too large")?];
        let info = reader.next_frame(&mut buf)?;
        took.push(started.elapsed().as_secs_f64() * 1000.0);
        buf.truncate(info.buffer_size());
        last = (info.width, info.height, info.color_type, buf);
    }
    took.sort_by(|a, b| a.total_cmp(b));
    Ok((took[took.len() / 2], last.0, last.1, last.2, last.3))
}

/// The compression and row-filter settings worth comparing, with their names.
pub const COMPRESSIONS: &[(&str, png::Compression)] =
    &[("fast", png::Compression::Fast), ("balanced", png::Compression::Balanced), ("high", png::Compression::High)];
pub const FILTERS: &[(&str, png::Filter)] = &[
    ("none", png::Filter::NoFilter),
    ("sub", png::Filter::Sub),
    ("up", png::Filter::Up),
    ("average", png::Filter::Avg),
    ("paeth", png::Filter::Paeth),
    ("adaptive", png::Filter::Adaptive),
];

pub fn run(file: &Path, times: usize, with_high: bool) -> Result<(), AnyError> {
    let original = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let (ms, width, height, colour, pixels) = decode(&original, times)?;
    let megabytes = |n: usize| n as f64 / 1_000_000.0;
    println!("{}: {width} x {height}, {colour:?}", file.display());
    println!("  {:<22} {:>8.1} MB  decodes in {:>6.1} ms", "as it is", megabytes(original.len()), ms);
    if colour == png::ColorType::Indexed {
        println!("  (a palette picture: writing it again is not tried here, its palette would be lost)");
        return Ok(());
    }
    for &(compression_name, compression) in COMPRESSIONS {
        if compression_name == "high" && !with_high {
            continue;
        }
        for &(filter_name, filter) in FILTERS {
            let mut out = Vec::new();
            {
                let mut encoder = png::Encoder::new(&mut out, width, height);
                encoder.set_color(colour);
                encoder.set_depth(png::BitDepth::Eight);
                encoder.set_compression(compression);
                encoder.set_filter(filter);
                encoder.write_header()?.write_image_data(&pixels)?;
            }
            let (ms, ..) = decode(&out, times)?;
            println!("  {:<22} {:>8.1} MB  decodes in {:>6.1} ms", format!("{compression_name}, {filter_name}"), megabytes(out.len()), ms);
        }
    }
    // The first line is measured on a cool processor and the others after heavy work, which
    // alone can make them slower. Measuring the untouched file once more gives the fair number
    // to compare the others with.
    let (ms, ..) = decode(&original, times)?;
    println!("  {:<22} {:>8.1} MB  decodes in {:>6.1} ms", "as it is, again", megabytes(original.len()), ms);
    Ok(())
}
