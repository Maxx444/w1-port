//! Resource numbers. Level files name their terrain, tileset and next level by number; the game
//! turns a number into a file path with a table built in `Warcraft.exe`. `docs/resource-ids.tsv`
//! is that table as read from Warcraft I Remastered's exe (see `docs/formats.md`).

use crate::{Error, Result};
use std::path::{Path, PathBuf};

const TABLE: &str = include_str!("../../../docs/resource-ids.tsv");

/// The path for a resource number, relative to the game's `x86` folder (e.g. `data/art/bgs/forest10.vmp`).
pub fn path_for(id: u16) -> Option<&'static str> {
    TABLE.lines().skip(1).find_map(|line| {
        let (n, path) = line.split_once('\t')?;
        (n.parse::<u16>().ok()? == id).then_some(path)
    })
}

/// How many resource numbers the table knows.
pub fn count() -> usize {
    TABLE.lines().skip(1).filter(|l| !l.is_empty()).count()
}

/// Finds the folder that holds `data\...`: accepts the install folder or its `x86` folder.
pub fn data_root(game: &Path) -> PathBuf {
    if game.join("x86").join("Data").is_dir() {
        game.join("x86")
    } else {
        game.to_path_buf()
    }
}

/// Reads the file a resource number stands for.
pub fn read(root: &Path, id: u16) -> Result<Vec<u8>> {
    let rel = path_for(id).ok_or(Error::UnknownResource(id))?;
    let path = root.join(rel);
    std::fs::read(&path).map_err(|e| Error::Io(path, e))
}

/// Reads a file by its path relative to the game's `x86` folder.
pub fn read_path(root: &Path, rel: &str) -> Result<Vec<u8>> {
    let path = root.join(rel);
    std::fs::read(&path).map_err(|e| Error::Io(path, e))
}
