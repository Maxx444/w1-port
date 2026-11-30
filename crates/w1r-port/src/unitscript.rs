//! Each game's unit script (`script.bin`): which rows of a unit's sprite its walking, its
//! attack and its death use, and in what order. Read so that a Warcraft I unit's frames can be
//! put into the order Warcraft II's script will play them in. See `docs/formats.md`, "Unit
//! scripts".
//!
//! Layout, the same in both games: a table of `u16`, one per unit type, pointing at six `u16`
//! pointers (one per state: 1 is dying, 3 walking, 4 attacking), each pointing at byte code. A
//! frame number in the code is `row * 5`: a sprite has five facings to a row and the game adds
//! the facing itself.
//!
//! The byte code differs a little between the games:
//!
//! | Code | Warcraft I | Warcraft II |
//! |---|---|---|
//! | 0 | checkpoint (a new order may start) | the same |
//! | 1 n | wait | the same |
//! | 2 | stop | the same |
//! | 3 nn | jump | the same |
//! | 4 f | show frame f | the same |
//! | 5 n | move n pixels | the same |
//! | 6 n f | move n pixels and show frame f | the same |
//! | 7 n | wait, shorter with the speed upgrade | the same |
//! | 8 | sound | (not seen) |
//! | 9 | the blow lands | wait n |
//! | 10 | wait n, one longer when carrying | sound |
//! | 11 | | the blow lands |
//! | 12 | | wait n |
//!
//! Warcraft I's codes were first named by OdinWar1 (`animation.odin`, `native_motion.odin`);
//! both tables here were then checked by decoding: every unit this tool converts decodes without
//! an unknown code, and the Footman's rows match what its frames show.

#[derive(Clone, Copy, PartialEq)]
pub enum Game {
    One,
    Two,
}

/// The rows of a unit's sprite by what they are for, each list in the order the script first
/// shows them. `before` and `after` are the attack's rows before and after the blow lands.
#[derive(Debug, Default, Clone)]
pub struct Moves {
    pub walk: Vec<Row>,
    pub before: Vec<Row>,
    pub after: Vec<Row>,
    pub death: Vec<Row>,
}

/// A row and how many times the script shows it in one pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Row {
    pub row: usize,
    pub times: usize,
}

enum Step {
    Frame(usize),
    Blow,
}

fn word(b: &[u8], at: usize) -> Result<usize, String> {
    b.get(at..at + 2).map(|p| u16::from_le_bytes([p[0], p[1]]) as usize).ok_or_else(|| format!("the script ends before byte {at}"))
}

/// Follows one state's code until it stops or comes back to where it has been.
fn run(b: &[u8], mut pc: usize, game: Game) -> Result<Vec<Step>, String> {
    let (blow, one_byte, none): (u8, &[u8], &[u8]) = match game {
        Game::One => (9, &[1, 4, 5, 7, 10], &[0, 8, 9]),
        Game::Two => (11, &[1, 4, 5, 7, 9, 12], &[0, 10, 11]),
    };
    let mut steps = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    while pc < b.len() && seen.insert(pc) && steps.len() < 512 {
        let op = b[pc];
        pc += 1;
        let frame = |f: u8| -> Result<Step, String> {
            if !f.is_multiple_of(5) {
                return Err(format!("frame {f} is not the first of a row of five"));
            }
            Ok(Step::Frame(f as usize / 5))
        };
        match op {
            2 => break,
            3 => pc = word(b, pc)?,
            4 => {
                steps.push(frame(*b.get(pc).ok_or("the script ends inside a code")?)?);
                pc += 1;
            }
            6 => {
                steps.push(frame(*b.get(pc + 1).ok_or("the script ends inside a code")?)?);
                pc += 2;
            }
            _ if op == blow => steps.push(Step::Blow),
            _ if one_byte.contains(&op) => pc += 1,
            _ if none.contains(&op) => {}
            _ => return Err(format!("code {op} at byte {} is not one this tool knows", pc - 1)),
        }
    }
    Ok(steps)
}

/// How fast a unit type walks: the pixels it moves and the ticks it waits in one pass of its
/// walking state. A map cell is 16 pixels in Warcraft I and 32 in Warcraft II, so the two games
/// compare as ticks for one cell. Every wait is counted whole; the wait that the speed upgrade
/// shortens (code 7) is counted as written, so this is the speed before any upgrade.
pub fn pace(script: &[u8], kind: usize, game: Game) -> Result<(usize, usize), String> {
    let (waits, one_byte, none): (&[u8], &[u8], &[u8]) = match game {
        Game::One => (&[1, 7, 10], &[1, 4, 5, 7, 10], &[0, 8, 9]),
        Game::Two => (&[1, 7, 9, 12], &[1, 4, 5, 7, 9, 12], &[0, 10, 11]),
    };
    let mut pc = word(script, word(script, kind * 2)? + 3 * 2)?;
    let (mut pixels, mut ticks) = (0usize, 0usize);
    let mut seen = std::collections::BTreeSet::new();
    while pc < script.len() && seen.insert(pc) && seen.len() < 512 {
        let op = script[pc];
        let next = |n: usize| script.get(pc + n).copied().ok_or("the script ends inside a code");
        match op {
            2 => break,
            3 => {
                pc = word(script, pc + 1)?;
                continue;
            }
            6 => {
                pixels += next(1)? as usize;
                pc += 3;
                continue;
            }
            _ if one_byte.contains(&op) => {
                let n = next(1)? as usize;
                if op == 5 {
                    pixels += n;
                }
                if waits.contains(&op) {
                    ticks += n;
                }
                pc += 2;
                continue;
            }
            _ if none.contains(&op) => {}
            _ => return Err(format!("code {op} at byte {pc} is not one this tool knows")),
        }
        pc += 1;
    }
    Ok((pixels, ticks))
}

fn tally(rows: impl Iterator<Item = usize>, skip: &[usize]) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for r in rows {
        if skip.contains(&r) {
            continue;
        }
        match out.iter_mut().find(|x| x.row == r) {
            Some(x) => x.times += 1,
            None => out.push(Row { row: r, times: 1 }),
        }
    }
    out
}

/// What one unit type's script does with its sprite's rows.
pub fn moves(script: &[u8], kind: usize, game: Game) -> Result<Moves, String> {
    let root = word(script, kind * 2)?;
    let state = |n: usize| -> Result<Vec<Step>, String> { run(script, word(script, root + n * 2)?, game) };
    let frames = |steps: &[Step]| steps.iter().filter_map(|s| if let Step::Frame(r) = s { Some(*r) } else { None }).collect::<Vec<_>>();
    let walk = tally(frames(&state(3)?).into_iter(), &[]);
    let idle = walk.first().map(|r| r.row).unwrap_or(0);
    let attack = state(4)?;
    let at = attack.iter().position(|s| matches!(s, Step::Blow)).unwrap_or(attack.len());
    let before = tally(frames(&attack[..at]).into_iter(), &[idle]);
    let mut skip: Vec<usize> = before.iter().map(|r| r.row).collect();
    skip.push(idle);
    let after = tally(frames(&attack[at..]).into_iter(), &skip);
    let death = tally(frames(&state(1)?).into_iter(), &[]);
    Ok(Moves { walk, before, after, death })
}

/// `want` rows chosen from `have`, in order. With more to choose from than wanted, the rows the
/// script shows most often are kept (a catapult's arm swinging back and forth); if it shows them
/// all equally, they are taken evenly, keeping the one nearest the blow (`keep_last`) or the
/// first. With fewer than wanted, rows are held for more than one.
fn pick(have: &[Row], want: usize, keep_last: bool) -> Vec<usize> {
    let m = have.len();
    if m == 0 || want == 0 {
        return Vec::new();
    }
    if want >= m {
        return (0..want).map(|i| have[i * m / want].row).collect();
    }
    if have.iter().any(|r| r.times != have[0].times) {
        let mut by_times: Vec<usize> = (0..m).collect();
        by_times.sort_by(|a, b| have[*b].times.cmp(&have[*a].times).then(a.cmp(b)));
        let mut kept: Vec<usize> = by_times[..want].to_vec();
        kept.sort();
        return kept.into_iter().map(|i| have[i].row).collect();
    }
    if want == 1 {
        return vec![if keep_last { have[m - 1].row } else { have[0].row }];
    }
    (0..want).map(|i| have[((i * (m - 1)) as f64 / (want - 1) as f64).round() as usize].row).collect()
}

/// For every row of the Warcraft II unit's sprite, the Warcraft I row that goes there, and a
/// line for each thing that did not fit one to one.
pub fn row_map(w1: &Moves, w2: &Moves) -> (Vec<usize>, Vec<String>) {
    let mut notes = Vec::new();
    let rows = [&w2.walk, &w2.before, &w2.after, &w2.death].iter().flat_map(|l| l.iter().map(|r| r.row)).max().map(|r| r + 1).unwrap_or(1);
    let idle = w1.walk.first().map(|r| r.row).unwrap_or(0);
    let mut map: Vec<Option<usize>> = vec![None; rows];
    let mut put = |what: &str, theirs: &[Row], ours: &[Row], keep_last: bool, notes: &mut Vec<String>| {
        if theirs.is_empty() {
            return;
        }
        let chosen = pick(ours, theirs.len(), keep_last);
        if ours.len() != theirs.len() {
            notes.push(format!(
                "{what}: Warcraft II shows {} rows, Warcraft I has {} ({:?}); used {:?}",
                theirs.len(),
                ours.len(),
                ours.iter().map(|r| r.row).collect::<Vec<_>>(),
                chosen
            ));
        }
        for (t, row) in theirs.iter().zip(chosen) {
            map[t.row] = Some(row);
        }
    };
    put("walking", &w2.walk, &w1.walk, false, &mut notes);
    // An attack with no rows on one side of the blow borrows from the other side.
    let before: &[Row] = if w1.before.is_empty() { &w1.after[..w1.after.len().min(1)] } else { &w1.before };
    let after: &[Row] = if w1.after.is_empty() { &w1.before[w1.before.len().saturating_sub(1)..] } else { &w1.after };
    put("attack, before the blow", &w2.before, before, true, &mut notes);
    put("attack, after the blow", &w2.after, after, false, &mut notes);
    put("dying", &w2.death, &w1.death, true, &mut notes);
    let unused: Vec<usize> = (0..rows).filter(|r| map[*r].is_none()).collect();
    if !unused.is_empty() {
        notes.push(format!("Warcraft II rows {unused:?} are in no script state read here; they get the standing row"));
    }
    (map.into_iter().map(|r| r.unwrap_or(idle)).collect(), notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(v: &[usize]) -> Vec<Row> {
        v.iter().map(|r| Row { row: *r, times: 1 }).collect()
    }

    #[test]
    fn footman_rows_line_up() {
        // Warcraft I's Footman against Warcraft II's, as both scripts decode
        let w1 = Moves { walk: rows(&[0, 3, 6, 11, 9]), before: rows(&[1, 4, 7]), after: rows(&[10, 12]), death: rows(&[2, 5, 8]) };
        let w2 = Moves { walk: rows(&[0, 1, 2, 3, 4]), before: rows(&[5, 6, 7]), after: rows(&[8]), death: rows(&[9, 10, 11]) };
        let (map, notes) = row_map(&w1, &w2);
        assert_eq!(map, vec![0, 3, 6, 11, 9, 1, 4, 7, 10, 2, 5, 8]);
        assert_eq!(notes.len(), 1); // the fifth attack row has no place
    }

    #[test]
    fn the_rows_shown_most_are_kept() {
        let have = [Row { row: 4, times: 2 }, Row { row: 6, times: 2 }, Row { row: 8, times: 3 }, Row { row: 9, times: 3 }];
        assert_eq!(pick(&have, 2, false), vec![8, 9]);
    }

    #[test]
    fn pace_adds_up_moves_and_waits() {
        // type 0's table is at byte 2; its walking state (the fourth of six) is at byte 14
        let mut script = vec![2, 0];
        script.extend_from_slice(&[0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0]);
        // move 2, wait 3, move 1 and show frame 0, the upgrade's wait 4, show frame 5, back to the start
        script.extend_from_slice(&[5, 2, 1, 3, 6, 1, 0, 7, 4, 4, 5, 3, 14, 0]);
        assert_eq!(pace(&script, 0, Game::One), Ok((3, 7)));
        // Warcraft II counts code 9 as a wait where Warcraft I has it as the blow
        let two: Vec<u8> = script.iter().copied().chain([0u8; 0]).collect();
        assert_eq!(pace(&two, 0, Game::Two), Ok((3, 7)));
        assert!(pace(&[2, 0, 0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 99], 0, Game::One).is_err());
    }

    #[test]
    fn too_few_rows_are_held() {
        assert_eq!(pick(&rows(&[2, 5, 8]), 5, true), vec![2, 2, 5, 5, 8]);
    }
}
