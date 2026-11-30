//! Numbers read from the player's own `Warcraft.exe` when the tool runs: hit points, costs,
//! damage, sizes and the other per-type tables of Warcraft I Remastered. Nothing of these tables
//! is kept in this repository; `docs/formats.md`, "Unit numbers", says how each was found.
//!
//! A table is found by its address, and an address holds only for one build of the program. So
//! the program is checked first: its size and the build stamp in its header must be the ones
//! this code was written against, and a few numbers everybody knows (a Footman's 60 hit points)
//! must be where they are expected.

use crate::level::Stats;
use crate::{u16le, u32le, Error, Result};
use std::path::Path;

/// The build the addresses below belong to: Warcraft I Remastered 1.0.0.2762. Its `Warcraft.exe`
/// is this long and carries this stamp in its header.
const KNOWN_LENGTH: usize = 3_545_808;
const KNOWN_STAMP: u32 = 0x699E_136E;
pub const KNOWN_BUILD: &str = "1.0.0.2762";

/// How many unit types the game has (0-51), and how many of them are units (0-31): the tables
/// for armor, damage, range and shot stop there, because buildings have none.
pub const TYPES: usize = 52;
pub const UNITS: usize = 32;

const HIT_POINTS: u32 = 0x0070_8390; // u16 per type
const GOLD: u32 = 0x0070_842C; // u8 per type, a tenth of the price
const LUMBER: u32 = 0x0070_8464;
const TIME: u32 = 0x0070_849C;
const SIZE: u32 = 0x0070_84D8; // two u16 per type: width, height in tiles
const RANGE: u32 = 0x0070_8688; // u8 per unit
const ARMOR: u32 = 0x0070_86A8;
const BASIC: u32 = 0x0070_8748;
const PIERCING: u32 = 0x0070_8768;
const SHOT: u32 = 0x0070_8788;
const TWIN: u32 = 0x0070_6400; // u8 per type: the same thing for the other race
const NAMES: u32 = 0x0070_E058; // 8 bytes per type: u16 portrait, u16 "has magic", name pointer
const SIGHT: u32 = 0x0070_82C0; // a routine's address per type; the routine holds the width
const UPGRADE_PRICE: u32 = 0x0070_82BC; // u8 per step: a tenth of the gold
const RESEARCH_TIME: u32 = 0x0070_8818; // u8 per research slot, ten slots
const SPELL_NEEDS: u32 = 0x0070_C398; // u16 per order number: the magic a caster must have
const RESEARCH_PRICE_ROUTINE: u32 = 0x004F_66B0; // the six spells' prices are numbers in its code
const BUTTONS: u32 = 0x0070_C970; // the command buttons, 24 bytes each
const BUTTON_CASTS: u32 = 0x004E_CC60; // what a spell's button calls when pressed
const BUTTON_RESEARCHES: u32 = 0x004E_CCE0; // what a research button calls when pressed

/// How many things can be researched: four kinds of equipment and six spells.
pub const RESEARCH_SLOTS: usize = 10;

/// How many order numbers the game has (0-27). Orders 17-27 are the spells.
pub const ORDERS: usize = 28;

/// The spells by their order number, with what each one's routine in the program does (read
/// 2026-11-29; the routines are found through the table at `0070C4F8`). The names are ours:
/// each fits what its routine does, and OdinWar1 names them the same way.
pub const SPELLS: &[(u8, &str, &str)] = &[
    (17, "Healing", "3 magic for each hit point, at most 40 points a cast; it takes hit points from a Daemon"),
    (18, "Far Seeing / Dark Vision", "uncovers the map round a spot"),
    (19, "Invisibility", "sets a timer of 3000 on the unit"),
    (20, "Raise Dead", "for each body raised"),
    (21, "Unholy Armor", "sets a timer of 1000 on the unit and halves its hit points"),
    (22, "Summon Water Elemental", "makes unit type 31"),
    (23, "Summon Daemon", "makes unit type 28"),
    (24, "Summon Spiders", "makes unit type 21, up to four while the magic lasts"),
    (25, "Summon Scorpions", "makes unit type 24, up to four while the magic lasts"),
    (26, "Rain of Fire", "four fires a cast, and it goes on while the magic lasts"),
    (27, "Poison Cloud", "one cloud"),
];

/// One of the game's command buttons (the table at `0070C970`): its picture, the game's own
/// name for it (`research_healing`, `summon_daemon` ...), the number it carries (an order, a
/// research slot or a unit type) and the routine it calls when pressed.
struct Button {
    picture: u16,
    label: String,
    argument: u16,
    action: u32,
}

/// One of the ten things that can be researched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Research {
    pub slot: usize,
    /// The game's own names of the buttons that research it (one for each race).
    pub labels: Vec<String>,
    /// For a spell: the order numbers it unlocks, with the game's names of their buttons.
    /// A research button and a spell's button belong together when they show the same picture.
    pub unlocks: Vec<(u8, String)>,
}

/// `Warcraft.exe`, opened for reading by address.
pub struct Program {
    bytes: Vec<u8>,
    /// For each section: first address, length in memory, place in the file, length in the file.
    sections: Vec<(u32, u32, usize, usize)>,
    stamp: u32,
}

impl Program {
    /// Opens the program in the game's `x86` folder.
    pub fn open(root: &Path) -> Result<Program> {
        let path = root.join("Warcraft.exe");
        Program::from_bytes(std::fs::read(&path).map_err(|e| Error::Io(path, e))?)
    }

    pub fn from_bytes(bytes: Vec<u8>) -> Result<Program> {
        let bad = |what: &str| Error::Layout(format!("Warcraft.exe is not a program file this tool can read ({what})"));
        if bytes.len() < 0x40 || &bytes[..2] != b"MZ" {
            return Err(bad("no MZ header"));
        }
        let pe = u32le(&bytes, 0x3C) as usize;
        if bytes.len() < pe + 24 + 96 || &bytes[pe..pe + 4] != b"PE\0\0" {
            return Err(bad("no PE header"));
        }
        let count = u16le(&bytes, pe + 6) as usize;
        let stamp = u32le(&bytes, pe + 8);
        let optional = u16le(&bytes, pe + 20) as usize;
        let base = u32le(&bytes, pe + 24 + 28);
        let table = pe + 24 + optional;
        if bytes.len() < table + count * 40 {
            return Err(bad("the section table runs past the end"));
        }
        let sections = (0..count)
            .map(|i| {
                let o = table + i * 40;
                (base.wrapping_add(u32le(&bytes, o + 12)), u32le(&bytes, o + 8), u32le(&bytes, o + 20) as usize, u32le(&bytes, o + 16) as usize)
            })
            .collect();
        Ok(Program { bytes, sections, stamp })
    }

    /// True for the one build whose addresses this code knows.
    pub fn is_known_build(&self) -> bool {
        self.bytes.len() == KNOWN_LENGTH && self.stamp == KNOWN_STAMP
    }

    /// The length and header stamp of this program, for saying which build was found.
    pub fn build_marks(&self) -> (usize, u32) {
        (self.bytes.len(), self.stamp)
    }

    /// `len` bytes of the program as it is laid out in memory, starting at `address`.
    pub fn bytes_at(&self, address: u32, len: usize) -> Result<&[u8]> {
        for &(first, in_memory, in_file, file_len) in &self.sections {
            let within = address.wrapping_sub(first) as usize;
            if address >= first && within < in_memory.max(file_len as u32) as usize {
                if within + len <= file_len && in_file + within + len <= self.bytes.len() {
                    return Ok(&self.bytes[in_file + within..in_file + within + len]);
                }
                break;
            }
        }
        Err(Error::OutOfRange { what: "address in Warcraft.exe", value: address as usize, limit: self.bytes.len() })
    }

    /// True for an address inside the program's code (its first section).
    fn in_code(&self, address: u32) -> bool {
        self.sections.first().is_some_and(|&(first, in_memory, _, _)| address >= first && address - first < in_memory)
    }

    /// A short text of plain letters ending in a zero byte, such as a button's name.
    fn text_at(&self, address: u32) -> Option<String> {
        let bytes = (1..=48).rev().find_map(|n| self.bytes_at(address, n).ok())?;
        let end = bytes.iter().position(|&c| c == 0)?;
        let text = &bytes[..end];
        (!text.is_empty() && text.iter().all(|c| c.is_ascii_graphic())).then(|| String::from_utf8_lossy(text).into_owned())
    }

    fn bytes_of<const N: usize>(&self, address: u32) -> Result<[u8; N]> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.bytes_at(address, N)?);
        Ok(out)
    }

    fn words_of<const N: usize>(&self, address: u32) -> Result<[u16; N]> {
        let b = self.bytes_at(address, N * 2)?;
        Ok(std::array::from_fn(|i| u16le(b, i * 2)))
    }
}

/// Warcraft I's per-type numbers, as the installed game has them.
pub struct Numbers {
    hit_points: [u16; TYPES],
    gold: [u8; TYPES],
    lumber: [u8; TYPES],
    time: [u8; TYPES],
    size: [(u16, u16); TYPES],
    range: [u8; UNITS],
    armor: [u8; UNITS],
    basic: [u8; UNITS],
    piercing: [u8; UNITS],
    shot: [u8; UNITS],
    twin: [u8; TYPES],
    portrait: [u16; TYPES],
    magic: [bool; TYPES],
    sight: [u8; TYPES],
    upgrade_price: [u8; 2],
    research_time: [u8; RESEARCH_SLOTS],
    spell_needs: [u16; ORDERS],
    spell_research: [u32; 6],
    buttons: Vec<Button>,
}

impl Numbers {
    /// Reads the numbers from the game in `root` (its `x86` folder).
    pub fn load(root: &Path) -> Result<Numbers> {
        Numbers::read(&Program::open(root)?)
    }

    pub fn read(program: &Program) -> Result<Numbers> {
        if !program.is_known_build() {
            let (len, stamp) = program.build_marks();
            return Err(Error::Layout(format!(
                "this Warcraft.exe ({len} bytes, header stamp {stamp:08X}) is not the build this tool knows ({KNOWN_BUILD}: {KNOWN_LENGTH} bytes, stamp {KNOWN_STAMP:08X}); its number tables may have moved, so nothing is read from it"
            )));
        }
        let size: [u16; TYPES * 2] = program.words_of(SIZE)?;
        let names = program.bytes_at(NAMES, TYPES * 8)?;
        // Sight is not a number in a table. Each type has the address of a small routine that
        // sets up the square the type uncovers, and five such routines exist. The width is the
        // number each one stores twice (`mov [007476B0], n` and `mov [007476AC], n`).
        let routines = program.bytes_at(SIGHT, TYPES * 4)?;
        let mut sight = [0u8; TYPES];
        for (kind, width) in sight.iter_mut().enumerate() {
            let code = program.bytes_at(u32le(routines, kind * 4), 0x33)?;
            let stores = code[0x1F..0x25] == [0xC7, 0x05, 0xB0, 0x76, 0x74, 0x00] && code[0x29..0x2F] == [0xC7, 0x05, 0xAC, 0x76, 0x74, 0x00];
            let (across, down) = (u32le(code, 0x25), u32le(code, 0x2F));
            if !stores || across != down || !(1..=32).contains(&across) {
                return Err(Error::Layout(format!("the sight routine of unit type {kind} is not laid out as expected")));
            }
            *width = across as u8;
        }
        // The price of researching a spell is not in a table: the routine that prices research
        // branches on the slot through a jump table, and for slots 3 to 8 each branch loads a
        // number (`mov eax, n`) and multiplies it by ten (`lea eax, [eax+eax*4]; add eax, eax`).
        let pricing = program.bytes_at(RESEARCH_PRICE_ROUTINE, 0x19)?;
        let unexpected = || Error::Layout("the routine that prices research is not laid out as expected".into());
        if pricing[0x12..0x15] != [0xFF, 0x24, 0x8D] {
            return Err(unexpected());
        }
        let branches = program.bytes_at(u32le(pricing, 0x15), RESEARCH_SLOTS * 4)?;
        let mut spell_research = [0u32; 6];
        for (i, price) in spell_research.iter_mut().enumerate() {
            let code = program.bytes_at(u32le(branches, (3 + i) * 4), 0x1B)?;
            if code[0x0F] != 0xB8 || code[0x14..0x19] != [0x8D, 0x04, 0x80, 0x03, 0xC0] {
                return Err(unexpected());
            }
            *price = u32le(code, 0x10) * 10;
        }
        // The command buttons: 24 bytes each (button place and picture as two `u16`, the routine
        // that says whether it shows, the name, a hotkey byte, a kind byte, the number it
        // carries as `u16`, the routine it calls, and a spare word). The table ends where a
        // record's two routines are no longer addresses in the code.
        let mut buttons = Vec::new();
        while buttons.len() < 400 {
            let Ok(record) = program.bytes_at(BUTTONS + buttons.len() as u32 * 24, 24) else { break };
            let (shows, action) = (u32le(record, 4), u32le(record, 16));
            if !program.in_code(shows) || !program.in_code(action) {
                break;
            }
            let Some(label) = program.text_at(u32le(record, 8)) else { break };
            buttons.push(Button { picture: u16le(record, 2), label, argument: u16le(record, 14), action });
        }
        if buttons.len() < 100 {
            return Err(Error::Layout(format!("the command button table is not where it is expected ({} buttons read)", buttons.len())));
        }
        let numbers = Numbers {
            hit_points: program.words_of(HIT_POINTS)?,
            gold: program.bytes_of(GOLD)?,
            lumber: program.bytes_of(LUMBER)?,
            time: program.bytes_of(TIME)?,
            size: std::array::from_fn(|i| (size[i * 2], size[i * 2 + 1])),
            range: program.bytes_of(RANGE)?,
            armor: program.bytes_of(ARMOR)?,
            basic: program.bytes_of(BASIC)?,
            piercing: program.bytes_of(PIERCING)?,
            shot: program.bytes_of(SHOT)?,
            twin: program.bytes_of(TWIN)?,
            portrait: std::array::from_fn(|i| u16le(names, i * 8)),
            magic: std::array::from_fn(|i| u16le(names, i * 8 + 2) != 0),
            sight,
            upgrade_price: program.bytes_of(UPGRADE_PRICE)?,
            research_time: program.bytes_of(RESEARCH_TIME)?,
            spell_needs: program.words_of(SPELL_NEEDS)?,
            spell_research,
            buttons,
        };
        // Numbers everybody knows, as a last check that the tables are where they should be:
        // a Footman has 60 hit points, armor 2 and costs 400 gold; a Farm is 2 x 2; the Footman's
        // twin is the Grunt.
        let known = (numbers.hit_points[0], numbers.armor[0], numbers.gold[0], numbers.size[32], numbers.twin[0]);
        if known != (60, 2, 40, (2, 2), 1) {
            return Err(Error::Layout(format!("Warcraft.exe's number tables are not where they are expected (read {known:?})")));
        }
        Ok(numbers)
    }

    /// Hit points of a unit type; 0 for a number past the last type.
    pub fn hit_points(&self, kind: u8) -> u16 {
        self.hit_points.get(kind as usize).copied().unwrap_or(0)
    }

    /// The numbers for a unit type, or `None` past the last type.
    pub fn stats(&self, kind: u8) -> Option<Stats> {
        let k = kind as usize;
        if k >= TYPES {
            return None;
        }
        let unit = |t: &[u8; UNITS]| t.get(k).copied().unwrap_or(0);
        // The game's tables also hold numbers for things nobody can make (Medivh 2500 gold, a spider
        // 200, a build time for the two keeps and the gold mine). They are not prices: only the
        // fourteen units a player can train and the sixteen buildings a player can build are for sale.
        let made = self.time[k] > 0 && (k < 14 || (32..48).contains(&k));
        Some(Stats {
            hit_points: self.hit_points[k],
            armor: unit(&self.armor),
            basic_damage: unit(&self.basic),
            piercing_damage: unit(&self.piercing),
            range: unit(&self.range),
            gold: if made { self.gold[k] } else { 0 },
            lumber: if made { self.lumber[k] } else { 0 },
            time: if made { self.time[k] } else { 0 },
        })
    }

    /// Width and height in tiles. Every unit is 1 x 1; the Kennel is 3 x 2 while the Stables are
    /// 3 x 3. A number past the last type counts as 1 x 1.
    pub fn footprint(&self, kind: u8) -> (usize, usize) {
        self.size.get(kind as usize).map_or((1, 1), |&(w, h)| (w as usize, h as usize))
    }

    /// True for the types the game gives a magic bar: the four spell casters and the five
    /// summoned creatures.
    pub fn has_magic(&self, kind: u8) -> bool {
        self.magic.get(kind as usize).copied().unwrap_or(false)
    }

    /// The same unit or building for the other race (Footman and Grunt, Farm and Farm). Heroes,
    /// creatures and the gold mine are their own twin.
    pub fn other_race(&self, kind: u8) -> u8 {
        self.twin.get(kind as usize).copied().unwrap_or(kind)
    }

    /// The number of the type's card picture (`hd\portrait\Portrait-face`, frame `forest_<n>`).
    pub fn portrait(&self, kind: u8) -> Option<u16> {
        self.portrait.get(kind as usize).copied()
    }

    /// The width, in map cells, of the square a type uncovers around itself: 5 for a Footman,
    /// 11 for a catapult, 8 for every building. The square's corners are cut (the game's
    /// stencils at 0070A5FC and after).
    pub fn sight_width(&self, kind: u8) -> Option<u8> {
        self.sight.get(kind as usize).copied()
    }

    /// Gold for the first and for the second step of an equipment upgrade.
    pub fn upgrade_prices(&self) -> (u32, u32) {
        (self.upgrade_price[0] as u32 * 10, self.upgrade_price[1] as u32 * 10)
    }

    /// Gold for researching what is in a slot. Slots 0, 1, 2 and 9 are equipment, whose price
    /// goes by the steps already held (`steps_held`: 0 or 1; nothing more can be bought after
    /// two). Slots 3 to 8 are the six spells, each with one price.
    pub fn research_price(&self, slot: usize, steps_held: usize) -> Option<u32> {
        match slot {
            0..=2 | 9 => self.upgrade_price.get(steps_held).map(|p| *p as u32 * 10),
            3..=8 => Some(self.spell_research[slot - 3]),
            _ => None,
        }
    }

    /// The magic a caster must have to be given a spell's order, which is also what the cast
    /// takes (for Healing: for each hit point). `None` for an order that is not a spell.
    pub fn spell_needs(&self, order: u8) -> Option<u16> {
        self.spell_needs.get(order as usize).copied().filter(|n| *n > 0)
    }

    /// The ten research slots with the game's own names for them, and for the six spell slots
    /// the spells each one unlocks. Read off the command buttons: a research button carries its
    /// slot number, a spell's button its order number, and the two show the same picture.
    pub fn research(&self) -> Vec<Research> {
        (0..RESEARCH_SLOTS)
            .map(|slot| {
                let mine: Vec<&Button> = self.buttons.iter().filter(|b| b.action == BUTTON_RESEARCHES && b.argument as usize == slot).collect();
                let mut labels: Vec<String> = Vec::new();
                let mut unlocks: Vec<(u8, String)> = Vec::new();
                for button in &mine {
                    if !labels.contains(&button.label) {
                        labels.push(button.label.clone());
                    }
                    for cast in self.buttons.iter().filter(|b| b.action == BUTTON_CASTS && b.picture == button.picture) {
                        let spell = (cast.argument as u8, cast.label.clone());
                        if !unlocks.contains(&spell) {
                            unlocks.push(spell);
                        }
                    }
                }
                Research { slot, labels, unlocks }
            })
            .collect()
    }

    /// The game's own names of all its command buttons, each once, in table order. Warcraft I
    /// has no button that upgrades a Town Hall: this list is how that is known.
    pub fn button_labels(&self) -> Vec<&str> {
        let mut labels: Vec<&str> = Vec::new();
        for button in &self.buttons {
            if !labels.contains(&button.label.as_str()) {
                labels.push(&button.label);
            }
        }
        labels
    }

    /// How long each of the ten research slots takes, in the game's own count.
    pub fn research_times(&self) -> [u8; RESEARCH_SLOTS] {
        self.research_time
    }

    /// What a unit shoots, as a number in the game's list of shot sprites (1 the catapults'
    /// stone, 2 the arrow, 12 nothing); `None` for buildings.
    pub fn shot(&self, kind: u8) -> Option<u8> {
        self.shot.get(kind as usize).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The installed game, if this computer has one (`W1R_GAME` names another place). The tests
    /// that need it pass without doing anything where there is none.
    fn installed() -> Option<Program> {
        let game = std::env::var("W1R_GAME").unwrap_or_else(|_| r"C:\Program Files (x86)\Warcraft I Remastered".into());
        Program::open(&crate::resources::data_root(Path::new(&game))).ok()
    }

    #[test]
    fn a_file_that_is_not_a_program_is_refused() {
        assert!(Program::from_bytes(vec![0; 16]).is_err());
        assert!(Program::from_bytes(b"MZ".iter().copied().chain(std::iter::repeat(0).take(200)).collect()).is_err());
    }

    #[test]
    fn numbers_come_out_of_the_installed_game() {
        let Some(program) = installed() else { return };
        if !program.is_known_build() {
            assert!(Numbers::read(&program).is_err(), "another build must be refused, not read");
            return;
        }
        let n = Numbers::read(&program).expect("the known build reads");
        // a handful of numbers that are in the game's manual
        assert_eq!(n.hit_points(0), 60);
        assert_eq!(n.hit_points(40), 2500);
        let footman = n.stats(0).unwrap();
        assert_eq!((footman.armor, footman.gold, footman.time), (2, 40, 60));
        assert_eq!(n.stats(8).unwrap().range, 5);
        assert_eq!(n.footprint(45), (3, 2));
        assert_eq!(n.footprint(0), (1, 1));
        assert!(n.has_magic(10) && !n.has_magic(0));
        assert_eq!((n.other_race(0), n.other_race(33), n.other_race(50)), (1, 32, 50));
        assert_eq!(n.shot(4), n.shot(5));
        // sight: a square of odd width for every unit. A unit and its twin mostly see the same,
        // but not always: the game gives the Conjurer 9 and the Warlock 7, the Cleric 5 and the
        // Necrolyte 7, so that is not asserted.
        for kind in 0..14u8 {
            let width = n.sight_width(kind).unwrap();
            assert!(width % 2 == 1 && width >= 5, "sight of {kind}");
        }
        assert_eq!(n.sight_width(0), n.sight_width(1));
        assert!(n.sight_width(4) > n.sight_width(8) && n.sight_width(8) > n.sight_width(0));
        let (first, second) = n.upgrade_prices();
        assert!(first > 0 && second > first);
        assert!(n.research_times().iter().all(|t| *t > 0));
        // research: equipment by the step held, then three spell prices twice over
        assert_eq!(n.research_price(0, 0), Some(first));
        assert_eq!(n.research_price(9, 1), Some(second));
        assert_eq!(n.research_price(1, 2), None);
        let spells: Vec<u32> = (3..9).map(|slot| n.research_price(slot, 0).unwrap()).collect();
        assert!(spells[0] < spells[1] && spells[1] < spells[2]);
        assert_eq!(spells[..3], spells[3..]);
        assert_eq!(n.research_price(10, 0), None);
        // spells: every one named here has a cost, nothing else does; the two great summons
        // take a full bar of magic, and each race's twin spell costs the same
        for &(order, name, _) in SPELLS {
            assert!(n.spell_needs(order).is_some(), "{name}");
        }
        assert!((0..17).all(|order| n.spell_needs(order).is_none()));
        assert_eq!((n.spell_needs(22), n.spell_needs(23)), (Some(255), Some(255)));
        assert_eq!(n.spell_needs(24), n.spell_needs(25));
        assert_eq!(n.spell_needs(19), n.spell_needs(21));
        assert_eq!(n.spell_needs(26), n.spell_needs(27));
        // research slots, from the game's own buttons: four of equipment that unlock no spell,
        // six of spells; between them the six unlock every spell order, each exactly once
        let research = n.research();
        assert_eq!(research.len(), RESEARCH_SLOTS);
        assert!(research.iter().all(|r| !r.labels.is_empty()));
        for slot in [0, 1, 2, 9] {
            assert!(research[slot].unlocks.is_empty() && research[slot].labels.iter().all(|l| l.starts_with("upgrade_")), "slot {slot}");
        }
        let mut unlocked: Vec<u8> = Vec::new();
        for slot in 3..9 {
            assert!(research[slot].labels.iter().all(|l| l.starts_with("research_")), "slot {slot}");
            let mut orders: Vec<u8> = research[slot].unlocks.iter().map(|u| u.0).collect();
            orders.dedup();
            unlocked.extend(orders);
        }
        unlocked.sort();
        unlocked.dedup();
        assert_eq!(unlocked, SPELLS.iter().map(|s| s.0).collect::<Vec<u8>>());
        // the great summons cost a full bar and sit in the dearest slot of their building
        assert!(research[5].unlocks.iter().all(|u| u.0 == 22 || u.0 == 23));
        // Warcraft I builds a Town Hall and never upgrades it
        let labels = n.button_labels();
        assert!(labels.contains(&"build_townhall"));
        assert!(!labels.iter().any(|l| l.contains("keep") || l.contains("castle") || l.contains("upgrade_town")));
        assert!(n.stats(52).is_none());
        // things nobody can make have no price
        assert_eq!(n.stats(14).unwrap().gold, 0);
    }
}
