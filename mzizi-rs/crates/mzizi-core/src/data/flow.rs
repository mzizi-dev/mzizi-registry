//! What is under `mzizi-diagram`: where each box of a diagram stands, and the line of each link.
//!
//! - A box stands under every box that leads to it. A link that leads back up is drawn up, beside the
//!   way down, and never turns the diagram round.
//! - A line goes between the boxes and never through one.
//! - The same diagram always comes out the same: whole numbers, and no chance in it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use alloc::vec;
use alloc::vec::Vec;

/// A place, from the top left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    /// How far along.
    pub x: i32,
    /// How far down.
    pub y: i32,
}

/// What the boxes measure. Every box is as wide as the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sizes {
    /// How wide a box is.
    pub width: i32,
    /// The room between two boxes beside each other.
    pub beside: i32,
    /// The room between one row and the next, for the lines and their words.
    pub between: i32,
    /// The room round it all.
    pub edge: i32,
}

/// A diagram, laid out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// How wide it is.
    pub width: i32,
    /// How tall it is.
    pub height: i32,
    /// The top left of each box, in the order the boxes were given.
    pub boxes: Vec<Point>,
    /// The line of each link, in the order the links were given: where it starts, where it bends and
    /// where it ends. Empty for a link that goes nowhere: to the box itself, or to one that is not there.
    pub lines: Vec<Vec<Point>>,
}

/// What stands in a row: a box, or a link on its way past.
#[derive(Clone, Copy)]
struct Stop {
    wide: i32,
    centre: i32,
    row: usize,
}

/// The links that lead back up, so that what is left never goes round.
fn backward(boxes: usize, links: &[(usize, usize)]) -> Vec<bool> {
    let mut back = vec![false; links.len()];
    // 0 is not seen, 1 is on the way down from where it began, 2 is done.
    let mut seen = vec![0_u8; boxes];
    for start in 0..boxes {
        if seen[start] != 0 {
            continue;
        }
        seen[start] = 1;
        let mut path = vec![(start, 0_usize)];
        while let Some((at, next)) = path.last_mut() {
            let from = *at;
            let Some((i, to)) = links
                .iter()
                .enumerate()
                .skip(*next)
                .find(|(_, link)| link.0 == from)
                .map(|(i, link)| (i, link.1))
            else {
                seen[from] = 2;
                path.pop();
                continue;
            };
            *next = i + 1;
            if to == from {
                continue;
            }
            match seen[to] {
                0 => {
                    seen[to] = 1;
                    path.push((to, 0));
                }
                1 => back[i] = true,
                _ => {}
            }
        }
    }
    back
}

/// Each stop of a row is moved to where it wants to be, as near as the others let it.
fn settle(row: &[usize], wants: &[i32], stops: &mut [Stop], beside: i32) {
    let mut free = i32::MIN;
    for (&stop, &want) in row.iter().zip(wants) {
        let half = stops[stop].wide / 2;
        stops[stop].centre = want.max(free.saturating_add(half));
        free = stops[stop].centre + half + beside;
    }
    // Pushed along by the ones before them, they have all drifted one way: bring the row back.
    let drift: i32 = row
        .iter()
        .zip(wants)
        .map(|(&stop, &want)| stops[stop].centre - want)
        .sum();
    let back = drift / i32::try_from(row.len().max(1)).unwrap_or(1);
    for &stop in row {
        stops[stop].centre -= back;
    }
}

/// Where these boxes stand, each as tall as this, and the lines of the links between them.
#[must_use]
pub fn plan(tall: &[i32], links: &[(usize, usize)], sizes: Sizes) -> Plan {
    let count = tall.len();
    if count == 0 {
        return Plan::default();
    }
    let drawn: Vec<bool> = links
        .iter()
        .map(|(from, to)| from != to && *from < count && *to < count)
        .collect();
    let known: Vec<(usize, usize)> = links
        .iter()
        .zip(&drawn)
        .map(|(link, drawn)| if *drawn { *link } else { (0, 0) })
        .collect();
    let back = backward(count, &known);
    // Every link, pointing down.
    let down: Vec<(usize, usize)> = known
        .iter()
        .zip(&back)
        .map(|(&(from, to), back)| if *back { (to, from) } else { (from, to) })
        .collect();

    // The row of a box is one under the lowest that leads to it.
    let mut row_of = vec![0_usize; count];
    for _ in 0..count {
        let mut moved = false;
        for &(from, to) in &down {
            if from != to && row_of[to] <= row_of[from] {
                row_of[to] = row_of[from] + 1;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    let rows = row_of.iter().max().map_or(1, |most| most + 1);

    // A link over more than one row has a stop of its own in each row it passes.
    let mut stops: Vec<Stop> = row_of
        .iter()
        .map(|row| Stop {
            wide: sizes.width,
            centre: 0,
            row: *row,
        })
        .collect();
    let mut ways: Vec<Vec<usize>> = Vec::with_capacity(down.len());
    for (i, &(from, to)) in down.iter().enumerate() {
        if !drawn[i] {
            ways.push(Vec::new());
            continue;
        }
        let mut way = vec![from];
        for row in row_of[from] + 1..row_of[to] {
            way.push(stops.len());
            stops.push(Stop {
                wide: sizes.beside,
                centre: 0,
                row,
            });
        }
        way.push(to);
        ways.push(way);
    }
    let mut above: Vec<Vec<usize>> = vec![Vec::new(); stops.len()];
    let mut below: Vec<Vec<usize>> = vec![Vec::new(); stops.len()];
    for way in &ways {
        for pair in way.windows(2) {
            below[pair[0]].push(pair[1]);
            above[pair[1]].push(pair[0]);
        }
    }
    let mut lanes: Vec<Vec<usize>> = vec![Vec::new(); rows];
    for (i, stop) in stops.iter().enumerate() {
        lanes[stop.row].push(i);
    }

    // The order in a row: each stands by what it is linked to, so that few lines cross.
    let mut at = vec![0_usize; stops.len()];
    let number = |lane: &[usize], at: &mut Vec<usize>| {
        for (i, &stop) in lane.iter().enumerate() {
            at[stop] = i;
        }
    };
    for lane in &lanes {
        number(lane, &mut at);
    }
    for turn in 0..6 {
        let downward = turn % 2 == 0;
        for step in 0..rows {
            let row = if downward { step } else { rows - 1 - step };
            let beside = if downward { &above } else { &below };
            let mean = |stop: usize, at: &[usize]| {
                let to = &beside[stop];
                if to.is_empty() {
                    at[stop] * 1000
                } else {
                    to.iter().map(|&s| at[s] * 1000).sum::<usize>() / to.len()
                }
            };
            let mut lane = core::mem::take(&mut lanes[row]);
            lane.sort_by_key(|&stop| mean(stop, &at));
            number(&lane, &mut at);
            lanes[row] = lane;
        }
    }

    // How far along: first side by side, then nearer and nearer to what each is linked to.
    for lane in &lanes {
        let wants = vec![0; lane.len()];
        settle(lane, &wants, &mut stops, sizes.beside);
    }
    for turn in 0..12 {
        let downward = turn % 2 == 0;
        for step in 0..rows {
            let row = if downward { step } else { rows - 1 - step };
            let beside = if downward { &above } else { &below };
            let wants: Vec<i32> = lanes[row]
                .iter()
                .map(|&stop| {
                    let to = &beside[stop];
                    i32::try_from(to.len())
                        .ok()
                        .filter(|n| *n > 0)
                        .map_or(stops[stop].centre, |n| {
                            to.iter().map(|&s| stops[s].centre).sum::<i32>() / n
                        })
                })
                .collect();
            settle(&lanes[row], &wants, &mut stops, sizes.beside);
        }
    }
    let left = stops.iter().map(|s| s.centre - s.wide / 2).min();
    let right = stops.iter().map(|s| s.centre + s.wide / 2).max();
    let shift = sizes.edge - left.unwrap_or(0);

    // How far down: a row is as tall as its tallest box, and the others stand in its middle.
    let mut tops = Vec::with_capacity(rows);
    let mut heights = vec![0; rows];
    for (i, row) in row_of.iter().enumerate() {
        heights[*row] = heights[*row].max(tall[i]);
    }
    let mut y = sizes.edge;
    for height in &heights {
        tops.push(y);
        y += height + sizes.between;
    }
    let top = |i: usize| tops[row_of[i]] + (heights[row_of[i]] - tall[i]) / 2;

    let lines = ways
        .iter()
        .enumerate()
        .map(|(i, way)| {
            let (Some(&first), Some(&last)) = (way.first(), way.last()) else {
                return Vec::new();
            };
            // The way back up stands beside the way down, so that the two are not one line.
            let aside = if back[i] { sizes.width / 4 } else { 0 };
            let mut line = vec![Point {
                x: stops[first].centre + shift + aside,
                y: top(first) + tall[first],
            }];
            for &stop in way.iter().take(way.len() - 1).skip(1) {
                // Straight past the row, from its top to its foot.
                let x = stops[stop].centre + shift;
                let row = stops[stop].row;
                line.push(Point { x, y: tops[row] });
                line.push(Point {
                    x,
                    y: tops[row] + heights[row],
                });
            }
            line.push(Point {
                x: stops[last].centre + shift + aside,
                y: top(last),
            });
            if back[i] {
                line.reverse();
            }
            line
        })
        .collect();
    Plan {
        width: right.unwrap_or(0) + shift + sizes.edge,
        height: y - sizes.between + sizes.edge,
        boxes: (0..count)
            .map(|i| Point {
                x: stops[i].centre - sizes.width / 2 + shift,
                y: top(i),
            })
            .collect(),
        lines,
    }
}
