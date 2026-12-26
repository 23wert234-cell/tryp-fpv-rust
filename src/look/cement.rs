//! What a cement works is built of: a preheater tower with its cyclones, a
//! kiln on piers, storeys of steel and concrete, sheds of sheet steel, silos
//! one drives below, filters, ducts and a stack. Each in the present frame of
//! the `Kit`, its floor at 0; in use, and pale with dust.
use super::house::{gap, plate, wall, Gap, Wall};
use super::iron::tone;
use super::kit::*;
use super::parts::dice;
use super::*;
#[cfg(target_arch = "wasm32")]
use crate::platform::std;
use macroquad::math::Affine3A;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const CEMENT: [f32; 3] = [0.575, 0.565, 0.54];
pub const FRAME: [f32; 3] = [0.40, 0.43, 0.41];
const DARK: [f32; 3] = [0.24, 0.24, 0.235];
/// Insulated vessels and ducts lie in thin sheet that lost its shine.
const CLAD: [f32; 3] = [0.56, 0.555, 0.53];
const SHELL: [f32; 3] = [0.35, 0.315, 0.285];

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn steel(k: &mut Kit, col: [f32; 3], wear: f32) {
    k.paint(Mat::Metal, col);
    k.wear = wear;
}

fn footing(k: &mut Kit, p: Vec3, s: f32) {
    k.paint(Mat::Concrete, CEMENT);
    k.block(v3(p.x - s, -0.5, p.z - s), v3(p.x + s, 0.22, p.z + s), 0.03);
}

/// Duct along `line`, with the flanges of its lengths.
pub fn duct(k: &mut Kit, line: &[Vec3], r: f32, col: [f32; 3]) {
    steel(k, col, 0.42);
    k.pipe(line, r, 18);
    steel(k, tone(col, 0.82), 0.5);
    for w in line.windows(2) {
        let l = w[0].distance(w[1]);
        let d = (w[1] - w[0]) / l;
        let n = (l / 3.0).round() as i32;
        for i in 1..n {
            k.lathe(w[0] + d * (l * i as f32 / n as f32), d, &[(r - 0.02, -0.05), (r + 0.07, -0.045), (r + 0.07, 0.045), (r - 0.02, 0.05)], 18);
        }
    }
}

// ---- storeys ----

/// A building of storeys: posts, floors, and sheets on some of them.
pub struct Storeys<'a> {
    pub a: f32,
    pub b: f32,
    /// spaces between posts along x and z
    pub n: (usize, usize),
    /// height of each floor, the last one is the roof
    pub floors: &'a [f32],
    /// the storeys clad with sheets (0: on the ground)
    pub clad: &'a [usize],
    pub col: [f32; 3],
    /// posts up to the first floor are concrete
    pub heavy: bool,
    /// openings in the sheets: side (0: z, 1: x, 2: -z, 3: -x), middle, half width
    pub holes: &'a [(usize, f32, f32)],
    pub seed: i32,
}

pub fn storeys(k: &mut Kit, s: &Storeys) {
    let (a, b) = (s.a, s.b);
    let top = *s.floors.last().unwrap();
    let xs: Vec<f32> = (0..=s.n.0).map(|i| -a + 2.0 * a * i as f32 / s.n.0 as f32).collect();
    let zs: Vec<f32> = (0..=s.n.1).map(|i| -b + 2.0 * b * i as f32 / s.n.1 as f32).collect();
    let edge = |i: usize, j: usize| i == 0 || j == 0 || i == s.n.0 || j == s.n.1;
    for (i, x) in xs.iter().enumerate() {
        for (j, z) in zs.iter().enumerate().filter(|z| edge(i, z.0)) {
            let mut y = 0.0;
            if s.heavy {
                k.paint(Mat::Concrete, tone(CEMENT, 0.94 + 0.1 * dice(s.seed + i as i32, j as i32)));
                k.block(v3(x - 0.5, -0.6, z - 0.5), v3(x + 0.5, s.floors[0] - 0.72, z + 0.5), 0.05);
                y = s.floors[0] - 0.75;
            } else {
                footing(k, v3(*x, 0.0, *z), 0.55);
            }
            steel(k, FRAME, 0.45);
            k.girder(v3(*x, y + 0.02, *z), v3(*x, top - 0.1, *z), 0.36, 0.38);
        }
    }
    for (f, y) in s.floors.iter().enumerate() {
        let last = f + 1 == s.floors.len();
        // beams from post to post, a slab on them
        if f == 0 && s.heavy {
            k.paint(Mat::Concrete, tone(CEMENT, 0.97));
            for z in &zs {
                k.block(v3(-a - 0.42, y - 0.95, z - 0.36), v3(a + 0.42, y - 0.26, z + 0.36), 0.04);
            }
            for x in &xs {
                k.block(v3(x - 0.34, y - 0.94, -b + 0.36), v3(x + 0.34, y - 0.27, b - 0.36), 0.04);
            }
        } else {
            steel(k, FRAME, 0.48);
            for z in &zs {
                k.girder(v3(-a, y - 0.50, *z), v3(a, y - 0.50, *z), 0.26, 0.46);
            }
            for x in &xs {
                k.girder(v3(*x, y - 0.51, -b), v3(*x, y - 0.51, b), 0.25, 0.44);
            }
            let m = (a / 1.6) as i32;
            for i in 1..2 * m {
                let x = -a + a * i as f32 / m as f32;
                if xs.iter().all(|o| (o - x).abs() > 0.4) {
                    k.fine(1, |k| k.bar(v3(x, y - 0.38, -b + 0.13), v3(x, y - 0.38, b - 0.13), 0.12, 0.22));
                }
            }
        }
        k.paint(Mat::Concrete, tone(CEMENT, if last { 1.04 } else { 0.92 }));
        k.block(v3(-a - 0.62, y - 0.27, -b - 0.62), v3(a + 0.62, *y, b + 0.62), 0.02);
        let open = |f: usize| !s.clad.contains(&f);
        if last || open(f + 1) {
            let (p, q) = (a + 0.5, b + 0.5);
            k.rail(&[v3(-p, *y, -q), v3(p, *y, -q), v3(p, *y, q), v3(-p, *y, q), v3(-p, *y, -q)]);
        }
        // braces of open storeys, one space of each side
        let from = if f == 0 { 0.2 } else { s.floors[f - 1] };
        if open(f) && f > 0 {
            steel(k, FRAME, 0.5);
            for z in [-b, b] {
                let i = (f + (z > 0.0) as usize) % s.n.0;
                let (p, q) = (v3(xs[i], from + 0.1, z), v3(xs[i + 1], y - 0.8, z));
                k.bar(p, q, 0.13, 0.13);
                k.bar(v3(p.x, q.y, z + 0.14 * z.signum()), v3(q.x, p.y, z + 0.14 * z.signum()), 0.13, 0.13);
            }
        }
        if !open(f) {
            for side in 0..4usize {
                let (l, d) = if side % 2 == 0 { (a, b) } else { (b, a) };
                let turn = Affine3A::from_rotation_y(FRAC_PI_2 * side as f32) * Affine3A::from_translation(v3(0.0, 0.0, d + 0.66));
                let hole = s.holes.iter().find(|h| h.0 == side).map(|h| (h.1, h.2));
                k.within(turn, |k| skin(k, l + if side % 2 == 0 { 0.66 } else { 0.60 }, if f == 0 { 0.1 } else { from - 0.3 }, y - 0.02 + if last { 0.55 } else { -0.28 }, s.col, s.seed * 31 + side as i32 + 7 * f as i32, f > 0, hole));
            }
        }
    }
}

/// Sheets on a wall that looks to z, from y0 to y1, `l` to both sides, with a
/// band of windows.
fn skin(k: &mut Kit, l: f32, y0: f32, y1: f32, col: [f32; 3], seed: i32, light: bool, hole: Option<(f32, f32)>) {
    let n = (2.0 * l / 2.1).round().max(2.0) as usize;
    let w = 2.0 * l / n as f32;
    let (p, q) = (mix(y0, y1, 0.52), (mix(y0, y1, 0.52) + 1.5).min(y1 - 0.5));
    for i in 0..n {
        let (x0, x1) = (-l + w * i as f32, -l + w * (i + 1) as f32);
        if hole.is_some_and(|h| x1 > h.0 - h.1 + 0.05 && x0 < h.0 + h.1 - 0.05) {
            continue;
        }
        let glass = light && i > 0 && i + 1 < n && (i / 3) % 2 == 0;
        let up = 0.012 * (i % 2) as f32;
        let t = 0.88 + 0.16 * dice(seed, i as i32);
        let sheet = |k: &mut Kit, a: f32, b: f32| {
            k.paint(Mat::Sheet, tone(col, t));
            plate(k, [v3(x0, a, up), v3(x1, a, up), v3(x1, b, up), v3(x0, b, up)], 0.05, (Mat::Sheet, tone(col, 0.8)));
        };
        if glass {
            sheet(k, y0, p);
            sheet(k, q, y1);
            k.paint(Mat::Glass, [0.5, 0.45, 0.3 + 0.5 * dice(seed, 50 + i as i32)]);
            plate(k, [v3(x0, p + 0.04, -0.03), v3(x1, p + 0.04, -0.03), v3(x1, q - 0.04, -0.03), v3(x0, q - 0.04, -0.03)], 0.02, (Mat::Glass, [0.5, 0.45, 0.3]));
            steel(k, DARK, 0.4);
            k.block(v3(x0 - 0.03, p - 0.02, -0.02), v3(x1 + 0.03, p + 0.06, 0.08), 0.0);
            k.block(v3(x0 - 0.03, q - 0.06, -0.02), v3(x1 + 0.03, q + 0.02, 0.08), 0.0);
            for x in [x0, (x0 + x1) * 0.5] {
                k.block(v3(x - 0.03, p + 0.06, -0.015), v3(x + 0.03, q - 0.06, 0.05), 0.0);
            }
        } else {
            sheet(k, y0, y1);
        }
    }
    // flashing along the top and at the foot
    k.paint(Mat::Sheet, tone(col, 0.7));
    k.block(v3(-l, y1 - 0.02, -0.12), v3(l, y1 + 0.06, 0.06), 0.0);
}

/// Shaft of a bucket elevator, `h` high.
pub fn lift(k: &mut Kit, p: Vec3, h: f32, col: [f32; 3]) {
    k.within(Affine3A::from_translation(p), |k| {
        k.paint(Mat::Concrete, CEMENT);
        k.block(v3(-1.3, -0.5, -1.0), v3(1.3, 0.3, 1.0), 0.03);
        steel(k, col, 0.45);
        k.block(v3(-0.95, 0.25, -0.6), v3(0.95, h, 0.6), 0.02);
        steel(k, tone(col, 0.8), 0.5);
        for i in 1..(h / 2.4) as i32 {
            let y = 2.4 * i as f32;
            k.block(v3(-1.01, y - 0.05, -0.66), v3(1.01, y + 0.05, 0.66), 0.0);
        }
        // its head with the drive
        steel(k, tone(col, 0.92), 0.45);
        k.block(v3(-1.25, h - 0.05, -0.85), v3(1.25, h + 1.7, 0.85), 0.06);
        steel(k, [0.18, 0.30, 0.42], 0.3);
        k.tube(v3(0.2, h + 0.9, 0.85), v3(0.2, h + 0.9, 1.6), 0.28, 12);
    });
}

// ---- the kiln line ----

/// Floors of the preheater tower; the kiln comes in on the first one.
pub const FLOORS: [f32; 6] = [9.5, 19.0, 28.0, 37.0, 46.0, 55.0];
/// Half of it.
pub const TOWER: (f32, f32) = (9.0, 7.6);
/// Axis of the kiln where it enters.
pub const INLET: f32 = 13.0;

/// Preheater tower: hot gas climbs from cyclone to cyclone, meal falls down.
pub fn tower(k: &mut Kit) {
    let (a, b) = TOWER;
    let from = k.v.len();
    let foot = k.at.translation.y;
    storeys(k, &Storeys { a, b, n: (2, 1), floors: &FLOORS, clad: &[], col: CLAD, heavy: true, holes: &[], seed: 3 });
    let r = 2.55;
    let side = |i: usize| if i % 2 == 1 { -4.0f32 } else { 4.0 };
    // the kiln's back end, and the riser from it
    k.paint(Mat::Concrete, tone(CEMENT, 0.9));
    k.block(v3(5.2, FLOORS[0] - 0.02, -2.3), v3(a + 1.2, FLOORS[0] + 6.3, 2.3), 0.10);
    steel(k, CLAD, 0.5);
    k.lathe(v3(6.6, 0.0, 0.0), Vec3::Y, &[(0.0, FLOORS[0] + 6.2), (1.7, FLOORS[0] + 6.2), (1.3, FLOORS[0] + 7.4), (0.0, FLOORS[0] + 7.4)], 20);
    let mut at = v3(6.6, FLOORS[0] + 7.3, 0.0);
    for i in 1..5 {
        let (x, y) = (side(i), FLOORS[i]);
        // gas: up through the floor, then in from the side
        duct(k, &[at, v3(at.x, y + 6.15, 0.0), v3(x + (at.x - x).signum() * (r - 0.4), y + 6.15, 0.0)], 1.02, CLAD);
        // the cyclone, on its ring of beams
        steel(k, tone(CLAD, 0.94 + 0.10 * dice(i as i32, 5)), 0.36 + 0.1 * dice(i as i32, 6));
        k.lathe(v3(x, y, 0.0), Vec3::Y, &[(0.0, 0.75), (0.42, 0.75), (r, 4.3), (r, 7.35), (1.25, 7.75), (0.0, 7.75)], 28);
        steel(k, tone(CLAD, 0.75), 0.5);
        for h in [4.3f32, 5.8, 7.3] {
            k.lathe(v3(x, y + h, 0.0), Vec3::Y, &[(r - 0.02, -0.07), (r + 0.09, -0.06), (r + 0.09, 0.06), (r - 0.02, 0.07)], 28);
        }
        steel(k, FRAME, 0.45);
        for (u, w) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            k.girder(v3(x + u * 2.05, y, w * 2.05), v3(x + u * 2.05, y + 4.4, w * 2.05), 0.22, 0.22);
        }
        // meal falls into the duct one floor below
        let (low, x2) = if i == 1 { (FLOORS[0] + 5.6, 5.6) } else { (FLOORS[i - 1] + 7.0, x) };
        steel(k, tone(CLAD, 0.85), 0.5);
        if i == 1 {
            k.pipe(&[v3(x, y + 0.9, 0.0), v3(x, y - 1.6, 0.0), v3(x2, low, 0.0)], 0.32, 12);
        } else {
            k.tube(v3(x, y + 0.9, 0.0), v3(x, low, 0.0), 0.32, 12);
        }
        steel(k, [0.62, 0.42, 0.14], 0.4);
        k.block(v3(x - 0.5, y + 0.02, -0.5), v3(x + 0.5, y + 0.72, 0.5), 0.05);
        at = v3(x, y + 7.6, 0.0);
    }
    // out at the top and down the outside, to the filter
    let y = FLOORS[5] + 3.6;
    duct(k, &[at, v3(at.x, y, 0.0), v3(at.x, y, b + 3.0), v3(at.x, 14.0, b + 3.0), v3(at.x, 11.4, b + 5.6), v3(at.x, 11.4, b + 13.0)], 1.02, CLAD);
    steel(k, FRAME, 0.48);
    for f in &FLOORS[1..] {
        for x in [-1.35f32, 1.35] {
            k.bar(v3(at.x + x, f - 0.45, b), v3(at.x + x, f - 0.45, b + 4.3), 0.16, 0.24);
        }
        k.bar(v3(at.x - 1.5, f - 0.45, b + 4.3), v3(at.x + 1.5, f - 0.45, b + 4.3), 0.16, 0.24);
    }
    // stairs up the side, flight above flight
    let mut y0 = 0.0;
    for (i, f) in FLOORS.iter().enumerate() {
        let n = ((f - y0) / 3.2).round().max(2.0) as usize;
        let h = (f - y0) / n as f32;
        let (lo, hi) = (-6.2f32, -2.3f32);
        for j in 0..n {
            let (p, q) = (y0 + h * j as f32, y0 + h * (j + 1) as f32);
            let out = (i * 3 + j) % 2 == 0;
            let z = -b - 1.45 - if out { 0.0 } else { 1.25 };
            let (p0, p1) = if out { (lo, hi) } else { (hi, lo) };
            k.stairs(v3(p0, p, z), v3(p1, q, z), 1.0);
            let e = if p1 > p0 { (p1, p1 + 1.2) } else { (p1 - 1.2, p1) };
            k.deck(v3(e.0, q, -b - 3.25), v3(e.1, q, -b - 0.62));
        }
        y0 = *f;
    }
    footing(k, v3(-8.0, 0.0, -b - 3.3), 0.4);
    footing(k, v3(-0.7, 0.0, -b - 3.3), 0.4);
    steel(k, FRAME, 0.5);
    for x in [-8.0f32, -0.7] {
        k.girder(v3(x, 0.2, -b - 3.36), v3(x, FLOORS[5] - 0.1, -b - 3.36), 0.18, 0.18);
    }
    k.weather(from, Mat::Concrete, foot, foot + 10.0);
}

/// Radius of the kiln's shell.
pub const KILN: f32 = 2.1;
/// How much it falls on a metre.
pub const FALL: f32 = 0.035;

/// Rotary kiln: from the origin (its axis there `y` above the ground) along x
/// for `len` metres, on piers at `piers`.
pub fn kiln(k: &mut Kit, y: f32, len: f32, piers: &[f32]) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    let axis = v3(1.0, -FALL, 0.0).normalize();
    let a = v3(0.0, y, 0.0);
    steel(k, SHELL, 0.35);
    k.lathe(a, axis, &[(0.0, 0.0), (KILN, 0.0), (KILN, len), (0.0, len)], 36);
    // courses of the shell, welded, each burnt to its own colour
    let n = (len / 2.4) as i32;
    // (the shell below stops what flies)
    k.solid = false;
    for i in 0..n {
        let x = 2.4 * i as f32 + 0.6;
        steel(k, tone(SHELL, 0.80 + 0.36 * dice(i, 41)), 0.16 + 0.26 * dice(i, 42));
        k.lathe(a, axis, &[(KILN - 0.02, x), (KILN + 0.022, x + 0.02), (KILN + 0.022, x + 2.28), (KILN - 0.02, x + 2.3)], 36);
    }
    k.solid = true;
    for (i, p) in piers.iter().enumerate() {
        let c = y - FALL * p;
        steel(k, [0.42, 0.40, 0.385], 0.30);
        k.lathe(a, axis, &[(KILN - 0.03, p - 0.42), (2.62, p - 0.40), (2.62, p + 0.40), (KILN - 0.03, p + 0.42), (KILN - 0.03, p - 0.42)], 40);
        steel(k, tone(SHELL, 0.7), 0.5);
        for j in 0..12 {
            let (s, c2) = (TAU * j as f32 / 12.0).sin_cos();
            let q = a + axis * *p + v3(0.0, c2, s) * (KILN + 0.10);
            k.bar(q - axis * 0.75, q + axis * 0.75, 0.22, 0.16);
        }
        // it rests on two rollers
        let top = c - 4.15;
        for s in [-1.0f32, 1.0] {
            let (y, z) = (c - 3.24 * 0.866, s * 3.24 * 0.5);
            steel(k, [0.44, 0.43, 0.42], 0.25);
            k.tube(v3(p - 0.5, y, z), v3(p + 0.5, y, z), 0.60, 20);
            k.tube(v3(p - 1.05, y, z), v3(p + 1.05, y, z), 0.17, 12);
            steel(k, [0.20, 0.32, 0.36], 0.4);
            for e in [-0.86f32, 0.86] {
                k.block(v3(p + e - 0.2, top - 0.02, z - 0.42), v3(p + e + 0.2, y + 0.30, z + 0.42), 0.05);
            }
        }
        // the pier: two shafts, a beam on them
        k.paint(Mat::Concrete, tone(CEMENT, 0.96 + 0.06 * dice(i as i32, 9)));
        k.block(v3(p - 1.75, top - 1.5, -3.7), v3(p + 1.75, top, 3.7), 0.08);
        for s in [-1.0f32, 1.0] {
            k.block(v3(p - 1.3, -0.6, s * 2.45 - 0.85), v3(p + 1.3, top - 1.45, s * 2.45 + 0.85), 0.08);
        }
        k.block(v3(p - 2.0, -0.6, -3.9), v3(p + 2.0, 0.35, 3.9), 0.05);
        k.deck(v3(p - 1.9, top - 0.3, 3.7), v3(p + 1.9, top - 0.3, 4.9));
        k.rail(&[v3(p - 1.85, top - 0.3, 4.85), v3(p + 1.85, top - 0.3, 4.85)]);
        k.ladder(v3(*p, 0.35, 4.95), top - 0.65);
        if i == 1 {
            // the toothed ring that turns it, and the drive
            let g = p + 3.1;
            steel(k, [0.30, 0.27, 0.24], 0.35);
            k.lathe(a, axis, &[(KILN - 0.03, g - 0.24), (2.78, g - 0.22), (2.78, g + 0.22), (KILN - 0.03, g + 0.24), (KILN - 0.03, g - 0.24)], 48);
            for j in 0..48 {
                let (s, c2) = (TAU * j as f32 / 48.0).sin_cos();
                let q = a + axis * g + v3(0.0, c2, s) * 2.84;
                k.fine(1, |k| k.bar(q - axis * 0.2, q + axis * 0.2, 0.14, 0.14));
            }
            k.paint(Mat::Concrete, tone(CEMENT, 0.94));
            k.block(v3(g - 1.2, -0.6, -5.6), v3(g + 1.9, 6.2, -3.4), 0.06);
            let c = y - FALL * g;
            steel(k, [0.20, 0.32, 0.36], 0.4);
            k.block(v3(g - 0.5, 6.15, -4.6), v3(g + 0.5, c - 2.2, -3.5), 0.05);
            k.tube(v3(g + 0.5, 7.0, -4.1), v3(g + 1.7, 7.0, -4.1), 0.48, 16);
            k.rail(&[v3(g - 1.15, 6.2, -5.5), v3(g + 1.85, 6.2, -5.5)]);
        }
    }
    k.weather(from, Mat::Concrete, foot, foot + y - 4.0);
}

/// Bag filter on legs: hoppers below, ducts at its ends (y 11.4 and 9).
pub fn filter(k: &mut Kit) {
    let (a, b) = (9.0f32, 3.4f32);
    for x in [-a + 0.3, -a / 3.0, a / 3.0, a - 0.3] {
        for z in [-b + 0.2, b - 0.2] {
            footing(k, v3(x, 0.0, z), 0.42);
            steel(k, FRAME, 0.45);
            k.girder(v3(x, 0.2, z), v3(x, 8.0, z), 0.26, 0.28);
        }
        steel(k, FRAME, 0.45);
        k.bar(v3(x, 5.2, -b + 0.2), v3(x, 7.7, b - 0.2), 0.10, 0.10);
    }
    for z in [-b + 0.2, b - 0.2] {
        k.bar(v3(-a, 7.75, z), v3(a, 7.75, z), 0.24, 0.40);
    }
    steel(k, CLAD, 0.40);
    k.block(v3(-a, 7.9, -b), v3(a, 14.2, b), 0.04);
    // ribs of its walls
    steel(k, tone(CLAD, 0.86), 0.42);
    for i in 0..=14 {
        let x = -a + 0.08 + (2.0 * a - 0.16) * i as f32 / 14.0;
        for s in [-1.0f32, 1.0] {
            k.bar(v3(x, 7.95, s * (b + 0.05)), v3(x, 14.1, s * (b + 0.05)), 0.10, 0.14);
        }
    }
    for i in 0..4 {
        let x = -a + 2.25 + 4.5 * i as f32;
        steel(k, tone(CLAD, 0.92), 0.45);
        k.within(Affine3A::from_translation(v3(x, 0.0, 0.0)), |k| hopper(k, (2.15, 3.2, 7.92), (0.3, 0.3, 4.9)));
        steel(k, [0.62, 0.42, 0.14], 0.4);
        k.block(v3(x - 0.38, 4.45, -0.38), v3(x + 0.38, 4.95, 0.38), 0.02);
    }
    steel(k, tone(CLAD, 0.7), 0.5);
    k.tube(v3(-a, 4.15, 0.0), v3(a, 4.15, 0.0), 0.30, 14);
    // valves and pipes for air on top
    k.rail(&[v3(-a + 0.05, 14.2, -b + 0.05), v3(a - 0.05, 14.2, -b + 0.05), v3(a - 0.05, 14.2, b - 0.05), v3(-a + 0.05, 14.2, b - 0.05), v3(-a + 0.05, 14.2, -b + 0.05)]);
    steel(k, [0.22, 0.36, 0.46], 0.35);
    for i in 0..8 {
        let x = -a + 1.2 + 2.2 * i as f32;
        k.lathe(v3(x, 14.15, -1.2), Vec3::Y, &[(0.0, 0.0), (0.42, 0.0), (0.42, 0.7), (0.3, 0.9), (0.0, 0.95)], 14);
        k.lathe(v3(x, 14.15, 1.2), Vec3::Y, &[(0.0, 0.0), (0.42, 0.0), (0.42, 0.7), (0.3, 0.9), (0.0, 0.95)], 14);
    }
    k.ladder(v3(a - 1.0, 0.0, b + 0.18), 14.1);
}

/// Four-sided funnel: half sizes and height of its rim, and of its mouth.
fn hopper(k: &mut Kit, (a, b, y): (f32, f32, f32), (c, d, z): (f32, f32, f32)) {
    let up = [v3(-a, y, -b), v3(a, y, -b), v3(a, y, b), v3(-a, y, b)];
    let low = [v3(-c, z, -d), v3(c, z, -d), v3(c, z, d), v3(-c, z, d)];
    for i in 0..4 {
        let j = (i + 1) % 4;
        k.quad([low[j], low[i], up[i], up[j]]);
    }
    k.quad([low[0], low[1], low[2], low[3]]);
    k.quad([up[3], up[2], up[1], up[0]]);
}

/// Stack of concrete, hollow at its head, with two landings.
pub fn stack(k: &mut Kit, h: f32, r: f32) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    let n = 28;
    let t = r * 0.66;
    k.paint(Mat::Concrete, tone(CEMENT, 1.05));
    k.lathe(Vec3::ZERO, Vec3::Y, &[(0.0, -0.6), (r * 1.5, -0.6), (r * 1.5, 0.5), (r * 1.4, 0.6), (0.0, 0.6)], n);
    let m = (h / 5.0) as usize;
    let mut shape = vec![(0.0, 0.5)];
    shape.extend((0..=m).map(|i| (mix(r, t, i as f32 / m as f32), 0.5 + (h - 0.5) * i as f32 / m as f32)));
    shape.extend([(t - 0.24, h), (t - 0.24, h - 6.0), (0.0, h - 6.0)]);
    k.lathe(Vec3::ZERO, Vec3::Y, &shape, n);
    for y in [h * 0.52, h - 3.0] {
        let q = mix(r, t, y / h);
        steel(k, FRAME, 0.45);
        k.lathe(v3(0.0, y, 0.0), Vec3::Y, &[(q - 0.03, -0.12), (q + 1.0, -0.06), (q + 1.0, 0.0), (q - 0.03, 0.0)], n);
        let ring: Vec<Vec3> = (0..=16).map(|i| { let (s, c) = (TAU * i as f32 / 16.0).sin_cos(); v3(s * (q + 0.93), y, c * (q + 0.93)) }).collect();
        k.rail(&ring);
    }
    k.ladder(v3(0.0, 0.6, r + 0.12), h * 0.52 - 1.2);
    k.weather(from, Mat::Concrete, foot, foot + h);
}

// ---- silos ----

/// Silo of concrete, its bin from `low` up on a wall with two ways through
/// (along x), `low` 0: from the ground up.
pub fn silo(k: &mut Kit, r: f32, low: f32, h: f32, seed: i32) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    let col = tone(CEMENT, 0.98 + 0.10 * dice(seed, 1));
    if low > 0.0 {
        let q = TAU * r;
        let gaps: Vec<Gap> = vec![gap(q * 0.25, 5.4, 0.0, low - 1.0, 0.0), gap(q * 0.75, 5.4, 0.0, low - 1.0, 0.0), gap(q * 0.5, 1.2, 0.0, 2.3, 0.0)];
        k.paint(Mat::Concrete, col);
        wall(k, Wall { len: q, thick: 0.5, gaps: &gaps, broken: 0.0, round: r - 0.12 }, &|_| -0.5, &|_| low);
        // where it is loaded from: a spout above the lane
        steel(k, tone(CLAD, 0.9), 0.45);
        k.lathe(Vec3::ZERO, Vec3::Y, &[(0.0, low - 1.55), (0.32, low - 1.55), (0.42, low - 0.9), (1.3, low - 0.02), (0.0, low - 0.02)], 18);
        k.paint(Mat::Rubber, DARK);
        k.lathe(Vec3::ZERO, Vec3::Y, &[(0.0, low - 2.1), (0.24, low - 2.1), (0.27, low - 1.5), (0.0, low - 1.5)], 12);
    }
    let y0 = if low > 0.0 { low - 0.03 } else { -0.5 };
    k.paint(Mat::Concrete, col);
    // cast in lifts, a ring where each one began
    let m = ((h - y0) / 5.5).round() as usize;
    let mut shape = vec![(0.0, y0), (r, y0)];
    for i in 1..m {
        let y = mix(y0, h, i as f32 / m as f32);
        shape.extend([(r, y - 0.05), (r - 0.05, y - 0.02), (r - 0.05, y + 0.02), (r, y + 0.05)]);
    }
    shape.extend([(r, h - 0.9), (r + 0.18, h - 0.8), (r + 0.18, h), (0.0, h)]);
    k.lathe(Vec3::ZERO, Vec3::Y, &shape, 40);
    let ring: Vec<Vec3> = (0..=20).map(|i| { let (s, c) = (TAU * i as f32 / 20.0).sin_cos(); v3(s * (r + 0.05), h, c * (r + 0.05)) }).collect();
    k.rail(&ring);
    k.weather(from, Mat::Concrete, foot, foot + h);
}

/// House on the head of a silo, y its floor.
pub fn head(k: &mut Kit, a: f32, b: f32, y: f32, h: f32, col: [f32; 3], seed: i32, hole: Option<(usize, f32, f32)>) {
    for side in 0..4usize {
        let (l, d) = if side % 2 == 0 { (a, b) } else { (b, a) };
        let turn = Affine3A::from_rotation_y(FRAC_PI_2 * side as f32) * Affine3A::from_translation(v3(0.0, 0.0, d));
        let hole = hole.filter(|h| h.0 == side).map(|h| (h.1, h.2));
        k.within(turn, |k| skin(k, l - if side % 2 == 0 { 0.0 } else { 0.06 }, y + 0.02, y + h, col, seed * 13 + side as i32, side % 2 == 0, hole));
    }
    k.paint(Mat::Sheet, tone(col, 0.85));
    k.block(v3(-a + 0.1, y + h - 0.45, -b + 0.1), v3(a - 0.1, y + h - 0.25, b - 0.1), 0.0);
}

// ---- sheds ----

/// A shed of steel frames and sheets, its ridge along x, both ends open for
/// lorries.
pub struct Shed {
    pub a: f32,
    pub bays: usize,
    pub bay: f32,
    /// height of the wall of concrete at its foot
    pub kerb: f32,
    pub eaves: f32,
    pub ridge: f32,
    /// opening of both gables, width and height
    pub gate: (f32, f32),
    /// of what sides (z > 0, z < 0) some bays are open
    pub open: [bool; 2],
    /// a belt comes in through the gable at x > 0: how high
    pub hatch: Option<f32>,
    pub col: [f32; 3],
    pub seed: i32,
}

pub fn shed(k: &mut Kit, h: &Shed) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    let l = h.bays as f32 * h.bay * 0.5;
    let (a, slope) = (h.a, (h.ridge - h.eaves) / h.a);
    let roof = |z: f32| h.ridge - slope * z.abs();
    for i in 0..=h.bays {
        let x = (-l + h.bay * i as f32).clamp(-l + 0.2, l - 0.2);
        for s in [-1.0f32, 1.0] {
            k.paint(Mat::Concrete, CEMENT);
            k.block(v3(x - 0.45, -0.56, s * (a - 0.35) - 0.4), v3(x + 0.45, 0.25, s * (a - 0.35) + 0.4), 0.03);
            steel(k, FRAME, 0.42);
            k.girder(v3(x, 0.2, s * (a - 0.35)), v3(x, h.eaves - 0.15, s * (a - 0.35)), 0.26, 0.44);
            let (p, q) = (v3(x, h.eaves - 0.34, s * (a - 0.3)), v3(x, h.ridge - 0.42, 0.0));
            k.girder(p, q, 0.24, 0.42);
            k.bar(p - Vec3::Y * 1.1, p.lerp(q, 0.16) - Vec3::Y * 0.1, 0.14, 0.16);
        }
        k.fine(1, |k| k.bar(v3(x, h.eaves - 0.3, -a * 0.98), v3(x, h.eaves - 0.3, a * 0.98), 0.08, 0.08));
    }
    let rows = (a / 1.9).round() as usize;
    for s in [-1.0f32, 1.0] {
        for r in 0..=rows {
            let z = (a - 0.12) * (1.0 - r as f32 / rows as f32) + 0.06;
            steel(k, FRAME, 0.5);
            k.fine(1, |k| k.bar(v3(-l, roof(z) - 0.12, s * z), v3(l, roof(z) - 0.12, s * z), 0.07, 0.15));
        }
        // the roof: three lengths of sheet down each side, a strip of light
        let over = 0.55;
        let len = 3;
        let n = h.bays * 3;
        let w = 2.0 * l / n as f32;
        for r in 0..len {
            for i in 0..n {
                let d = |c: i32| dice(h.seed * 700 + (r * 200 + i) as i32 * 2 + (s > 0.0) as i32, c);
                let zz = |t: f32| (a + over) * (1.0 - t / len as f32);
                let (z0, z1) = (zz(r as f32), (zz(r as f32 + 1.0) - 0.12).max(0.03));
                let light = r == 1 && i % 6 == 4;
                // some came loose and were laid anew, brighter than the rest
                let new = d(1) < 0.05;
                let bent = if d(2) < 0.03 { 0.10 * d(3) } else { 0.0 };
                if light {
                    k.paint(Mat::Sheet, tone([0.70, 0.70, 0.60], 0.9 + 0.2 * d(4)));
                } else {
                    k.paint(Mat::Sheet, tone(h.col, if new { 1.22 } else { 0.86 + 0.20 * d(4) }));
                }
                let up = 0.02 + 0.006 * (i % 2) as f32;
                let y = |z: f32, e: f32| roof(z) + up + e;
                let (x0, x1) = (-l - 0.3 + (w + 0.6 / n as f32) * i as f32, -l - 0.3 + (w + 0.6 / n as f32) * (i + 1) as f32);
                let p = [v3(x0, y(z0, 0.055 + bent), s * z0), v3(x1, y(z0, 0.055), s * z0), v3(x1, y(z1, 0.0), s * z1), v3(x0, y(z1, 0.0), s * z1)];
                let p = if s > 0.0 { p } else { [p[1], p[0], p[3], p[2]] };
                plate(k, p, 0.03, (Mat::Sheet, tone(h.col, 0.8)));
            }
        }
        // gutter
        steel(k, tone(h.col, 0.7), 0.5);
        k.bar(v3(-l - 0.3, roof(a + over) - 0.06, s * (a + over + 0.12)), v3(l + 0.3, roof(a + over) - 0.06, s * (a + over + 0.12)), 0.18, 0.14);
        // the wall
        let f = if s > 0.0 { Affine3A::IDENTITY } else { Affine3A::from_rotation_y(PI) };
        k.within(f * Affine3A::from_translation(v3(0.0, 0.0, a)), |k| {
            for i in 0..h.bays {
                let x = -l + h.bay * i as f32;
                let gate = h.open[(s < 0.0) as usize] && (i % 3 == 1);
                if !gate {
                    k.paint(Mat::Concrete, tone(CEMENT, 0.95 + 0.08 * dice(h.seed + i as i32, 8)));
                    k.block(v3(x + 0.004, -0.5, -0.32), v3(x + h.bay - 0.004, h.kerb, 0.0), 0.03);
                }
                let y0 = if gate { h.eaves - 1.6 } else { h.kerb - 0.1 };
                k.within(Affine3A::from_translation(v3(x + h.bay * 0.5, 0.0, 0.08)), |k| skin(k, h.bay * 0.5, y0, h.eaves + 0.02, h.col, h.seed * 17 + i as i32 + 40 * (s > 0.0) as i32, i % 2 == 1 && !gate, None));
            }
        });
    }
    k.paint(Mat::Sheet, tone(h.col, 0.8));
    for s in [-1.0f32, 1.0] {
        let y = |z: f32| roof(z) + 0.13;
        let p = [v3(-l - 0.32, y(0.45), 0.45), v3(l + 0.32, y(0.45), 0.45), v3(l + 0.32, y(0.0), 0.0), v3(-l - 0.32, y(0.0), 0.0)].map(|p| v3(p.x, p.y, p.z * s));
        plate(k, if s > 0.0 { p } else { [p[1], p[0], p[3], p[2]] }, 0.02, (Mat::Sheet, tone(h.col, 0.7)));
    }
    // gables
    let (gw, gh) = (h.gate.0 * 0.5, h.gate.1);
    for s in [1.0f32, -1.0] {
        k.within(Affine3A::from_rotation_y(FRAC_PI_2 * s) * Affine3A::from_translation(v3(0.0, 0.0, l + 0.06)), |k| {
            let m = (a / 1.05).round() as i32 * 2;
            let w = 2.0 * a / m as f32;
            for i in 0..m {
                let (x0, x1) = (-a + w * i as f32, -a + w * (i + 1) as f32);
                let mid = (x0 + x1) * 0.5;
                let y0 = if mid.abs() < gw { gh } else { h.kerb };
                let y1 = h.hatch.filter(|_| s > 0.0 && mid.abs() < 1.1);
                k.paint(Mat::Sheet, tone(h.col, 0.86 + 0.18 * dice(h.seed * 5 + i, 12)));
                let up = 0.012 * (i & 1) as f32;
                plate(k, [v3(x0, y0, up), v3(x1, y0, up), v3(x1, y1.unwrap_or(roof(x1) - 0.02), up), v3(x0, y1.unwrap_or(roof(x0) - 0.02), up)], 0.05, (Mat::Sheet, tone(h.col, 0.8)));
                if mid.abs() >= gw {
                    k.paint(Mat::Concrete, tone(CEMENT, 0.97));
                    k.block(v3(x0 + 0.003, -0.53, -0.30), v3(x1 - 0.003, h.kerb + 0.06, 0.05), 0.0);
                }
            }
            // frame of the gate
            let e = (gw / w).round() * w;
            steel(k, [0.66, 0.50, 0.14], 0.45);
            for x in [-e, e] {
                k.block(v3(x - 0.12, -0.3, -0.16), v3(x + 0.12, gh + 0.12, 0.16), 0.02);
            }
            k.block(v3(-e - 0.12, gh - 0.10, -0.17), v3(e + 0.12, gh + 0.14, 0.17), 0.02);
        });
    }
    k.weather(from, Mat::Concrete, foot, foot + h.kerb);
}

// ---- machines ----

/// Mill for raw meal with its separator on top: 11 m high.
pub fn mill(k: &mut Kit) {
    k.paint(Mat::Concrete, tone(CEMENT, 0.92));
    k.block(v3(-3.4, -0.6, -3.4), v3(3.4, 1.0, 3.4), 0.06);
    steel(k, [0.30, 0.40, 0.42], 0.45);
    k.lathe(Vec3::ZERO, Vec3::Y, &[(0.0, 0.95), (2.7, 0.95), (2.7, 2.4), (3.0, 2.6), (3.0, 4.4), (2.2, 5.4), (2.5, 7.6), (2.5, 9.6), (1.2, 10.6), (0.0, 10.6)], 28);
    for i in 0..3 {
        let (s, c) = (TAU * i as f32 / 3.0 + 0.4).sin_cos();
        steel(k, [0.24, 0.32, 0.34], 0.5);
        k.tube(v3(s * 2.4, 2.2, c * 2.4), v3(s * 4.3, 3.2, c * 4.3), 0.75, 16);
    }
}

/// Crusher house with its hopper on top; lorries tip from the back (z < 0),
/// their ground is `h` high.
pub fn crusher(k: &mut Kit, h: f32) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    let col = tone(CEMENT, 1.0);
    k.paint(Mat::Concrete, col);
    // two side walls and a back, the machine stands between
    for s in [-1.0f32, 1.0] {
        k.block(v3(s * 4.4 - 0.4, -0.6, -4.2), v3(s * 4.4 + 0.4, h, 4.2), 0.05);
    }
    k.block(v3(-3.999, h - 0.6, -4.2), v3(3.999, h - 0.02, -1.9), 0.04);
    k.block(v3(-3.999, h - 0.6, 2.3), v3(3.999, h - 0.02, 4.2), 0.04);
    steel(k, [0.52, 0.42, 0.16], 0.6);
    k.within(Affine3A::from_translation(v3(0.0, 0.0, 0.2)), |k| {
        // the funnel is seen from above: both faces
        let (a, b, y, c, d, z) = (3.95f32, 2.05f32, h + 0.5, 1.1f32, 0.8f32, h - 2.6);
        let up = [v3(-a, y, -b), v3(a, y, -b), v3(a, y, b), v3(-a, y, b)];
        let low = [v3(-c, z, -d), v3(c, z, -d), v3(c, z, d), v3(-c, z, d)];
        for i in 0..4 {
            let j = (i + 1) % 4;
            plate(k, [low[i], low[j], up[j], up[i]], 0.10, (Mat::Metal, [0.40, 0.33, 0.16]));
        }
    });
    steel(k, [0.22, 0.34, 0.36], 0.5);
    k.block(v3(-1.9, 1.2, -1.6), v3(1.9, h - 2.55, 2.0), 0.08);
    k.block(v3(-0.8, 2.3, 1.95), v3(0.8, 3.4, 5.6), 0.04);
    k.tube(v3(1.8, 2.2, 0.2), v3(3.1, 2.2, 0.2), 0.95, 22);
    k.paint(Mat::Concrete, tone(col, 0.9));
    k.block(v3(-2.3, -0.6, -2.0), v3(2.3, 1.25, 2.4), 0.05);
    let y = h - 0.02;
    k.rail(&[v3(-4.7, y, 4.1), v3(4.7, y, 4.1)]);
    k.rail(&[v3(-4.75, y, -4.1), v3(-4.75, y, 4.1)]);
    k.rail(&[v3(4.75, y, -4.1), v3(4.75, y, 4.1)]);
    k.weather(from, Mat::Concrete, foot, foot + h);
}

/// Wall of cast concrete that holds the ground behind it (z < 0), along x.
pub fn hold(k: &mut Kit, len: f32, top: &dyn Fn(f32) -> f32) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    k.paint(Mat::Concrete, tone(CEMENT, 0.98));
    wall(k, Wall { len, thick: 0.7, gaps: &[], broken: 0.0, round: 0.0 }, &|_| -0.7, top);
    let n = (len / 4.0).round() as i32;
    for i in 0..=n {
        let x = (len * i as f32 / n as f32).clamp(0.3, len - 0.3);
        k.paint(Mat::Concrete, tone(CEMENT, 0.92));
        k.block(v3(x - 0.24, -0.7, -0.05), v3(x + 0.24, top(x) - 0.25, 0.38), 0.03);
    }
    k.weather(from, Mat::Concrete, foot, foot + 6.0);
}

// ---- what stands around ----

/// Sacks of cement on a pallet, some rows high; the foil is grey with dust.
pub fn sacks(k: &mut Kit, rows: usize, seed: i32) {
    k.paint(Mat::Plank, [0.50, 0.44, 0.36]);
    for z in [-0.42f32, 0.0, 0.42] {
        k.block(v3(-0.6, -0.04, z - 0.05), v3(0.6, 0.10, z + 0.05), 0.0);
    }
    k.block(v3(-0.62, 0.10, -0.52), v3(0.62, 0.135, 0.52), 0.0);
    for r in 0..rows {
        for i in 0..6 {
            let d = |c: i32| dice(seed * 90 + (r * 6 + i) as i32, c);
            if r + 1 == rows && d(1) < 0.3 {
                continue;
            }
            let (x, z) = (-0.40 + 0.40 * (i % 3) as f32, -0.25 + 0.50 * (i / 3) as f32);
            k.paint(Mat::Concrete, tone([0.66, 0.62, 0.54], 0.86 + 0.24 * d(2)));
            let y = 0.14 + 0.135 * r as f32;
            k.block(v3(x - 0.196 + 0.02 * d(3), y, z - 0.246 + 0.03 * d(4)), v3(x + 0.194, y + 0.131, z + 0.243), 0.045);
        }
    }
}

/// Upright tank of steel, for water or oil, with a ladder.
pub fn tank(k: &mut Kit, r: f32, h: f32, col: [f32; 3]) {
    k.paint(Mat::Concrete, CEMENT);
    k.cone(v3(0.0, -0.6, 0.0), v3(0.0, 0.25, 0.0), r + 0.35, r + 0.3, 28, true);
    steel(k, col, 0.55);
    k.lathe(Vec3::ZERO, Vec3::Y, &[(0.0, 0.22), (r, 0.22), (r, h), (r * 0.5, h + r * 0.10), (0.0, h + r * 0.13)], 32);
    steel(k, tone(col, 0.85), 0.6);
    for i in 0..=(h / 1.9) as i32 {
        let y = (0.3 + 1.9 * i as f32).min(h - 0.06);
        k.lathe(Vec3::ZERO, Vec3::Y, &[(r - 0.02, y - 0.05), (r + 0.05, y - 0.04), (r + 0.05, y + 0.04), (r - 0.02, y + 0.05)], 32);
    }
    k.ladder(v3(0.0, 0.25, r + 0.14), h - 0.3);
    steel(k, tone(col, 0.8), 0.6);
    k.pipe(&[v3(r - 0.1, 0.8, 0.0), v3(r + 0.9, 0.8, 0.0), v3(r + 0.9, -0.3, 0.0)], 0.11, 10);
}

/// Pipes side by side on posts from a to b (their middle), `foot` the ground.
pub fn rack(k: &mut Kit, a: Vec3, b: Vec3, foot: f32) {
    let l = a.distance(b);
    let d = (b - a) / l;
    let s = d.cross(Vec3::Y).normalize();
    let n = (l / 8.0).round().max(1.0) as usize;
    for i in 0..=n {
        let p = a.lerp(b, (i as f32 / n as f32).clamp(0.02, 0.98));
        k.paint(Mat::Concrete, CEMENT);
        k.block(v3(p.x - 0.4, foot - 0.5, p.z - 0.4), v3(p.x + 0.4, foot + 0.2, p.z + 0.4), 0.03);
        steel(k, FRAME, 0.5);
        k.girder(v3(p.x, foot + 0.18, p.z), v3(p.x, p.y - 0.36, p.z), 0.24, 0.24);
        k.bar(v3(p.x, p.y - 0.28, p.z) - s * 0.95, v3(p.x, p.y - 0.28, p.z) + s * 0.95, 0.18, 0.18);
    }
    for (o, r, c) in [(-0.62f32, 0.19f32, CLAD), (-0.12, 0.13, [0.24, 0.36, 0.42]), (0.26, 0.09, [0.60, 0.44, 0.14]), (0.64, 0.15, [0.40, 0.30, 0.25])] {
        steel(k, c, 0.5);
        let h = Vec3::Y * (r - 0.19);
        k.tube(a + s * o + h, b + s * o + h, r, 12);
    }
}

/// Wooden poles with a power line; `line` the foot of each.
pub fn wires(k: &mut Kit, line: &[Vec3]) {
    const H: f32 = 9.0;
    let side = |i: usize| {
        let (a, b) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
        v3(a.z - b.z, 0.0, b.x - a.x).normalize()
    };
    for (i, p) in line.iter().enumerate() {
        let s = side(i);
        k.paint(Mat::Plank, [0.34, 0.28, 0.23]);
        k.cone(*p - Vec3::Y * 0.8, *p + Vec3::Y * H, 0.17, 0.11, 10, true);
        k.bar(*p + Vec3::Y * (H - 0.5) - s * 1.1, *p + Vec3::Y * (H - 0.5) + s * 1.1, 0.10, 0.12);
        k.paint(Mat::Glass, [0.3, 0.45, 0.2]);
        for o in [-1.0f32, 0.35, 1.0] {
            let q = *p + s * o + Vec3::Y * (H - 0.45);
            k.lathe(q, Vec3::Y, &[(0.03, 0.0), (0.07, 0.05), (0.04, 0.10), (0.06, 0.15), (0.0, 0.18)], 8);
        }
    }
    let solid = std::mem::replace(&mut k.solid, false);
    k.paint(Mat::Rubber, [0.10, 0.10, 0.10]);
    for i in 1..line.len() {
        for o in [-1.0f32, 0.35, 1.0] {
            let (a, b) = (line[i - 1] + side(i - 1) * o + Vec3::Y * (H - 0.28), line[i] + side(i) * o + Vec3::Y * (H - 0.28));
            let sag = a.distance(b) * 0.022;
            let at = |t: f32| a.lerp(b, t) - Vec3::Y * (4.0 * sag * t * (1.0 - t));
            for j in 0..8 {
                k.fine(1, |k| k.bar(at(j as f32 / 8.0), at((j + 1) as f32 / 8.0), 0.022, 0.022));
            }
        }
    }
    k.solid = solid;
}
