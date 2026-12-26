//! What is left of a large building that was never finished: frames of cast
//! concrete with floors, stairs and some of their walls, a hall on portals, a
//! road bridge that ends in the air, a crane nobody took down. Each in the
//! present frame of the `Kit`, the ground at 0.
use super::house::{gap, plate, wall, walls, Gap, Wall};
use super::iron::tone;
use super::kit::*;
use super::parts::dice;
use super::*;
#[cfg(target_arch = "wasm32")]
use crate::platform::std;
use macroquad::math::Affine3A;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const CAST: [f32; 3] = [0.52, 0.508, 0.48];
const GREY: [f32; 3] = [0.56, 0.55, 0.52];
const CLAY: [f32; 3] = [0.47, 0.345, 0.275];
const RUST: [f32; 3] = [0.31, 0.19, 0.125];

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn steel(k: &mut Kit, col: [f32; 3], wear: f32) {
    k.paint(Mat::Metal, col);
    k.wear = wear;
}

/// What stands between two posts at the edge of a floor.
#[derive(Clone, Copy, PartialEq)]
pub enum Fill {
    Open,
    /// a parapet
    Low,
    Window,
    /// nearly all of it a window
    Wide,
    Door,
    /// a wall somebody began, or that came down
    Broken,
    Full,
}

pub struct Frame<'a> {
    /// bays along x and z, and their size
    pub n: (usize, usize),
    pub e: (f32, f32),
    /// upper sides of the floors, the lowest one over the ground floor
    pub floors: &'a [f32],
    /// is there a floor: which, and the bay
    pub slab: &'a dyn Fn(usize, usize, usize) -> bool,
    /// storey, side (0: z, 1: x, 2: -z, 3: -x), bay from the lower end
    pub fill: &'a dyn Fn(usize, usize, usize) -> Fill,
    /// how far floors stand out towards z, for balconies
    pub out: f32,
    pub clay: bool,
    pub seed: i32,
}

const THICK: f32 = 0.22;
const POST: f32 = 0.25;
/// Depth of the beams below the upper side of a floor.
pub const BEAM: f32 = 0.50;

/// Dirt that rain carried together on floors and roofs, moss where it stays wet.
fn soil(k: &mut Kit, from: usize, under: &dyn Fn(Vec3) -> bool) {
    let back = k.at.inverse();
    let noise = crate::places::noise2;
    for v in k.v[from..].iter_mut().filter(|v| v.normal.y > 0.8) {
        let p = v.position;
        // (less of it below a roof)
        let dry = if under(back.transform_point3(p)) { 0.4 } else { 1.0 };
        let n = |s: f32, k: f32| noise(p.x / s, p.z / s + p.y, k);
        let dirt = dry * (0.66 + 0.70 * n(6.0, 81.0) + 0.45 * n(2.4, 82.0)).clamp(0.0, 1.0);
        let moss = dry * (0.9 * n(8.5, 83.0) + 0.6 * n(2.9, 84.0) + 0.10).clamp(0.0, 0.85);
        for (c, (d, m)) in [(0.36, 0.27), (0.33, 0.34), (0.28, 0.17)].into_iter().enumerate() {
            v.color[c] = (v.color[c] as f32 * mix(mix(0.98, d, dirt), m, moss)).clamp(0.0, 255.0) as u8;
        }
    }
}

/// Ends of steel out of broken or unfinished concrete.
fn ends(k: &mut Kit, a: Vec3, b: Vec3, d: Vec3, every: f32, seed: i32) {
    let n = (a.distance(b) / every) as i32;
    steel(k, RUST, 0.75);
    k.fine(1, |k| {
        for i in 0..n {
            let r = |c: i32| dice(seed * 57 + i, c);
            if r(1) < 0.25 {
                continue;
            }
            let p = a.lerp(b, (i as f32 + 0.5 + 0.5 * (r(2) - 0.5)) / n as f32);
            let l = 0.25 + 0.65 * r(3);
            let m = p + d * l * 0.6;
            let q = m + (d * 0.4 + v3(r(4) - 0.5, -0.9 * r(5), r(6) - 0.5) * 0.7) * l;
            k.bar(p - d * 0.05, m, 0.022, 0.022);
            k.bar(m, q, 0.022, 0.022);
        }
    });
}

pub fn frame(k: &mut Kit, f: &Frame) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    let (nx, nz) = f.n;
    let xs: Vec<f32> = (0..=nx).map(|i| (i as f32 - nx as f32 * 0.5) * f.e.0).collect();
    let zs: Vec<f32> = (0..=nz).map(|i| (i as f32 - nz as f32 * 0.5) * f.e.1).collect();
    let has = |l: usize, i: i32, j: i32| i >= 0 && j >= 0 && i < nx as i32 && j < nz as i32 && (f.slab)(l, i as usize, j as usize);
    let under = (Mat::Concrete, tone(CAST, 0.90));
    for (l, &y) in f.floors.iter().enumerate() {
        k.paint(Mat::Concrete, tone(CAST, 0.95 + 0.08 * dice(f.seed, l as i32)));
        // floors, a run of bays at a time
        for j in 0..nz as i32 {
            let key = |i: i32| (has(l, i, j), has(l, i, j - 1), has(l, i, j + 1));
            let mut i = 0;
            while i < nx as i32 {
                let (this, first) = (key(i), i);
                while i < nx as i32 && key(i) == this {
                    i += 1;
                }
                if !this.0 {
                    continue;
                }
                let (w, e) = (has(l, first - 1, j), has(l, i, j));
                let rim = |edge: bool| if edge { 0.30 } else { 0.20 };
                let x0 = xs[first as usize] - if w { 0.0 } else { rim(first == 0) };
                let x1 = xs[i as usize] + if e { 0.0 } else { rim(i == nx as i32) };
                let z0 = zs[j as usize] - if this.1 || j > 0 { 0.0 } else { 0.30 };
                let last = j == nz as i32 - 1;
                let z1 = zs[j as usize + 1] + if this.2 { 0.0 } else if last && l > 0 && l + 1 < f.floors.len() { f.out.max(0.30) } else if last { 0.30 } else { 0.0 };
                let b = y - THICK;
                k.quad([v3(x0, y, z1), v3(x1, y, z1), v3(x1, y, z0), v3(x0, y, z0)]);
                let was = (k.mat, k.col);
                k.paint(under.0, under.1);
                k.quad([v3(x0, b, z0), v3(x1, b, z0), v3(x1, b, z1), v3(x0, b, z1)]);
                (k.mat, k.col) = was;
                let broken = |k: &mut Kit, a: Vec3, b: Vec3, d: Vec3| {
                    let was = (k.mat, k.col, k.wear);
                    ends(k, a, b, d, 0.42, f.seed * 31 + l as i32 * 7 + j + first);
                    (k.mat, k.col, k.wear) = was;
                };
                let m = y - THICK * 0.5;
                if !w {
                    k.quad([v3(x0, b, z0), v3(x0, b, z1), v3(x0, y, z1), v3(x0, y, z0)]);
                    if first > 0 {
                        broken(k, v3(x0, m, z0), v3(x0, m, z1), -Vec3::X);
                    }
                }
                if !e {
                    k.quad([v3(x1, b, z1), v3(x1, b, z0), v3(x1, y, z0), v3(x1, y, z1)]);
                    if i < nx as i32 {
                        broken(k, v3(x1, m, z0), v3(x1, m, z1), Vec3::X);
                    }
                }
                if !this.1 {
                    k.quad([v3(x1, b, z0), v3(x0, b, z0), v3(x0, y, z0), v3(x1, y, z0)]);
                    if j > 0 {
                        broken(k, v3(x0, m, z0), v3(x1, m, z0), -Vec3::Z);
                    }
                }
                if !this.2 {
                    k.quad([v3(x0, b, z1), v3(x1, b, z1), v3(x1, y, z1), v3(x0, y, z1)]);
                    if !last {
                        broken(k, v3(x0, m, z1), v3(x1, m, z1), Vec3::Z);
                    }
                }
                // parapets of the balconies, one for each bay
                if last && f.out > 0.8 && l > 0 && l + 1 < f.floors.len() {
                    for c in first..i {
                        let s = f.seed * 77 + l as i32 * 40 + c;
                        let (a, b) = (xs[c as usize] + 0.12, xs[c as usize + 1] - 0.12);
                        if dice(s, 1) < 0.72 {
                            k.block(v3(a, y - 0.04, z1 - 0.18), v3(b, y + 0.92, z1 - 0.05), 0.02);
                        } else {
                            ends(k, v3(a, y, z1 - 0.12), v3(b, y, z1 - 0.12), Vec3::Y, 0.3, s);
                            k.paint(Mat::Concrete, tone(CAST, 0.98));
                        }
                    }
                }
            }
        }
        // beams along both directions
        k.paint(Mat::Concrete, tone(CAST, 0.92 + 0.08 * dice(f.seed, 40 + l as i32)));
        for j in 0..=nz as i32 {
            let on = |i: i32| has(l, i, j - 1) || has(l, i, j);
            let mut i = 0;
            while i < nx as i32 {
                let first = i;
                while i < nx as i32 && on(i) {
                    i += 1;
                }
                if i > first {
                    let z = zs[j as usize];
                    k.block(v3(xs[first as usize] - 0.12, y - BEAM, z - 0.18), v3(xs[i as usize] + 0.12, y - THICK + 0.03, z + 0.18), 0.02);
                }
                i += 1;
            }
        }
        for i in 0..=nx as i32 {
            let on = |j: i32| has(l, i - 1, j) || has(l, i, j);
            let mut j = 0;
            while j < nz as i32 {
                let first = j;
                while j < nz as i32 && on(j) {
                    j += 1;
                }
                if j > first {
                    let x = xs[i as usize];
                    k.block(v3(x - 0.16, y - BEAM + 0.07, zs[first as usize] - 0.10), v3(x + 0.16, y - THICK + 0.05, zs[j as usize] + 0.10), 0.02);
                }
                j += 1;
            }
        }
    }
    // posts, up to the last floor they carry; some were cast one storey further
    for (i, x) in xs.iter().enumerate() {
        for (j, z) in zs.iter().enumerate() {
            let (i, j) = (i as i32, j as i32);
            let top = (0..f.floors.len()).rev().find(|l| [(i - 1, j - 1), (i, j - 1), (i - 1, j), (i, j)].iter().any(|b| has(*l, b.0, b.1)));
            let s = f.seed * 13 + i * 17 + j;
            let Some(top) = top else {
                // a stump in the ground
                k.paint(Mat::Concrete, CAST);
                let h = 0.3 + 1.6 * dice(s, 3).powi(2);
                k.block(v3(x - POST, -0.8, z - POST), v3(x + POST, h, z + POST), 0.03);
                ends(k, v3(x - 0.16, h, z - 0.16), v3(x + 0.16, h, z + 0.16), Vec3::Y, 0.11, s);
                continue;
            };
            let next = f.floors.get(top + 1).filter(|_| dice(s, 4) < 0.62).map(|y| y - BEAM);
            let h = next.unwrap_or(f.floors[top] - THICK + 0.06);
            k.paint(Mat::Concrete, tone(CAST, 0.94 + 0.10 * dice(s, 5)));
            k.block(v3(x - POST, -0.8, z - POST), v3(x + POST, h, z + POST), 0.03);
            let y = h.max(f.floors[top]);
            for (q, w) in [(-0.17f32, -0.17f32), (0.17, -0.17), (0.17, 0.17), (-0.17, 0.17)].into_iter().enumerate() {
                let l = 0.5 + 0.7 * dice(s, 6 + q as i32);
                steel(k, RUST, 0.75);
                k.fine(1, |k| k.bar(v3(x + w.0, y - 0.05, z + w.1), v3(x + w.0 * (1.0 + 0.8 * dice(s, 10)), y + l, z + w.1), 0.024, 0.024));
            }
        }
    }
    // what was walled up between them
    for l in 0..f.floors.len() {
        let (y0, y1) = (if l == 0 { 0.0 } else { f.floors[l - 1] }, f.floors[l] - BEAM);
        for side in 0..4usize {
            let (n, e, edge) = if side % 2 == 0 { (nx, f.e.0, zs[nz]) } else { (nz, f.e.1, xs[nx]) };
            for b in 0..n {
                let (i, j) = match side {
                    0 => (b, nz - 1),
                    1 => (nx - 1, b),
                    2 => (b, 0),
                    _ => (0, b),
                };
                if !(f.slab)(l, i, j) || l > 0 && !(f.slab)(l - 1, i, j) {
                    continue;
                }
                let what = (f.fill)(l, side, b);
                if what == Fill::Open {
                    continue;
                }
                let s = f.seed * 91 + l as i32 * 64 + side as i32 * 16 + b as i32;
                let turn = Affine3A::from_rotation_y(FRAC_PI_2 * side as f32);
                // (from its left corner as seen from outside)
                let a = if side == 0 || side == 3 { b } else { n - 1 - b };
                let x0 = -(n as f32) * e * 0.5 + a as f32 * e + POST - 0.03;
                let len = e - 2.0 * POST + 0.06;
                let low = y0 - if l == 0 { 0.7 } else { 0.02 };
                k.within(turn * Affine3A::from_translation(v3(x0, 0.0, edge + 0.10)), |k| {
                    if what == Fill::Low {
                        k.paint(Mat::Concrete, tone(CAST, 0.96 + 0.08 * dice(s, 1)));
                        k.block(v3(0.0, low, -0.20), v3(len, y0 + 0.95, 0.0), 0.02);
                        return;
                    }
                    let c = if f.clay { CLAY } else { GREY };
                    k.paint(Mat::Brick, tone(c, 0.86 + 0.24 * dice(s, 2)));
                    let g = match what {
                        Fill::Window => vec![gap(len * (0.42 + 0.16 * dice(s, 3)), 1.9, y0 + 0.9, 1.5, 0.0)],
                        Fill::Wide => vec![gap(len * 0.5, len - 1.2, y0 + 0.5, y1 - y0 - 0.95, 0.0)],
                        Fill::Door => vec![gap(len * (0.35 + 0.3 * dice(s, 3)), 1.3, y0 - 0.5, 2.7, 0.0)],
                        _ => vec![],
                    };
                    let h = y1 - y0 + 0.02;
                    let broken = what == Fill::Broken;
                    let (p, q) = (dice(s, 4), dice(s, 5));
                    let top = |x: f32| if broken { y0 + h * (0.12 + 0.75 * (mix(p, q, x / len) * 0.8 + 0.35 * (dice(s, 20 + (x * 1.7) as i32) - 0.3))).clamp(0.10, 0.96) } else { y1 + 0.02 };
                    let w = Wall { len, thick: 0.20, gaps: &g, broken: if broken { 0.42 } else { 0.0 }, round: 0.0 };
                    wall(k, w, &|_| low, &top);
                    if l > 0 {
                        // closed below: what is under it is not inside of it
                        let door = g.iter().find(|g| g.y0 < low);
                        for (a, b) in door.map_or(vec![(0.0, len)], |g| vec![(0.0, g.x0), (g.x1, len)]) {
                            k.quad([v3(a, low, -0.20), v3(b, low, -0.20), v3(b, low, 0.0), v3(a, low, 0.0)]);
                        }
                    }
                    for g in &g {
                        // a lintel of its own above the opening
                        if what != Fill::Wide {
                            k.paint(Mat::Concrete, tone(CAST, 1.02));
                            k.fine(1, |k| k.block(v3(g.x0 - 0.2, g.y1 - 0.015, -0.215), v3(g.x1 + 0.2, g.y1 + 0.2, 0.015), 0.01));
                        }
                    }
                });
            }
        }
    }
    k.weather(from, Mat::Concrete, foot, foot + f.floors.last().unwrap());
    k.weather(from, Mat::Brick, foot, foot + f.floors.last().unwrap());
    let cell = |v: f32, l: &[f32]| l.windows(2).position(|w| v < w[1]).unwrap_or(l.len() - 2) as i32;
    soil(k, from, &|p| {
        let (i, j) = (cell(p.x, &xs), cell(p.z, &zs));
        (0..f.floors.len()).any(|l| f.floors[l] > p.y + 1.0 && has(l, i, j))
    });
}

/// Stairs in a bay without floors: two flights for each storey, its landings
/// at -x (at the floors) and x (half way).
pub fn stairs(k: &mut Kit, (x0, x1): (f32, f32), (z0, z1): (f32, f32), floors: &[f32]) {
    let zm = (z0 + z1) * 0.5;
    let (a, b) = (x0 + 1.5, x1 - 1.5);
    let mut y0 = 0.0;
    for (l, &y1) in floors.iter().enumerate() {
        let half = (y0 + y1) * 0.5;
        k.paint(Mat::Concrete, tone(CAST, 0.90 + 0.06 * dice(l as i32, 77)));
        let mut flight = |xa: f32, ya: f32, xb: f32, yb: f32, z: (f32, f32)| {
            let n = ((yb - ya) / 0.18).round().max(2.0) as i32;
            let (dx, dy) = ((xb - xa) / n as f32, (yb - ya) / n as f32);
            let mut s = vec![(xa, ya - 0.24)];
            for i in 0..n {
                s.push((xa + dx * i as f32, ya + dy * (i + 1) as f32 - if i == n - 1 { 0.02 } else { 0.0 }));
                s.push((xa + dx * (i + 1) as f32, ya + dy * (i + 1) as f32 - if i == n - 1 { 0.02 } else { 0.0 }));
            }
            s.push((xb, yb - 0.24));
            k.slab(&s, z.0, z.1);
        };
        flight(a - 0.03, y0, b + 0.03, half, (z0 + 0.26, zm - 0.12));
        flight(b + 0.05, half, a - 0.05, y1, (zm + 0.12, z1 - 0.26));
        k.block(v3(b, half - 0.2, z0 + 0.15), v3(x1 + 0.1, half, z1 - 0.15), 0.02);
        k.block(v3(x0 - 0.1, y1 - 0.2, z0 + 0.15), v3(a, y1 - 0.003, z1 - 0.15), 0.02);
        y0 = y1;
    }
}

/// Shaft of a lift through all floors, a door on each towards z.
pub fn shaft(k: &mut Kit, c: Vec3, a: f32, floors: &[f32]) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    k.paint(Mat::Concrete, tone(CAST, 0.88));
    let top = floors.last().unwrap() + 2.6;
    let mut doors: Vec<Gap> = vec![gap(a, 1.2, 0.02, 2.3, 0.0)];
    doors.extend(floors.iter().take(floors.len() - 1).map(|y| gap(a, 1.2, y + 0.02, 2.3, 0.0)));
    k.within(Affine3A::from_translation(c), |k| {
        walls(k, a, a, 0.22, [&doors, &[], &[], &[]], 0.0, -0.7, &|_, _| top, None);
        plate(k, [v3(-a - 0.1, top + 0.17, a + 0.1), v3(a + 0.1, top + 0.17, a + 0.1), v3(a + 0.1, top + 0.17, -a - 0.1), v3(-a - 0.1, top + 0.17, -a - 0.1)], 0.18, (Mat::Concrete, tone(CAST, 0.8)));
    });
    k.weather(from, Mat::Concrete, foot, foot + top);
}

/// Sloping floor from a up to b with a parapet on both sides, on posts.
pub fn ramp(k: &mut Kit, a: Vec3, b: Vec3, w: f32) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    let d = v3(b.x - a.x, 0.0, b.z - a.z).normalize();
    let s = d.cross(Vec3::Y) * w * 0.5;
    k.paint(Mat::Concrete, tone(CAST, 0.96));
    plate(k, [a + s, b + s, b - s, a - s], 0.26, (Mat::Concrete, tone(CAST, 0.88)));
    for q in [1.0f32, -1.0] {
        let e = s * q * (1.0 - 0.18 / w);
        k.bar(a + e + Vec3::Y * 0.36, b + e + Vec3::Y * 0.36, 0.17, 0.86);
    }
    let n = (a.distance(b) / 7.0) as i32;
    for i in 1..=n {
        let p = a.lerp(b, i as f32 / (n as f32 + 0.35));
        if p.y > 1.0 {
            for q in [0.72f32, -0.72] {
                let c = p + s * q;
                k.block(v3(c.x - 0.2, -0.8, c.z - 0.2), v3(c.x + 0.2, p.y - 0.2, c.z + 0.2), 0.03);
            }
        }
    }
    k.weather(from, Mat::Concrete, foot, foot + b.y);
    soil(k, from, &|_| false);
}

/// A hall on portals of concrete along x, `n` bays of `e`; its half width,
/// its height at the walls; `gone` says which plates of the roof fell in.
pub fn hall(k: &mut Kit, n: usize, e: f32, a: f32, h: f32, gone: &dyn Fn(usize, usize) -> bool, seed: i32) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    let l = n as f32 * e;
    let rise = a * 0.16;
    let at = |t: f32| h + rise * (1.0 - t.abs());
    for i in 0..=n {
        let x = -l * 0.5 + i as f32 * e;
        k.paint(Mat::Concrete, tone(CAST, 0.95 + 0.08 * dice(seed, i as i32)));
        for s in [-1.0f32, 1.0] {
            k.slab(&[(x - 0.22, -0.8), (x + 0.22, -0.8), (x + 0.22, h + 0.1), (x - 0.22, h + 0.1)], (s * a - 0.35).min(s * a + 0.35), (s * a - 0.35).max(s * a + 0.35));
            k.bar(v3(x, h - 0.42, s * (a - 0.1)), v3(x, h + rise - 0.36, -s * 0.12), 0.36 + 0.012 * s, 0.72 + 0.01 * s);
        }
    }
    // plates of the roof, four across
    for i in 0..n {
        let x = -l * 0.5 + i as f32 * e;
        let (x0, x1) = (x + if i == 0 { -0.4 } else { 0.012 }, x + e + if i == n - 1 { 0.4 } else { -0.012 });
        for j in 0..4 {
            let (t0, t1) = (-1.0 + j as f32 * 0.5, -0.5 + j as f32 * 0.5);
            let (z0, z1) = (t0 * a + if j == 0 { -0.7 } else { 0.012 }, t1 * a + if j == 3 { 0.7 } else { -0.012 });
            let y = |z: f32| at(z / a) + 0.18;
            if gone(i, j) {
                if dice(seed * 7 + i as i32, j as i32) < 0.7 {
                    ends(k, v3(x0 + 0.1, y(z0), z0 + 0.2), v3(x0 + 0.1, y(z1), z1 - 0.2), Vec3::X, 0.4, seed + i as i32 * 5 + j as i32);
                }
                continue;
            }
            k.paint(Mat::Concrete, tone(CAST, 0.86 + 0.16 * dice(seed * 3 + i as i32, j as i32)));
            plate(k, [v3(x0, y(z1), z1), v3(x1, y(z1), z1), v3(x1, y(z0), z0), v3(x0, y(z0), z0)], 0.16, (Mat::Concrete, tone(CAST, 0.82)));
        }
    }
    // low walls between the posts, what is left of the windows above them
    for s in [-1.0f32, 1.0] {
        for i in 0..n {
            let q = seed * 23 + i as i32 * 2 + (s > 0.0) as i32;
            if dice(q, 1) < 0.16 {
                continue;
            }
            let x = -l * 0.5 + i as f32 * e;
            let turn = if s > 0.0 { 0.0 } else { PI };
            k.within(Affine3A::from_rotation_y(turn) * Affine3A::from_translation(v3(if s > 0.0 { x + 0.2 } else { -x - e + 0.2 }, 0.0, a + 0.12)), |k| {
                k.paint(Mat::Brick, tone(CLAY, 0.85 + 0.2 * dice(q, 2)));
                let len = e - 0.4;
                wall(k, Wall { len, thick: 0.24, gaps: &[], broken: 0.0, round: 0.0 }, &|_| -0.7, &|_| 0.9);
                steel(k, RUST, 0.65);
                for j in 0..4 {
                    let x = len * (j as f32 + 0.5) / 4.0;
                    if dice(q, 10 + j) < 0.75 {
                        let lean = if dice(q, 20 + j) < 0.2 { 0.6 } else { 0.0 };
                        k.bar(v3(x, 0.86, -0.12), v3(x + lean, h * if lean > 0.0 { 0.7 } else { 1.0 } - 0.02, -0.12), 0.07, 0.10);
                    }
                }
                if dice(q, 3) < 0.6 {
                    k.bar(v3(0.0, 2.6, -0.12), v3(len, 2.6, -0.12), 0.06, 0.08);
                }
            });
        }
    }
    // the ends: a wall with a wide opening
    for s in [0.0f32, PI] {
        k.within(Affine3A::from_rotation_y(FRAC_PI_2 + s) * Affine3A::from_translation(v3(-a + 0.35, 0.0, l * 0.5 + 0.12)), |k| {
            k.paint(Mat::Brick, tone(CLAY, 0.95));
            let len = 2.0 * a - 0.7;
            let g = [gap(len * 0.5, 6.4, -0.5, 5.0, 0.0)];
            wall(k, Wall { len, thick: 0.24, gaps: &g, broken: 0.0, round: 0.0 }, &|_| -0.7, &|x| at((x - len * 0.5) / a) - 0.75);
        });
    }
    k.weather(from, Mat::Concrete, foot, foot + h);
    k.weather(from, Mat::Brick, foot, foot + h);
    soil(k, from, &|_| false);
}

/// An empty pool: walls with tiles around a pit, its edge at 0.
pub fn basin(k: &mut Kit, a: f32, b: f32, deep: f32) {
    for (lo, hi) in [(v3(-a - 0.9, -deep - 0.4, -b - 0.9), v3(a + 0.9, 0.06, -b)), (v3(-a - 0.9, -deep - 0.4, b), v3(a + 0.9, 0.06, b + 0.9)), (v3(-a - 0.9, -deep - 0.4, -b), v3(-a, 0.061, b)), (v3(a, -deep - 0.4, -b), v3(a + 0.9, 0.061, b))] {
        k.paint(Mat::Concrete, tone(CAST, 0.98));
        k.block(lo, hi, 0.03);
    }
    // tiles on its inner sides, with gaps
    for side in 0..4 {
        let (len, out) = if side % 2 == 0 { (a, b) } else { (b, a) };
        let n = (len * 2.0 / 0.9) as i32;
        let w = len * 2.0 / n as f32;
        k.within(Affine3A::from_rotation_y(FRAC_PI_2 * side as f32), |k| k.fine(1, |k| {
            for i in 0..n {
                let d = |c: i32| dice(side * 64 + i, 60 + c);
                if d(1) < 0.22 {
                    continue;
                }
                let x = -len + w * i as f32;
                k.paint(Mat::Plaster, [0.40 + 0.10 * d(4), 0.58 + 0.08 * d(4), 0.62]);
                k.block(v3(x + 0.004, -deep + 0.1 + 0.5 * d(6).powi(3), -out - 0.02), v3(x + w - 0.004, -0.10 - 0.7 * d(7).powi(4), -out + 0.014), 0.0);
            }
        }));
    }
}

/// Something with four sides that gets narrower: half sizes below and above.
fn taper(k: &mut Kit, (a0, b0, y0): (f32, f32, f32), (a1, b1, y1): (f32, f32, f32)) {
    let p = |a: f32, b: f32, y: f32| [v3(-a, y, b), v3(a, y, b), v3(a, y, -b), v3(-a, y, -b)];
    let (l, h) = (p(a0, b0, y0), p(a1, b1, y1));
    for i in 0..4 {
        let j = (i + 1) % 4;
        k.quad([l[i], l[j], h[j], h[i]]);
    }
    k.quad(h);
    k.quad([l[3], l[2], l[1], l[0]]);
}

/// Height of the box below the road of the bridge.
pub const BOX: f32 = 2.1;

/// A pier of the bridge, from `low` up to where the box lies on it.
pub fn pier(k: &mut Kit, low: f32, seed: i32) {
    let from = k.v.len();
    let foot = k.at.translation.y + low;
    let top = -BOX - 0.25;
    let h = top - low;
    k.paint(Mat::Concrete, tone(CAST, 0.98 + 0.06 * dice(seed, 1)));
    taper(k, (1.05 + h * 0.012, 2.3 + h * 0.012, low - 2.5), (1.05, 2.3, top - 1.5));
    k.within(Affine3A::from_rotation_y(FRAC_PI_2), |k| k.slab(&[(-2.35, top - 1.9), (2.35, top - 1.9), (3.4, top - 0.7), (3.4, top), (-3.4, top), (-3.4, top - 0.7)], -1.2, 1.2));
    // joints of the form, lift by lift
    k.paint(Mat::Concrete, tone(CAST, 0.84));
    let n = (h / 3.6) as i32;
    k.fine(1, |k| {
        for i in 1..n {
            let y = low + i as f32 * 3.6;
            let e = (top - y) * 0.012;
            k.block(v3(-1.062 - e, y - 0.03, -2.312 - e), v3(1.062 + e, y + 0.03, 2.312 + e), 0.0);
        }
    });
    k.paint(Mat::Rubber, [0.12, 0.12, 0.12]);
    for z in [-1.4f32, 1.4] {
        k.block(v3(-0.35, top - 0.02, z - 0.35), v3(0.35, top + 0.27, z + 0.35), 0.0);
    }
    k.weather(from, Mat::Concrete, foot, foot + h);
}

/// The road of the bridge along x from 0 to `len`, its surface at 0; the end
/// is as the last pour left it.
pub fn span(k: &mut Kit, len: f32, seed: i32) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    k.paint(Mat::Concrete, CAST);
    let turn = Affine3A::from_rotation_y(FRAC_PI_2);
    let whole = len - 1.6;
    k.within(turn, |k| k.slab(&[(-4.6, 0.0), (-4.6, -0.24), (-2.5, -0.46), (-1.95, -BOX), (1.95, -BOX), (2.5, -0.46), (4.6, -0.24), (4.6, 0.0)], 0.0, whole));
    // strips of the slab reach further than the box, each to another length
    let mut z = -4.6f32;
    for i in 0..9 {
        let w = 9.2 / 9.0;
        let l = whole + 0.3 + 1.5 * dice(seed, 10 + i);
        k.block(v3(whole - 0.3, -0.20, z + 0.01), v3(l, -0.012, z + w - 0.01), 0.03);
        ends(k, v3(l, -0.11, z), v3(l, -0.11, z + w), Vec3::X, 0.25, seed + i);
        k.paint(Mat::Concrete, tone(CAST, 0.92 + 0.12 * dice(seed, 30 + i)));
        z += w;
    }
    for s in [-1.0f32, 1.0] {
        ends(k, v3(whole, -0.5, s * 2.2), v3(whole, -1.9, s * 1.8), Vec3::X, 0.18, seed + 20 + s as i32);
    }
    // kerbs; posts of the rail that somebody left standing
    k.paint(Mat::Concrete, tone(CAST, 1.04));
    for s in [-1.0f32, 1.0] {
        let n = (whole / 6.0) as i32;
        for i in 0..n {
            let x = whole * i as f32 / n as f32;
            if dice(seed * 3 + i, 40 + s as i32) < 0.86 {
                k.block(v3(x + 0.02, -0.04, s * 4.25 - 0.3), v3(x + whole / n as f32 - 0.02, 0.30, s * 4.25 + 0.3), 0.03);
            }
        }
        steel(k, RUST, 0.7);
        for i in 0..(whole / 2.0) as i32 {
            let x = 1.0 + 2.0 * i as f32;
            if dice(seed * 5 + i, 50 + s as i32) < 0.55 {
                k.fine(6, |k| k.bar(v3(x, 0.25, s * 4.3), v3(x + 0.25 * (dice(i, 51) - 0.5), 1.25, s * 4.3), 0.07, 0.07));
            }
        }
        k.paint(Mat::Concrete, tone(CAST, 1.04));
    }
    k.weather(from, Mat::Concrete, foot - BOX, foot + 1.0);
    soil(k, from, &|_| false);
}

/// Beam of bars between two points, `w` wide; three chords or four.
fn truss(k: &mut Kit, a: Vec3, b: Vec3, w: f32, h: f32, four: bool) {
    let d = (b - a).normalize();
    let side = if d.y.abs() > 0.9 { Vec3::X } else { d.cross(Vec3::Y).normalize() };
    let up = side.cross(d).normalize();
    let c: Vec<Vec3> = if four { vec![side * w - up * h, side * w + up * h, -side * w + up * h, -side * w - up * h] } else { vec![side * w - up * h, up * h, -side * w - up * h] };
    for c in &c {
        k.bar(a + *c, b + *c, 0.13, 0.13);
    }
    let n = (a.distance(b) / 1.9).round() as usize;
    for i in 0..n {
        let (p, q) = (a.lerp(b, i as f32 / n as f32), a.lerp(b, (i + 1) as f32 / n as f32));
        for j in 0..c.len() {
            let (s, e) = (c[j], c[(j + 1) % c.len()]);
            let (s, e) = if (i + j) % 2 == 0 { (s, e) } else { (e, s) };
            k.bar(p + s, q + e, 0.06, 0.06);
        }
    }
}

/// A tower crane, its hook up and its brake long rusted fast: height of the
/// arm, its length, where it points.
pub fn crane(k: &mut Kit, h: f32, arm: f32, turn: f32) {
    let foot = k.at.translation.y;
    let from = k.v.len();
    k.paint(Mat::Concrete, tone(CAST, 0.95));
    k.block(v3(-2.8, -0.9, -2.8), v3(2.8, 0.55, 2.8), 0.05);
    for (x, z) in [(-1.0f32, 0.0f32), (1.0, 0.0)] {
        k.block(v3(x * 1.9 - 0.45, 0.5, z - 1.4), v3(x * 1.9 + 0.45, 1.7, z + 1.4), 0.04);
    }
    k.weather(from, Mat::Concrete, foot, foot + 3.0);
    let paint = [0.50, 0.34, 0.12];
    steel(k, paint, 0.62);
    truss(k, v3(0.0, 0.4, 0.0), v3(0.0, h, 0.0), 0.8, 0.8, true);
    k.within(Affine3A::from_rotation_y(turn), |k| {
        steel(k, tone(paint, 0.9), 0.62);
        k.block(v3(-1.15, h - 0.1, -1.15), v3(1.15, h + 0.55, 1.15), 0.04);
        truss(k, v3(0.9, h + 1.1, 0.0), v3(arm, h + 1.1, 0.0), 0.62, 0.55, false);
        truss(k, v3(-0.9, h + 0.9, 0.0), v3(-arm * 0.34, h + 0.9, 0.0), 0.62, 0.30, true);
        truss(k, v3(0.0, h + 0.5, 0.0), v3(0.0, h + 7.0, 0.0), 0.5, 0.5, true);
        steel(k, RUST, 0.6);
        for x in [arm * 0.62, -arm * 0.31] {
            k.bar(v3(0.0, h + 6.9, 0.0), v3(x, h + 1.4, 0.0), 0.07, 0.07);
        }
        k.paint(Mat::Concrete, tone(CAST, 0.9));
        for i in 0..3 {
            let x = -arm * 0.34 + 0.5 + i as f32 * 0.62;
            k.block(v3(x - 0.28, h - 1.5, -0.75), v3(x + 0.28, h + 0.9, 0.75), 0.03);
        }
        // the cab, its panes gone
        steel(k, [0.46, 0.45, 0.40], 0.6);
        let c = v3(1.0, h - 1.75, 1.35);
        for (lo, hi) in [(v3(-0.9, 0.0, -0.75), v3(0.9, 0.9, 0.75)), (v3(-0.95, 1.85, -0.8), v3(0.95, 1.95, 0.8))] {
            k.block(c + lo, c + hi, 0.02);
        }
        for (x, z) in [(-0.86f32, -0.71f32), (0.86, -0.71), (0.86, 0.71), (-0.86, 0.71)] {
            k.bar(c + v3(x, 0.88, z), c + v3(x, 1.88, z), 0.07, 0.07);
        }
        // trolley, rope and hook
        steel(k, RUST, 0.7);
        let x = arm * 0.55;
        k.block(v3(x - 0.7, h + 0.30, -0.55), v3(x + 0.7, h + 0.56, 0.55), 0.02);
        k.bar(v3(x, h + 0.32, 0.0), v3(x, h - 5.4, 0.0), 0.04, 0.04);
        k.block(v3(x - 0.18, h - 6.1, -0.12), v3(x + 0.18, h - 5.35, 0.12), 0.04);
    });
}

/// Water tower: a bowl of concrete on a shaft.
pub fn water_tower(k: &mut Kit, h: f32) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    k.paint(Mat::Concrete, tone(CAST, 1.02));
    let y = h - 10.5;
    k.lathe(v3(0.0, -0.9, 0.0), Vec3::Y, &[(0.0, 0.0), (3.4, 0.0), (3.4, 1.3), (2.35, 1.6), (2.15, y - 1.0), (2.4, y + 0.2), (6.9, y + 5.4), (7.2, y + 6.1), (7.2, y + 9.4), (7.5, y + 9.5), (7.5, y + 9.9), (0.0, y + 11.3)], 40);
    k.paint(Mat::Concrete, tone(CAST, 0.86));
    k.lathe(v3(0.0, y + 5.6, 0.0), Vec3::Y, &[(7.15, 0.0), (7.32, 0.03), (7.32, 0.30), (7.15, 0.33), (7.15, 0.0)], 40);
    k.weather(from, Mat::Concrete, foot, foot + h);
    // a door, slits for light, a ladder that starts too high
    steel(k, [0.24, 0.27, 0.26], 0.7);
    k.block(v3(-0.5, 0.35, 2.1), v3(0.5, 2.5, 2.42), 0.02);
    k.paint(Mat::Rubber, [0.05, 0.05, 0.05]);
    k.fine(1, |k| {
        let mut b = 5.0;
        while b < y - 2.0 {
            let r = mix(2.35, 2.15, (b + 0.9) / y) + 0.012;
            k.block(v3(-0.14, b, r - 0.10), v3(0.14, b + 1.3, r), 0.0);
            b += 4.4;
        }
    });
    k.within(Affine3A::from_rotation_y(2.2), |k| k.ladder(v3(0.0, 3.2, 2.42), y - 4.0));
}

/// A stretch of pipe for a sewer, lying along z.
pub fn ring(k: &mut Kit, r: f32, l: f32, seed: i32) {
    k.paint(Mat::Concrete, tone(CAST, 0.92 + 0.12 * dice(seed, 1)));
    let from = k.v.len();
    let foot = k.at.translation.y;
    let i = r - 0.16;
    k.lathe(v3(0.0, r - 0.08, -l * 0.5), Vec3::Z, &[(i, 0.0), (r, 0.0), (r, l * 0.86), (r + 0.09, l * 0.88), (r + 0.09, l), (i, l), (i, 0.0)], 28);
    k.weather(from, Mat::Concrete, foot, foot + 2.0 * r);
}

/// What was brought for the next storey and never used.
pub fn stock(k: &mut Kit, what: usize, seed: i32) {
    let d = |c: i32| dice(seed * 37, c);
    match what {
        // plates for floors, on timbers
        0 => {
            for i in 0..3 + (d(1) * 3.0) as i32 {
                let y = 0.10 + 0.36 * i as f32;
                k.paint(Mat::Plank, [0.36, 0.32, 0.27]);
                for x in [-2.0f32, 2.0] {
                    k.block(v3(x - 0.07, y - 0.30, -0.7), v3(x + 0.07, y + 0.02, 0.7), 0.0);
                }
                k.paint(Mat::Concrete, tone(CAST, 0.9 + 0.14 * dice(seed, i)));
                let (x, z) = (0.12 * (dice(seed, 9 + i) - 0.5), 0.10 * (dice(seed, 19 + i) - 0.5));
                k.block(v3(x - 3.0, y, z - 0.6), v3(x + 3.0, y + 0.24, z + 0.6), 0.02);
            }
        }
        // bars, bent and grown together
        1 => {
            k.paint(Mat::Plank, [0.34, 0.30, 0.26]);
            for x in [-1.8f32, 1.6] {
                k.block(v3(x - 0.08, -0.15, -0.8), v3(x + 0.08, 0.16, 0.8), 0.0);
            }
            steel(k, RUST, 0.8);
            for i in 0..26 {
                let q = |c: i32| dice(seed * 41 + i, c);
                let (y, z) = (0.175 + 0.05 * (i % 4) as f32, -0.6 + 1.2 * q(1));
                k.lod = if i < 8 { 0 } else { 1 };
                k.solid = i < 8;
                k.bar(v3(-3.0 - 0.6 * q(2), y, z), v3(3.0 + 0.9 * q(3), y + 0.02 * q(4), z + 0.24 * (q(5) - 0.5)), 0.032, 0.032);
            }
            (k.lod, k.solid) = (0, true);
        }
        // boards of the forms, in a heap
        2 => {
            for i in 0..14 {
                let q = |c: i32| dice(seed * 43 + i, c);
                k.paint(Mat::Plank, tone([0.42, 0.37, 0.30], 0.75 + 0.4 * q(1)));
                let turn = Affine3A::from_rotation_translation(Quat::from_euler(macroquad::math::EulerRot::YXZ, 0.9 * (q(2) - 0.5), 0.05 * (q(3) - 0.5), 0.05 * (q(4) - 0.5)), v3(0.5 * (q(5) - 0.5), 0.03 + 0.055 * i as f32, 0.5 * (q(6) - 0.5)));
                k.within(turn, |k| k.cube(Vec3::ZERO, v3(2.2 + 1.2 * q(7), 0.05, 0.5 + 0.7 * q(8)), 0.0));
            }
        }
        // blocks on a pallet, part of them taken
        _ => {
            k.paint(Mat::Plank, [0.38, 0.33, 0.27]);
            k.block(v3(-0.65, -0.05, -0.55), v3(0.65, 0.12, 0.55), 0.0);
            for y in 0..5 {
                for x in 0..3 {
                    for z in 0..5 {
                        if dice(seed * 47 + y * 15 + x * 5 + z, 1) < y as f32 * 0.17 {
                            continue;
                        }
                        k.paint(Mat::Concrete, tone(GREY, 0.84 + 0.24 * dice(seed + y * 15 + x * 5 + z, 2)));
                        let c = v3(-0.42 + 0.42 * x as f32, 0.12 + 0.205 * y as f32, -0.42 + 0.21 * z as f32);
                        k.block(c - v3(0.2, 0.005, 0.1), c + v3(0.2, 0.2, 0.1), 0.0);
                    }
                }
            }
        }
    }
}

/// Floors that came down: a heap, plates leaning in it, lumps, bent steel.
pub fn rubble(k: &mut Kit, r: f32, seed: i32) {
    let from = k.v.len();
    let foot = k.at.translation.y;
    let d = |c: i32| dice(seed * 131, c);
    let n = 14;
    let h = r * (0.24 + 0.10 * d(1));
    k.paint(Mat::Gravel, [0.44, 0.42, 0.385]);
    let rim: Vec<Vec3> = (0..n).map(|i| { let (s, c) = (i as f32 / n as f32 * TAU).sin_cos(); let q = r * (0.80 + 0.40 * dice(seed * 17 + i, 2)); v3(c * q, -0.35, s * q) }).collect();
    let mid: Vec<Vec3> = rim.iter().enumerate().map(|(i, p)| v3(p.x * 0.55, h * (0.55 + 0.35 * dice(seed * 19 + i as i32, 3)), p.z * 0.55)).collect();
    for i in 0..n as usize {
        let j = (i + 1) % n as usize;
        k.quad([rim[j], rim[i], mid[i], mid[j]]);
        let t = v3(0.0, h, 0.0);
        k.quad([mid[j], mid[i], t, t]);
    }
    for i in 0..(r * 1.5) as i32 + 2 {
        let q = |c: i32| dice(seed * 211 + i, c);
        let a = q(1) * TAU;
        let l = r * (0.25 + 0.6 * q(2));
        k.paint(Mat::Concrete, tone(CAST, 0.86 + 0.2 * q(5)));
        let s = v3(1.6 + 1.7 * q(6), 0.22, 1.1 + 1.4 * q(7));
        // one end in the heap, the other one just in the ground
        let lean = 0.25 + 0.55 * q(4);
        let y = (h * (1.0 - l / r) + 0.35).max(s.x * 0.5 * lean.sin() + 0.12 * s.z - 0.25);
        let turn = Affine3A::from_rotation_translation(Quat::from_euler(macroquad::math::EulerRot::YXZ, -a, 0.35 * (q(3) - 0.5), -lean), v3(a.cos() * l, y, a.sin() * l));
        k.within(turn, |k| k.cube(Vec3::ZERO, s, 0.03));
        k.within(turn, |k| ends(k, v3(-s.x * 0.5, 0.0, -s.z * 0.45), v3(-s.x * 0.5, 0.0, s.z * 0.45), -Vec3::X, 0.22, seed * 5 + i));
    }
    for i in 0..(r * 14.0) as i32 {
        let q = |c: i32| dice(seed * 223 + i, c);
        let (s, c) = (q(1) * TAU).sin_cos();
        let l = r * 1.3 * q(2).sqrt();
        let y = if l < r * 0.55 { h * 0.8 } else { (h * 0.75 * (1.0 - (l - r * 0.55) / (r * 0.55))).max(0.0) };
        let e = 0.14 + 0.42 * q(3).powi(4);
        k.paint(Mat::Concrete, tone(CAST, 0.8 + 0.3 * q(4)));
        let turn = Affine3A::from_rotation_translation(Quat::from_euler(macroquad::math::EulerRot::YXZ, q(5) * TAU, q(6) * 1.2, q(7) * 1.2), v3(c * l, y + e * 0.2, s * l));
        k.within(turn, |k| k.fine(if e > 0.3 { 1 } else { 2 }, |k| k.cube(Vec3::ZERO, v3(e * 1.3, e * 0.8, e), e * 0.12)));
    }
    k.weather(from, Mat::Concrete, foot, foot + h + 1.0);
}
