//! What an ironworks is built of: halls with trusses and torn roofs, a shed
//! with north lights, blast furnaces of steel and of stone, stoves, chimneys,
//! pipes on trestles, a hoist, bins for ore. Each in the present frame of the
//! `Kit`, its floor at 0; old, rusty and partly fallen in.
use super::house::{gap, plate, wall, Gap, Wall};
use super::kit::*;
use super::parts::dice;
use super::*;
#[cfg(target_arch = "wasm32")]
use crate::platform::std;
use macroquad::math::Affine3A;
use std::f32::consts::{FRAC_PI_2, TAU};

pub const BRICK: [f32; 3] = [0.56, 0.49, 0.46];
pub const RUST: [f32; 3] = [0.36, 0.27, 0.22];
const DARK: [f32; 3] = [0.25, 0.23, 0.22];
const CEMENT: [f32; 3] = [0.52, 0.50, 0.47];

pub fn tone(c: [f32; 3], t: f32) -> [f32; 3] {
    c.map(|c| c * t)
}

fn steel(k: &mut Kit, col: [f32; 3], wear: f32) {
    k.paint(Mat::Metal, col);
    k.wear = wear;
}

/// Section of something in y and height, drawn along x from x0 to x1.
fn along(k: &mut Kit, shape: &[(f32, f32)], x0: f32, x1: f32) {
    k.within(Affine3A::from_rotation_y(-FRAC_PI_2), |k| k.slab(shape, -x1, -x0));
}

/// A hall: its ridge runs along z, 0 is its middle.
#[derive(Clone, Copy)]
pub struct Hall {
    pub a: f32,
    /// how many trusses' distances long, and that distance
    pub bays: usize,
    pub bay: f32,
    pub eaves: f32,
    pub ridge: f32,
    /// the long sides (+x, -x) are walls; else a row of columns, or nothing
    /// where the next hall has them
    pub sides: [Side; 2],
    /// how much of the roof is gone, 0..1
    pub torn: f32,
    /// a wide gate in the middle of the long sides
    pub cross: bool,
    pub seed: i32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Wall,
    Columns,
    None,
}

impl Hall {
    pub fn b(&self) -> f32 {
        self.bays as f32 * self.bay * 0.5
    }
}

pub const THICK: f32 = 0.55;

pub fn hall(k: &mut Kit, h: &Hall) {
    let (a, b) = (h.a, h.b());
    let slope = (h.ridge - h.eaves) / a;
    let from = k.v.len();
    let foot = k.at.translation.y;
    let brick = tone(BRICK, 0.92 + 0.14 * dice(h.seed, 1));
    // gables, with a gate one flies through and a round-headed window over it
    let gate = [gap(a, 5.2, 0.0, 5.2, 1.2), gap(a - 5.8, 1.8, 1.5, 3.4, 0.9), gap(a + 5.8, 1.8, 1.5, 3.4, 0.9)];
    for s in [0.0f32, 1.0] {
        let f = Affine3A::from_rotation_y(TAU * 0.5 * s) * Affine3A::from_translation(v3(-a, 0.0, b + THICK));
        let seed = h.seed as f32 + 13.0 * s;
        k.within(f, |k| {
            k.paint(Mat::Brick, brick);
            let w = Wall { len: 2.0 * a, thick: THICK, gaps: &gate, broken: 0.0, round: 0.0 };
            wall(k, w, &|_| -0.5, &|x| h.eaves + slope * (a - (x - a).abs()) + 0.75 - if h.torn > 0.5 { 1.2 * (places::noise2(x / 2.1, seed, 8.0)).max(0.0) } else { 0.0 });
            super::house::dress(k, w, tone(brick, 0.78));
            // a band of cut stone at the height of the eaves
            k.paint(Mat::Concrete, CEMENT);
            k.block(v3(0.02, h.eaves - 0.35, 0.002), v3(2.0 * a - 0.02, h.eaves - 0.05, 0.12), 0.02);
        });
    }
    for (i, side) in h.sides.into_iter().enumerate() {
        let s = if i == 0 { 1.0f32 } else { -1.0 };
        if side == Side::Wall {
            let f = Affine3A::from_rotation_y(FRAC_PI_2 * s) * Affine3A::from_translation(v3(-b, 0.0, a));
            let gaps: Vec<Gap> = (0..h.bays).map(|j| {
                let m = (j as f32 + 0.5) * h.bay;
                // a few of them are doors
                if h.cross && j == h.bays / 2 { gap(m, h.bay - 0.86, 0.0, 5.2, 1.2) } else if dice(h.seed * 31 + j as i32, 3 + i as i32) < 0.16 { gap(m, 3.4, 0.0, 4.3, 1.0) } else { gap(m, 2.3, 1.5, h.eaves - 3.4, 0.9) }
            }).collect();
            k.within(f, |k| {
                k.paint(Mat::Brick, brick);
                let w = Wall { len: 2.0 * b, thick: THICK, gaps: &gaps, broken: 0.0, round: 0.0 };
                wall(k, w, &|_| -0.5, &|_| h.eaves);
                super::house::dress(k, w, tone(brick, 0.78));
                // pillars between the bays, a cornice
                k.paint(Mat::Brick, tone(brick, 0.90));
                for j in 0..=h.bays {
                    let x = (j as f32 * h.bay).clamp(0.45, 2.0 * b - 0.45);
                    k.block(v3(x - 0.42, -0.5, -0.02), v3(x + 0.42, h.eaves - 0.5, 0.24), 0.02);
                }
                k.block(v3(0.03, h.eaves - 0.48, -0.03), v3(2.0 * b - 0.03, h.eaves - 0.03, 0.34), 0.03);
                // bars of the windows, most panes are broken
                for (j, g) in gaps.iter().enumerate().filter(|g| g.1.y0 > 0.5) {
                    sash(k, g, h.seed * 97 + j as i32 + 50 * i as i32);
                }
            });
        } else if side == Side::Columns {
            for j in 1..h.bays {
                let z = -b + j as f32 * h.bay;
                steel(k, RUST, 0.6);
                k.girder(v3(s * a, 0.0, z), v3(s * a, h.eaves - 0.5, z), 0.34, 0.42);
                k.paint(Mat::Concrete, CEMENT);
                k.block(v3(s * a - 0.5, -0.4, z - 0.5), v3(s * a + 0.5, 0.18, z + 0.5), 0.03);
                steel(k, RUST, 0.6);
                for e in [-1.0f32, 1.0] {
                    k.bar(v3(s * a, h.eaves - 1.9, z), v3(s * a, h.eaves - 0.55, z + e * 1.35), 0.12, 0.14);
                }
            }
            steel(k, RUST, 0.55);
            k.girder(v3(s * a, h.eaves - 0.26, -b), v3(s * a, h.eaves - 0.26, b), 0.36, 0.48);
        }
    }
    // trusses
    for j in 1..h.bays {
        let z = -b + j as f32 * h.bay;
        truss(k, a - if h.sides[0] == Side::Wall && h.sides[1] == Side::Wall { 0.02 } else { 0.22 }, h.eaves, h.ridge, z, slope);
    }
    // purlins, and the sheets on them
    let rows = (a / 2.2).round() as usize;
    let l = (1.0 + slope * slope).sqrt();
    for s in [-1.0f32, 1.0] {
        for r in 0..=rows {
            let x = (a - 0.34) * (1.0 - r as f32 / rows as f32) + 0.12;
            let y = h.ridge - slope * x + 0.10 * l;
            steel(k, RUST, 0.62);
            k.fine(0, |k| k.bar(v3(s * x, y, -b + 0.02), v3(s * x, y, b - 0.02), 0.08, 0.13));
        }
        // sheets of about a metre, each fared in its own way
        let across = 4 * h.bays;
        let w = 2.0 * b / across as f32;
        let state = |r: usize, j: usize| {
            let n = h.seed * 1000 + (r * 256 + j) as i32 * 2 + (s > 0.0) as i32;
            let u = j as f32 * w;
            // holes spread from where the first ones came off
            let whole = 0.5 + 0.42 * places::noise2(u / 9.0 + h.seed as f32 * 3.1, r as f32 / 1.7 * s, 5.0) + 0.20 * places::noise2(u / 2.6, r as f32 * 1.3 * s + h.seed as f32, 6.0) + 0.16 * (dice(n, 1) - 0.5);
            let edge = whole < h.torn + 0.10;
            // near a hole some slid down or hang
            let slip = if edge && dice(n, 2) < 0.45 { 0.15 + 0.75 * dice(n, 3) } else { 0.05 * dice(n, 3) };
            (whole, edge, if r == 0 { slip * 0.4 } else { slip })
        };
        for r in 0..rows {
            for j in 0..across {
                let n = h.seed * 1000 + (r * 256 + j) as i32 * 2 + (s > 0.0) as i32;
                let u = j as f32 * w;
                let (whole, edge, slip) = state(r, j);
                if whole < h.torn {
                    continue;
                }
                let x = |r: f32| (a + 0.35) * (1.0 - r / rows as f32);
                // (not under one that slid onto it)
                let lift = if edge && (r + 1 == rows || state(r + 1, j).2 <= 0.05) { 0.32 * dice(n, 7).powi(2) } else { 0.0 };
                let (x0, x1) = (x(r as f32) + slip, x(r as f32 + 1.0) - 0.08 + slip + if r + 1 == rows { 0.10 } else { 0.0 });
                let up = 0.005 * (j % 3) as f32;
                // (one that slid does not lie on its neighbours)
                let lap = if edge { -0.024 } else { 0.02 };
                let y = |x: f32, e: f32| h.ridge - slope * x + 0.18 * l + e + up;
                let (z0, z1) = (-b + u - lap, -b + u + w + lap);
                let p = [v3(s * x0, y(x0, 0.05 + lift), z0), v3(s * x0, y(x0, 0.05 + lift * dice(n, 9)), z1), v3(s * x1, y(x1, 0.01), z1), v3(s * x1, y(x1, 0.01), z0)];
                let p = if s > 0.0 { [p[1], p[0], p[3], p[2]] } else { p };
                // panes along the ridge, most are blind
                let glass = r + 1 == rows && dice(h.seed * 77 + j as i32 / 6, 6) < 0.40;
                if glass && dice(n, 4) < 0.5 {
                    continue;
                }
                if glass {
                    k.paint(Mat::Glass, [0.32, 0.45, 0.25]);
                } else {
                    let (t, old) = (0.60 + 0.42 * dice(n, 4), dice(n / 6, 5));
                    // zinc gone dull, every fourth one is rust all over
                    let red = if dice(n, 11) < 0.25 { 0.75 } else { 0.25 * old };
                    k.paint(Mat::Sheet, [0.225 * t, (0.218 - 0.095 * red) * t, (0.205 - 0.125 * red) * t]);
                }
                let under = tone(k.col, 0.75);
                let nrm = (p[2] - p[0]).cross(p[3] - p[1]).normalize();
                k.quad(p);
                let q = p.map(|p| p - nrm * 0.02);
                k.paint(k.mat, under);
                k.quad([q[3], q[2], q[1], q[0]]);
                k.quad([q[0], q[1], p[1], p[0]]);
            }
        }
    }
    k.weather(from, Mat::Brick, foot, foot + h.ridge);
}

/// Iron bars of a window, here and there a pane.
fn sash(k: &mut Kit, g: &Gap, seed: i32) {
    let z = -THICK * 0.55;
    let (a, b, c) = (g.x0, g.x1, g.y0);
    k.fine(1, |k| {
        steel(k, DARK, 0.7);
        for i in 1..4 {
            let x = a + (b - a) * i as f32 / 4.0;
            k.block(v3(x - 0.02, c, z - 0.02), v3(x + 0.02, g.top(x), z + 0.02), 0.0);
        }
        let n = ((g.y1 - c) / 0.62) as usize;
        for i in 1..=n {
            let y = c + (g.y1 - c) * i as f32 / n as f32 - if i == n { 0.06 } else { 0.0 };
            k.block(v3(a, y - 0.02, z - 0.016), v3(b, y + 0.02, z + 0.016), 0.0);
        }
        for i in 0..4 * n {
            if dice(seed * 41 + i as i32, 9) < 0.55 {
                continue;
            }
            let (x, y) = (a + (b - a) * (i % 4) as f32 / 4.0, c + (g.y1 - c) * (i / 4) as f32 / n as f32);
            k.paint(Mat::Glass, [0.5, 0.45, 0.25 + 0.5 * dice(seed + i as i32, 10)]);
            let (w, h) = ((b - a) / 4.0, (g.y1 - c) / n as f32);
            k.quad([v3(x + 0.02, y + 0.02, z), v3(x + w - 0.02, y + 0.02, z), v3(x + w - 0.02, y + h - 0.02, z), v3(x + 0.02, y + h - 0.02, z)]);
        }
    });
}

fn truss(k: &mut Kit, a: f32, eaves: f32, ridge: f32, z: f32, slope: f32) {
    steel(k, RUST, 0.62);
    let y = |x: f32| ridge - slope * x.abs() - 0.06;
    k.bar(v3(-a, eaves - 0.12, z), v3(a, eaves - 0.12, z), 0.12, 0.16);
    k.bar(v3(-a, y(a), z), v3(0.0, y(0.0), z), 0.121, 0.18);
    k.bar(v3(0.0, y(0.0), z), v3(a, y(a), z), 0.119, 0.18);
    let n = (a / 2.3).round() as i32;
    for i in -n + 1..n {
        let x = a * i as f32 / n as f32;
        k.bar(v3(x, eaves - 0.12, z), v3(x, y(x), z), 0.07, 0.07);
        let q = a * (i + if i < 0 { 1 } else { -1 }) as f32 / n as f32;
        if i != 0 {
            k.bar(v3(x, eaves - 0.12, z), v3(q, y(q), z), 0.06, 0.06);
        }
    }
}

/// Shed with north lights: `n` teeth of `w` metres along x, `deep` along z.
/// Its middle is at 0.
pub fn sawtooth(k: &mut Kit, n: usize, w: f32, deep: f32, low: f32, high: f32, seed: i32) {
    let (a, b) = (n as f32 * w * 0.5, deep * 0.5);
    let from = k.v.len();
    let foot = k.at.translation.y;
    let top = |x: f32| {
        // steep to -x, down to +x
        let u = (x / w).rem_euclid(1.0);
        if u < 0.06 { low + (high - low) * u / 0.06 } else { high + (low - high) * (u - 0.06) / 0.94 }
    };
    let brick = tone(BRICK, 1.06);
    let wins: Vec<Gap> = (0..n).map(|i| if i == 1 || i + 2 == n { gap((i as f32 + 0.5) * w, 4.8, 0.0, 4.6, 0.0) } else { gap((i as f32 + 0.5) * w, 4.6, 1.3, 2.6, 0.0) }).collect();
    for s in [0.0f32, 1.0] {
        let f = Affine3A::from_rotation_y(TAU * 0.5 * s) * Affine3A::from_translation(v3(-a, 0.0, b + THICK));
        k.within(f, |k| {
            k.paint(Mat::Brick, brick);
            // each tooth is a wall of its own
            for i in 0..n {
                let g = Gap { x0: w * 0.5 - (wins[i].x1 - wins[i].x0) * 0.5, x1: w * 0.5 + (wins[i].x1 - wins[i].x0) * 0.5, ..wins[i] };
                k.within(Affine3A::from_translation(v3(i as f32 * w, 0.0, 0.0)), |k| {
                    k.paint(Mat::Brick, brick);
                    let one = Wall { len: w, thick: THICK, gaps: &[g], broken: 0.0, round: 0.0 };
                    let up = |x: f32| { let x = x.clamp(0.001, w - 0.001); top(if s == 0.0 { x } else { w - x }) + 0.35 };
                    wall(k, one, &|_| -0.5, &up);
                    super::house::dress(k, one, tone(brick, 0.8));
                    if g.y0 > 0.5 {
                        sash(k, &g, seed * 7 + i as i32);
                    }
                });
            }
        });
    }
    let gate = [gap(b, 5.6, 0.0, 4.4, 0.0), gap(b - 9.0, 3.0, 1.3, 2.4, 0.0), gap(b + 9.0, 3.0, 1.3, 2.4, 0.0)];
    for s in [1.0f32, -1.0] {
        let f = Affine3A::from_rotation_y(FRAC_PI_2 * s) * Affine3A::from_translation(v3(-b, 0.0, a));
        k.within(f, |k| {
            k.paint(Mat::Brick, brick);
            let one = Wall { len: 2.0 * b, thick: THICK, gaps: &gate, broken: 0.0, round: 0.0 };
            wall(k, one, &|_| -0.5, &|_| low + 0.35);
            super::house::dress(k, one, tone(brick, 0.8));
        });
    }
    let rows = (deep / 5.0).round() as usize;
    let d = deep / rows as f32;
    for i in 0..n {
        let x0 = -a + i as f32 * w;
        for j in 0..rows {
            let z0 = -b + j as f32 * d;
            let n0 = seed * 500 + (i * 32 + j) as i32;
            let torn = 0.5 + 0.5 * places::noise2(i as f32 / 1.6, j as f32 / 1.9, seed as f32);
            if torn > 0.30 {
                k.paint(Mat::Sheet, tone([0.34, 0.285, 0.25], 0.66 + 0.40 * dice(n0, 1)));
                let (l, r) = (x0 + 0.06 * w, x0 + w - 0.02);
                let under = (Mat::Sheet, [0.42, 0.40, 0.38]);
                plate(k, [v3(l, high, z0 + d - 0.012), v3(r, low + 0.06, z0 + d - 0.012), v3(r, low + 0.06, z0 + 0.012), v3(l, high, z0 + 0.012)], 0.05, under);
            }
            // the light: bars, and what is left of the panes
            let at = |t: f32, z: f32| v3(x0 + 0.06 * w * t, low + (high - low) * t, z);
            steel(k, DARK, 0.65);
            for m in 0..4 {
                let z = z0 + d * m as f32 / 4.0 + 0.03;
                k.bar(at(0.02, z), at(0.98, z), 0.05, 0.06);
                if dice(n0, 20 + m) > 0.6 {
                    let was = (k.lod, k.solid);
                    k.solid = false;
                    k.paint(Mat::Glass, [0.5, 0.45, 0.3 + 0.5 * dice(n0, 30 + m)]);
                    let (p, q) = (z + 0.03, z + d / 4.0 - 0.03);
                    k.quad([at(0.05, p), at(0.05, q), at(0.95, q), at(0.95, p)]);
                    k.quad([at(0.95, p), at(0.95, q), at(0.05, q), at(0.05, p)]);
                    (k.lod, k.solid) = was;
                    steel(k, DARK, 0.65);
                }
            }
            // columns under the valleys, every second one
            if i > 0 && j > 0 && j % 2 == 0 {
                steel(k, RUST, 0.6);
                k.girder(v3(x0, 0.0, z0), v3(x0, low - 0.35, z0), 0.26, 0.30);
                k.paint(Mat::Concrete, CEMENT);
                k.block(v3(x0 - 0.4, -0.4, z0 - 0.4), v3(x0 + 0.4, 0.15, z0 + 0.4), 0.03);
            }
        }
        steel(k, RUST, 0.6);
        k.girder(v3(x0.max(-a + 0.15), low - 0.19, -b + 0.01), v3(x0.max(-a + 0.15), low - 0.19, b - 0.01), 0.24, 0.34);
        for j in 1..rows {
            let z = -b + j as f32 * d;
            k.bar(v3(x0 + 0.07 * w, high - 0.14, z), v3(x0 + w - 0.03, low - 0.08, z), 0.10, 0.16);
        }
    }
    k.weather(from, Mat::Brick, foot, foot + high);
}

/// Around a middle: `n` places on a circle.
fn ring(r: f32, n: usize, y: f32) -> Vec<Vec3> {
    (0..n).map(|i| { let (s, c) = (TAU * (i as f32 + 0.5) / n as f32).sin_cos(); v3(c * r, y, s * r) }).collect()
}

/// A walk around something round, from r0 to r1, with its rail.
fn gallery(k: &mut Kit, y: f32, r0: f32, r1: f32, n: usize) {
    let (p, q) = (ring(r0, n, y), ring(r1, n, y));
    for i in 0..n {
        let j = (i + 1) % n;
        steel(k, [0.40, 0.37, 0.34], 0.62);
        let under = (Mat::Metal, [0.32, 0.29, 0.27]);
        plate(k, [p[i], p[j], q[j], q[i]], 0.06, under);
        steel(k, RUST, 0.6);
        k.bar(q[i] - Vec3::Y * 0.14, q[j] - Vec3::Y * 0.14, 0.08, 0.20);
        k.bar(p[i] - Vec3::Y * 0.16, q[i] - Vec3::Y * 0.16, 0.08, 0.18);
        k.rail(&[q[i], q[j]]);
    }
}

/// How high the mouth of the steel furnace lies.
pub const MOUTH: f32 = 25.0;

/// Blast furnace in a shell of steel plates on eight columns.
pub fn furnace(k: &mut Kit) {
    k.paint(Mat::Concrete, tone(CEMENT, 0.8));
    k.cone(v3(0.0, -0.6, 0.0), v3(0.0, 0.7, 0.0), 8.4, 8.2, 24, true);
    let shell = [(4.6, 0.7), (4.6, 4.2), (4.3, 4.4), (5.3, 8.6), (5.35, 10.0), (3.7, 21.6), (3.7, MOUTH - 1.2), (2.7, MOUTH), (0.0, MOUTH)];
    steel(k, [0.34, 0.26, 0.22], 0.78);
    k.lathe(Vec3::ZERO, Vec3::Y, &shell, 32);
    // hoops, and seams of rivets as thin straps
    let r = |y: f32| 5.35 + (3.7 - 5.35) * (y - 10.0) / 11.6;
    for i in 0..8 {
        let y = 10.6 + 1.45 * i as f32;
        steel(k, tone(RUST, 0.85), 0.75);
        k.lathe(Vec3::ZERO, Vec3::Y, &[(r(y) - 0.02, y - 0.13), (r(y) + 0.07, y - 0.12), (r(y) + 0.07, y + 0.12), (r(y) - 0.02, y + 0.13)], 32);
    }
    for i in 0..5 {
        let y = 1.1 + 0.62 * i as f32;
        k.lathe(Vec3::ZERO, Vec3::Y, &[(4.58, y - 0.16), (4.70, y - 0.14), (4.70, y + 0.14), (4.58, y + 0.16)], 32);
    }
    // columns with a ring on them
    let (low, up) = (ring(7.0, 8, 0.7), ring(6.5, 8, 9.6));
    for i in 0..8 {
        steel(k, RUST, 0.66);
        k.cone(low[i], up[i], 0.38, 0.32, 12, true);
        k.paint(Mat::Concrete, CEMENT);
        k.cube(low[i] + Vec3::Y * 0.1, v3(1.3, 0.5, 1.3), 0.04);
        steel(k, RUST, 0.66);
        k.bar(up[i] + Vec3::Y * 0.1, up[(i + 1) % 8] + Vec3::Y * 0.1, 0.36, 0.55);
    }
    gallery(k, 10.05, 5.2, 7.5, 16);
    gallery(k, 15.8, 4.5, 6.0, 16);
    gallery(k, 21.4, 3.65, 6.2, 16);
    // the hot blast goes round, a bent pipe to each nozzle
    steel(k, [0.38, 0.29, 0.24], 0.72);
    let main = ring(6.1, 16, 5.6);
    for i in 0..16 {
        k.tube(main[i], main[(i + 1) % 16], 0.55, 12);
    }
    for i in 0..8 {
        let p = main[i * 2];
        let d = v3(p.x, 0.0, p.z).normalize();
        k.pipe(&[p - Vec3::Y * 0.4, d * 5.7 + Vec3::Y * 3.4, d * 4.5 + Vec3::Y * 2.9], 0.17, 10);
    }
    // head: a frame for the hoist, the bell, two offtakes
    let s = 2.5;
    steel(k, RUST, 0.64);
    for (x, z) in [(-s, -s), (s, -s), (s, s), (-s, s)] {
        k.girder(v3(x, 21.3, z), v3(x, 34.0, z), 0.26, 0.28);
    }
    for (i, y) in [28.0f32, 31.0, 33.9].into_iter().enumerate() {
        let c = [v3(-s, y, -s), v3(s, y, -s), v3(s, y, s), v3(-s, y, s)];
        for j in 0..4 {
            k.bar(c[j], c[(j + 1) % 4], 0.16, 0.24);
            if i > 0 && j != 2 {
                k.bar(c[j] - Vec3::Y * 2.9, c[(j + 1) % 4], 0.09, 0.09);
            }
        }
    }
    k.deck(v3(-s - 0.9, 34.1, -s - 0.9), v3(s + 0.9, 34.1, s + 0.9));
    let (a, b) = (s + 0.85, 34.1);
    k.rail(&[v3(-a, b, -a), v3(a, b, -a), v3(a, b, a), v3(-a, b, a), v3(-a, b, -a)]);
    steel(k, tone(RUST, 0.9), 0.72);
    k.cone(v3(0.0, MOUTH - 0.02, 0.0), v3(0.0, MOUTH + 1.6, 0.0), 1.0, 1.9, 20, true);
    k.tube(v3(0.0, MOUTH + 1.5, 0.0), v3(0.0, 33.9, 0.0), 0.12, 8);
    k.ladder(v3(6.9, 10.05, 0.3), 5.6);
}

/// Two pipes rise from its head, join and come down to the cleaner at `to`
/// (its top, in the frame of the furnace).
pub fn downcomer(k: &mut Kit, to: Vec3) {
    steel(k, [0.37, 0.28, 0.23], 0.74);
    let d = v3(to.x, 0.0, to.z).normalize();
    let side = d.cross(Vec3::Y);
    let knot = d * 4.6 + Vec3::Y * 36.5;
    for s in [-1.0f32, 1.0] {
        let foot = side * s * 2.0 + d * 1.6 + Vec3::Y * (MOUTH - 0.9);
        k.pipe(&[foot, side * s * 3.6 + d * 3.6 + Vec3::Y * 30.0, knot], 0.62, 14);
    }
    k.pipe(&[knot + Vec3::Y * 1.0, knot - Vec3::Y * 0.2, to], 0.95, 16);
}

/// Dust catcher: a drum with cones, on legs; its top is at 17.
pub fn catcher(k: &mut Kit) {
    steel(k, [0.36, 0.28, 0.23], 0.74);
    k.lathe(Vec3::ZERO, Vec3::Y, &[(0.0, 4.4), (0.5, 4.4), (0.5, 5.2), (3.2, 8.0), (3.2, 14.0), (1.0, 16.2), (1.0, 17.0), (0.0, 17.0)], 24);
    for y in [8.0f32, 11.0, 14.0] {
        k.lathe(Vec3::ZERO, Vec3::Y, &[(3.18, y - 0.12), (3.30, y - 0.1), (3.30, y + 0.1), (3.18, y + 0.12)], 24);
    }
    for p in ring(3.4, 6, 0.0) {
        steel(k, RUST, 0.66);
        k.girder(p, p + Vec3::Y * 10.0, 0.26, 0.28);
        k.bar(p + Vec3::Y * 9.0, p * 0.9 + Vec3::Y * 9.0, 0.2, 0.3);
        k.paint(Mat::Concrete, CEMENT);
        k.cube(p, v3(0.9, 0.7, 0.9), 0.04);
    }
}

/// Stove for the blast: 21 m, with a dome.
pub fn stove(k: &mut Kit, seed: i32) {
    k.paint(Mat::Concrete, tone(CEMENT, 0.85));
    k.cone(v3(0.0, -0.6, 0.0), v3(0.0, 0.6, 0.0), 3.7, 3.6, 20, true);
    steel(k, tone([0.40, 0.30, 0.25], 0.9 + 0.2 * dice(seed, 1)), 0.68 + 0.12 * dice(seed, 2));
    k.lathe(Vec3::ZERO, Vec3::Y, &[(3.1, 0.6), (3.1, 17.6), (2.95, 18.8), (2.45, 19.9), (1.6, 20.7), (0.7, 21.1), (0.0, 21.15)], 28);
    steel(k, tone(RUST, 0.85), 0.75);
    for i in 0..9 {
        let y = 1.4 + 1.95 * i as f32;
        k.lathe(Vec3::ZERO, Vec3::Y, &[(3.08, y - 0.1), (3.17, y - 0.09), (3.17, y + 0.09), (3.08, y + 0.1)], 28);
    }
    gallery(k, 17.4, 3.05, 4.1, 12);
    k.ladder(v3(0.0, 0.6, 3.3), 16.8);
}

/// Chimney of brick, hollow, with iron bands and a head.
pub fn chimney(k: &mut Kit, h: f32, r: f32, seed: i32) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    k.paint(Mat::Brick, tone(BRICK, 0.9 + 0.2 * dice(seed, 1)));
    let t = r * 0.62;
    let n = 24;
    k.lathe(Vec3::ZERO, Vec3::Y, &[(0.0, -0.6), (r * 1.55, -0.6), (r * 1.55, 3.6), (r * 1.40, 4.0)], n);
    let parts = (h / 4.0) as usize;
    let at = |i: usize| (r * 1.40).min(r + (t - r) * i as f32 / parts as f32 + if i == 0 { r * 0.4 } else { 0.0 });
    let mut shape: Vec<(f32, f32)> = (0..=parts).map(|i| (at(i), 4.0 + (h - 6.2) * i as f32 / parts as f32)).collect();
    shape.extend([(t + 0.28, h - 1.5), (t + 0.28, h - 0.5), (t + 0.12, h), (t - 0.35, h), (t - 0.35, h - 5.0), (0.0, h - 5.0)]);
    k.lathe(Vec3::ZERO, Vec3::Y, &shape, n);
    steel(k, DARK, 0.7);
    for i in 1..parts {
        let (y, q) = (4.0 + (h - 6.2) * i as f32 / parts as f32, at(i));
        k.lathe(Vec3::ZERO, Vec3::Y, &[(q - 0.02, y - 0.06), (q + 0.04, y - 0.05), (q + 0.04, y + 0.05), (q - 0.02, y + 0.06)], n);
    }
    k.weather(from, Mat::Brick, foot, foot + h);
}

/// The old furnace: a tower of field stone with vaults on all sides, one
/// flies through below its shaft. 11 m square, as high as the terrace.
pub fn old_furnace(k: &mut Kit) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    let g = [gap(5.5, 5.6, 0.0, 5.2, 2.0)];
    k.paint(Mat::Stone, [0.60, 0.56, 0.50]);
    super::house::walls(k, 5.5, 5.5, 2.0, [&g, &g, &g, &g], 0.0, -0.6, &|_, _| 7.9, Some([0.58, 0.55, 0.50]));
    // iron ties, the vault inside, coping and the mouth
    k.paint(Mat::Stone, [0.42, 0.39, 0.36]);
    k.block(v3(-3.6, 6.1, -3.6), v3(3.6, 7.8, 3.6), 0.0);
    k.paint(Mat::Concrete, tone(CEMENT, 0.9));
    k.block(v3(-5.75, 7.85, -5.75), v3(5.75, 8.25, 5.75), 0.05);
    k.paint(Mat::Brick, tone(BRICK, 0.8));
    k.within(Affine3A::from_rotation_y(0.07), |k| k.lathe(Vec3::ZERO, Vec3::Y, &[(0.0, 8.2), (2.0, 8.2), (2.0, 9.7), (1.45, 9.7), (1.45, 8.5), (0.0, 8.5)], 20));
    steel(k, DARK, 0.75);
    for y in [5.9f32, 7.1] {
        for s in [-1.0f32, 1.0] {
            k.fine(1, |k| {
                k.block(v3(-5.6, y, s * 5.55 - 0.05), v3(5.6, y + 0.14, s * 5.55 + 0.05), 0.0);
                k.block(v3(s * 5.55 - 0.05, y + 0.2, -5.6), v3(s * 5.55 + 0.05, y + 0.34, 5.6), 0.0);
            });
        }
    }
    k.weather(from, Mat::Stone, foot, foot + 8.0);
}

/// Bridge of lattice from a to b (the floor), `w` wide; the sides are trusses.
pub fn lattice(k: &mut Kit, a: Vec3, b: Vec3, w: f32, high: f32) {
    let l = a.distance(b);
    let n = (l / 2.4).round().max(2.0) as usize;
    let side = (b - a).cross(Vec3::Y).normalize() * (w * 0.5);
    steel(k, RUST, 0.64);
    for s in [-1.0f32, 1.0] {
        let o = side * s;
        k.bar(a + o, b + o, 0.16, 0.26);
        k.bar(a + o + Vec3::Y * high, b + o + Vec3::Y * high, 0.14, 0.18);
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32) + o;
            k.bar(p, p + Vec3::Y * high, 0.10, 0.10);
            if i < n {
                let q = a.lerp(b, (i + 1) as f32 / n as f32) + o;
                let (p, q) = if i % 2 == 0 { (p, q + Vec3::Y * high) } else { (p + Vec3::Y * high, q) };
                k.bar(p, q, 0.075, 0.075);
            }
        }
    }
    for i in 0..=n {
        let p = a.lerp(b, i as f32 / n as f32) - Vec3::Y * 0.05;
        k.bar(p - side, p + side, 0.12, 0.18);
    }
    // planks, some are gone
    let m = (l / 0.6) as i32;
    for i in 0..m {
        if dice(i, (l * 10.0) as i32) < 0.14 {
            continue;
        }
        let p = a.lerp(b, (i as f32 + 0.5) / m as f32) + Vec3::Y * 0.09;
        k.paint(Mat::Plank, tone([0.42, 0.37, 0.32], 0.8 + 0.4 * dice(i, 77)));
        k.bar(p - side * 0.9, p + side * 0.9, 0.5, 0.06);
    }
}

/// A tower of four posts from the ground (y of each foot) up to `top`.
pub fn trestle(k: &mut Kit, c: Vec3, along: Vec3, (w, d): (f32, f32), foot: &dyn Fn(Vec3) -> f32, top: f32) {
    let u = v3(along.x, 0.0, along.z).normalize();
    let s = u.cross(Vec3::Y);
    let feet: Vec<Vec3> = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().map(|(a, b)| { let p = c + u * (*a * d * 0.5) + s * (*b * w * 0.5); v3(p.x, foot(p), p.z) }).collect();
    let up = |i: usize, y: f32| v3(feet[i].x, y, feet[i].z);
    for i in 0..4 {
        k.paint(Mat::Concrete, CEMENT);
        k.cube(feet[i] - Vec3::Y * 0.1, v3(0.9, 0.7, 0.9), 0.04);
        steel(k, RUST, 0.64);
        k.girder(feet[i] + Vec3::Y * 0.2, up(i, top), 0.22, 0.24);
        let y0 = feet[i].y.max(feet[(i + 1) % 4].y) + 0.5;
        let n = ((top - y0) / 4.0).round().max(1.0) as usize;
        for j in 0..n {
            let (a, b) = (y0 + (top - 0.1 - y0) * j as f32 / n as f32, y0 + (top - 0.1 - y0) * (j + 1) as f32 / n as f32);
            // (below, one side stays open to fly through)
            if j > 0 || i % 2 == 1 {
                k.bar(up(i, a), up((i + 1) % 4, b), 0.08, 0.08);
            }
            k.bar(up(i, b), up((i + 1) % 4, b), 0.12, 0.14);
        }
    }
}

/// Large pipe for gas along `line`, on frames of steel; rings where its
/// lengths are riveted together.
pub fn main_pipe(k: &mut Kit, line: &[Vec3], r: f32) {
    steel(k, [0.40, 0.31, 0.25], 0.70);
    k.pipe(line, r, 18);
    steel(k, tone(RUST, 0.85), 0.74);
    for w in line.windows(2) {
        let l = w[0].distance(w[1]);
        let d = (w[1] - w[0]) / l;
        for i in 1..(l / 3.2) as i32 {
            let p = w[0] + d * (3.2 * i as f32);
            k.lathe(p, d, &[(r - 0.02, -0.07), (r + 0.07, -0.06), (r + 0.07, 0.06), (r - 0.02, 0.07)], 18);
        }
    }
}

/// Frame that carries it at `p`, across `d`.
pub fn stand(k: &mut Kit, p: Vec3, d: Vec3, ground: f32, r: f32) {
    let s = v3(d.x, 0.0, d.z).normalize().cross(Vec3::Y);
    let y = p.y - r - 0.16;
    for e in [-1.0f32, 1.0] {
        let foot = v3(p.x, ground, p.z) + s * e * (r + 1.5);
        k.paint(Mat::Concrete, CEMENT);
        k.cube(foot - Vec3::Y * 0.1, v3(0.8, 0.7, 0.8), 0.04);
        steel(k, RUST, 0.64);
        k.girder(foot + Vec3::Y * 0.2, v3(p.x, y, p.z) + s * e * (r + 0.3), 0.20, 0.22);
    }
    k.bar(v3(p.x, y, p.z) - s * (r + 0.7), v3(p.x, y, p.z) + s * (r + 0.7), 0.24, 0.3);
}

/// Bins for ore and coke: `n` of 6 m along x, over a passage of 4.6 m.
pub fn bins(k: &mut Kit, n: usize) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    let a = n as f32 * 3.0;
    let grey = tone(CEMENT, 1.05);
    for i in 0..=n {
        let x = -a + 6.0 * i as f32;
        for z in [-4.0f32, 4.0] {
            k.paint(Mat::Concrete, grey);
            k.block(v3(x - 0.4, -0.6, z - 0.4), v3(x + 0.4, 5.6, z + 0.4), 0.04);
        }
        k.paint(Mat::Concrete, tone(grey, 0.95));
        k.block(v3(x - 0.25, 5.55, -4.3), v3(x + 0.25, 10.0, 4.3), 0.03);
    }
    for z in [-4.15f32, 4.15] {
        k.paint(Mat::Concrete, tone(grey, 0.98));
        k.block(v3(-a - 0.35, 5.5, z - 0.17), v3(a + 0.35, 10.15, z + 0.17), 0.03);
    }
    for i in 0..n {
        // floors that slope to a chute
        let x = -a + 6.0 * i as f32 + 3.0;
        k.paint(Mat::Concrete, tone(grey, 0.88));
        for s in [-1.0f32, 1.0] {
            let p = [v3(x - 2.74, 7.8, s * 3.97), v3(x + 2.74, 7.8, s * 3.97), v3(x + 2.74, 5.7, s * 0.5), v3(x - 2.74, 5.7, s * 0.5)];
            let p = if s > 0.0 { p } else { [p[1], p[0], p[3], p[2]] };
            plate(k, p, 0.2, (Mat::Concrete, tone(grey, 0.8)));
        }
        steel(k, DARK, 0.72);
        k.block(v3(x - 0.9, 4.95, -0.55), v3(x + 0.9, 5.75, 0.55), 0.03);
    }
    k.weather(from, Mat::Concrete, foot, foot + 10.0);
}

/// Water tower: a riveted tank on a brick shaft with arches.
pub fn water_tower(k: &mut Kit) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    let r = 4.0f32;
    let gaps: Vec<Gap> = (0..6).map(|i| gap((i as f32 + 0.5) * TAU * r / 6.0, 1.9, 0.0, 9.0, 0.95)).collect();
    k.paint(Mat::Brick, tone(BRICK, 0.95));
    let w = Wall { len: TAU * r, thick: 0.6, gaps: &gaps, broken: 0.0, round: r };
    wall(k, w, &|_| -0.5, &|_| 13.0);
    super::house::dress(k, w, tone(BRICK, 0.75));
    k.weather(from, Mat::Brick, foot, foot + 13.0);
    k.paint(Mat::Concrete, CEMENT);
    k.lathe(Vec3::ZERO, Vec3::Y, &[(0.0, 12.95), (4.2, 12.95), (4.9, 13.4), (4.9, 13.7), (0.0, 13.7)], 28);
    steel(k, [0.38, 0.30, 0.25], 0.72);
    k.lathe(Vec3::ZERO, Vec3::Y, &[(0.0, 13.6), (4.6, 13.6), (4.6, 18.6), (4.75, 18.65), (4.75, 18.8), (0.0, 20.6)], 28);
    for y in [15.3f32, 16.9] {
        k.lathe(Vec3::ZERO, Vec3::Y, &[(4.58, y - 0.08), (4.66, y - 0.07), (4.66, y + 0.07), (4.58, y + 0.08)], 28);
    }
}

/// House of field stone, two floors, its roof and half of its upper
/// walls fell in. `a` and `b`: half its width and depth.
pub fn ruin(k: &mut Kit, a: f32, b: f32, seed: i32) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    let col = [[0.66, 0.61, 0.52], [0.62, 0.54, 0.46], [0.60, 0.59, 0.55]][seed as usize % 3];
    let row = |l: f32, door: bool| -> Vec<Gap> {
        let n = (l / 2.9).round() as usize;
        (0..n).flat_map(|i| {
            let m = l * (i as f32 + 0.5) / n as f32;
            [if door && i == n / 2 { gap(m, 1.5, 0.0, 2.5, 0.0) } else { gap(m, 1.15, 0.95, 1.65, 0.0) }, gap(m, 1.15, 4.35, 1.65, 0.0)]
        }).collect()
    };
    let (g, s) = (row(2.0 * a, true), row(2.0 * b, false));
    let top = |i: usize, x: f32| 2.9 + 4.6 * smooth(0.18, 0.62, super::house::decay(x + 17.0 * i as f32, seed as f32 * 3.0 + i as f32));
    k.paint(Mat::Stone, col);
    super::house::walls(k, a, b, 0.5, [&g, &s, &g, &s], 0.38, -0.5, &top, Some(tone(CEMENT, 1.08)));
    // what is left of the upper floor: beams, boards
    for i in 1..(2.0 * b / 1.1) as i32 {
        let q = |c: i32| dice(seed * 61 + i, c);
        let z = -b + 1.1 * i as f32;
        k.paint(Mat::Plank, tone([0.40, 0.33, 0.27], 0.7 + 0.5 * q(1)));
        if q(2) < 0.35 {
            // it broke, one end lies below
            let s = if q(3) < 0.5 { 1.0 } else { -1.0 };
            k.bar(v3(s * (a - 0.45), 3.55, z), v3(s * (a * 0.1 - 0.4), 0.05, z + 0.5 * (q(4) - 0.5)), 0.16, 0.22);
        } else {
            k.bar(v3(-a + 0.45, 3.55, z), v3(a - 0.45, 3.55, z), 0.16, 0.22);
        }
    }
    k.weather(from, Mat::Stone, foot, foot + 7.0);
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What fell down: bricks in a heap, beams and a sheet across it.
pub fn debris(k: &mut Kit, r: f32, seed: i32) {
    let d = |c: i32| dice(seed * 131, c);
    let n = 12;
    let h = r * (0.26 + 0.12 * d(1));
    k.paint(Mat::Brick, tone(BRICK, 0.72));
    // a low heap, its rim in the ground
    let rim: Vec<Vec3> = (0..n).map(|i| { let (s, c) = (i as f32 / n as f32 * TAU).sin_cos(); let q = r * (0.82 + 0.36 * dice(seed * 17 + i, 2)); v3(c * q, -0.22, s * q) }).collect();
    let mid: Vec<Vec3> = rim.iter().enumerate().map(|(i, p)| v3(p.x * 0.52, h * (0.62 + 0.3 * dice(seed * 19 + i as i32, 3)), p.z * 0.52)).collect();
    for i in 0..n as usize {
        let j = (i + 1) % n as usize;
        k.quad([rim[j], rim[i], mid[i], mid[j]]);
        let t = v3(0.0, h, 0.0);
        k.quad([mid[j], mid[i], t, t]);
    }
    // single bricks and lumps of wall on it
    for i in 0..(r * 16.0) as i32 {
        let q = |c: i32| dice(seed * 211 + i, c);
        let (s, c) = (q(1) * TAU).sin_cos();
        let l = r * 1.25 * q(2).sqrt();
        let y = if l < r * 0.5 { h * 0.86 } else { (h * 0.80 * (1.0 - (l - r * 0.5) / (r * 0.62))).max(0.0) };
        let big = if q(3) < 0.10 { 2.6 } else { 1.0 };
        let turn = Affine3A::from_rotation_translation(Quat::from_euler(macroquad::math::EulerRot::YXZ, q(4) * TAU, (q(5) - 0.5) * 0.9, (q(6) - 0.5) * 0.9), v3(c * l, y + 0.02, s * l));
        k.paint(Mat::Brick, tone(BRICK, 0.7 + 0.5 * q(7)));
        k.within(turn, |k| k.fine(if big > 1.0 { 1 } else { 2 }, |k| k.cube(Vec3::ZERO, v3(0.24, 0.10, 0.12) * big, 0.012)));
    }
    for i in 0..2 + (d(4) * 2.9) as i32 {
        let q = |c: i32| dice(seed * 311 + i, c);
        let (s, c) = (q(1) * TAU).sin_cos();
        let l = r * (0.9 + 0.7 * q(2));
        steel(k, RUST, 0.72);
        k.bar(v3(-c * l * 0.7, 0.04, -s * l * 0.7), v3(c * l * 0.75, h * (0.9 + 0.9 * q(3)), s * l * 0.75), 0.11, 0.16);
    }
}

/// Scrap that nobody fetched: 0 billets and rails, 1 a gear wheel and
/// plates, 2 lengths of pipe, 3 a pot for slag on its carriage.
pub fn scrap(k: &mut Kit, what: usize, seed: i32) {
    let d = |c: i32| dice(seed * 57, c);
    match what {
        0 => {
            for i in 0..11 {
                let q = |c: i32| dice(seed * 91 + i, c);
                let (row, x) = (if i < 6 { 0 } else if i < 10 { 1 } else { 2 }, i as f32);
                let x = if i < 6 { x } else if i < 10 { x - 5.5 } else { x - 8.4 } * 0.36 - 0.9;
                let y = 0.10 + 0.205 * row as f32;
                let (a, l) = (0.10 * (q(1) - 0.5), 2.2 + 1.3 * q(2));
                steel(k, tone(RUST, 0.8 + 0.4 * q(3)), 0.78);
                k.bar(v3(x - a * l, y, -l), v3(x + a * l, y + 0.002 * i as f32, l * 0.9), 0.20, 0.20);
            }
        }
        1 => {
            steel(k, tone(RUST, 0.9), 0.75);
            // it leans on a block
            k.block(v3(-0.5, -0.1, -0.5), v3(0.5, 0.9, 0.4), 0.05);
            let f = Affine3A::from_translation(v3(0.0, 1.12, 0.78)) * Affine3A::from_rotation_x(-0.28);
            k.within(f, |k| {
                k.lathe(v3(0.0, 0.0, -0.12), Vec3::Z, &[(1.0, 0.0), (1.22, 0.0), (1.22, 0.24), (1.0, 0.24), (1.0, 0.0)], 28);
                k.lathe(v3(0.0, 0.0, -0.15), Vec3::Z, &[(0.0, 0.0), (0.24, 0.0), (0.24, 0.30), (0.0, 0.30)], 14);
                for i in 0..6 {
                    let (s, c) = (i as f32 * TAU / 6.0).sin_cos();
                    k.bar(v3(c * 0.2, s * 0.2, 0.0), v3(c * 1.03, s * 1.03, 0.0), 0.14, 0.12);
                }
                k.fine(1, |k| for i in 0..32 {
                    let (s, c) = (i as f32 * TAU / 32.0).sin_cos();
                    k.bar(v3(c * 1.2, s * 1.2, 0.0), v3(c * 1.31, s * 1.31, 0.0), 0.11, 0.21);
                });
            });
            for i in 0..3 {
                let q = |c: i32| dice(seed * 17 + i, c);
                steel(k, tone(RUST, 0.8 + 0.4 * q(1)), 0.8);
                let turn = Affine3A::from_rotation_translation(Quat::from_rotation_y(q(2) * 3.0) * Quat::from_rotation_x(0.10 * (q(3) - 0.5)), v3(1.9 + 0.5 * q(4), 0.06 + 0.07 * i as f32, 0.8 * (q(5) - 0.5)));
                k.within(turn, |k| k.block(v3(-0.9, -0.015, -0.6), v3(0.9, 0.015, 0.6), 0.004));
            }
        }
        2 => {
            for i in 0..5 {
                let q = |c: i32| dice(seed * 23 + i, c);
                let r = 0.16 + 0.14 * q(1);
                let (s, c) = (0.5 * (q(2) - 0.5) + if i == 4 { 1.2 } else { 0.0 }).sin_cos();
                let l = 0.9 + 1.1 * q(3);
                let m = v3(i as f32 * 0.72 - 1.5, r * 0.9 + if i == 4 { 0.42 } else { 0.0 }, 0.6 * (q(4) - 0.5));
                steel(k, tone([0.40, 0.31, 0.25], 0.8 + 0.4 * q(5)), 0.72);
                // (hollow)
                let o = v3(s, 0.0, c);
                k.lathe(m - o * l, o, &[(r, 0.0), (r, 2.0 * l), (r - 0.03, 2.0 * l), (r - 0.03, 0.0), (r, 0.0)], 14);
            }
        }
        _ => {
            steel(k, RUST, 0.7);
            for s in [-1.0f32, 1.0] {
                k.girder(v3(-1.7, 0.75, s * 0.9), v3(1.7, 0.75, s * 0.9), 0.16, 0.26);
                k.block(v3(-0.3, 0.86, s * 1.42 - 0.12), v3(0.3, 1.75, s * 1.42 + 0.12), 0.03);
                k.block(v3(-0.32, 0.62, (s * 0.9).min(s * 1.54)), v3(0.32, 0.88, (s * 0.9).max(s * 1.54)), 0.03);
                for x in [-1.1f32, 1.1] {
                    k.lathe(v3(x, 0.40, s * 0.72), Vec3::Z * s, &[(0.0, 0.0), (0.45, 0.0), (0.45, 0.03), (0.40, 0.04), (0.40, 0.12), (0.0, 0.12)], 18);
                }
                k.bar(v3(s * 1.7, 0.75, -0.98), v3(s * 1.7, 0.75, 0.98), 0.16, 0.24);
                k.tube(v3(0.0, 1.62, s * 1.1), v3(0.0, 1.62, s * 1.64), 0.12, 10);
            }
            for x in [-1.1f32, 1.1] {
                k.tube(v3(x, 0.40, -0.74), v3(x, 0.40, 0.74), 0.07, 8);
            }
            steel(k, [0.33, 0.27, 0.24], 0.7 + 0.1 * d(1));
            k.lathe(v3(0.0, 0.66, 0.0), Vec3::Y, &[(0.0, 0.0), (0.45, 0.04), (0.75, 0.25), (1.02, 0.9), (1.16, 1.55), (1.26, 1.56), (1.26, 1.68), (1.08, 1.68), (0.95, 1.05), (0.0, 0.95)], 26);
        }
    }
}

/// Wall that holds a terrace: along x, looks to z, with pillars; `top` gives
/// its height.
pub fn bank(k: &mut Kit, len: f32, top: &dyn Fn(f32) -> f32, deep: f32) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    k.paint(Mat::Stone, [0.60, 0.56, 0.50]);
    wall(k, Wall { len, thick: deep, gaps: &[], broken: 0.0, round: 0.0 }, &|_| -0.5, &|x| top(x) - 0.02);
    let n = (len / 7.0).round() as usize;
    for i in 1..n {
        let x = len * i as f32 / n as f32;
        let h = top(x) - 0.9;
        if h < 1.2 {
            continue;
        }
        k.paint(Mat::Stone, [0.56, 0.52, 0.47]);
        along(k, &[(-0.1, -0.5), (1.3, -0.5), (0.35, h), (-0.1, h)], x - 0.6, x + 0.6);
    }
    // coping of cut stone, a piece is missing here and there
    let m = (len / 1.5) as usize;
    for i in 0..m {
        let (a, b) = (len * i as f32 / m as f32, len * (i + 1) as f32 / m as f32);
        let y = top((a + b) * 0.5);
        if dice(i as i32, 171) < 0.1 || (top(a) - top(b)).abs() > 0.12 {
            continue;
        }
        k.paint(Mat::Concrete, tone(CEMENT, 0.9 + 0.2 * dice(i as i32, 172)));
        k.block(v3(a + 0.01, y - 0.04, -deep - 0.05), v3(b - 0.01, y + 0.2, 0.12), 0.03);
    }
    k.weather(from, Mat::Stone, foot, foot + 9.0);
}
