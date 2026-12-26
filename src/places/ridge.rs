//! A hotel nobody finished, on a mountain top that miners had levelled long
//! before. The ground is surveyed (open data of USGS, tools/look_fetch_us.py,
//! tools/look_land.py, docs/PLACES.md); what stands on it is made up.
use super::scape::*;
use super::*;
#[cfg(target_arch = "wasm32")]
use crate::platform::std;
use crate::look::kit::{v3, Kind, Kit, Mat as M};
use crate::look::parts::{self, dice, tree};
use crate::look::shell::{self as h, Fill, Frame};
use crate::look::{Ground, Scene, ASPHALT, GRASS, GRAVEL, SHELLS};
use std::f32::consts::FRAC_PI_2;

const NAME: &str = "RidgeShell";

pub const COURSES: &[Course] = &include!("ridge_courses.in");

/// Middle of the site; u runs along its front to the east, w away from the
/// tower to the south.
const MID: Vec2 = Vec2::new(-62.0, 78.0);
const TURN: f32 = -0.25;

const TOWER: (f32, f32) = (-2.8, -44.0);
const LOBBY: (f32, f32) = (0.0, -17.0);
/// Two wings across, the eastern one came down at its southern end.
const WINGS: [(f32, f32); 2] = [(-62.0, 18.0), (62.0, 18.0)];
const POOL: (f32, f32) = (0.0, 40.0);
const PARK: (f32, f32) = (100.0, -40.0);
const CRANE: (f32, f32) = (32.0, -61.0);
const WATER: (f32, f32) = (-100.0, -44.0);
const PAD: (f32, f32) = (-16.0, 74.0);

/// Levels of the ground they stand on.
const FRONT: f32 = 0.7;
const WING: [f32; 2] = [0.3, 0.0];
const BATH: f32 = 0.1;
const DECK: f32 = 0.6;

const T_FLOORS: [f32; 12] = [5.4, 10.0, 13.6, 17.2, 20.8, 24.4, 30.2, 33.8, 37.4, 41.0, 44.6, 48.2];
const W_FLOORS: [f32; 5] = [4.6, 8.2, 11.8, 15.4, 19.0];
const P_FLOORS: [f32; 2] = [4.6, 9.2];

/// The bridge: where it leaves the plateau, its road, its piers (metres from
/// there) and how much of the road was cast.
const LEAVES: Vec2 = Vec2::new(88.0, 95.0);
const ROAD: f32 = 0.5;
const PIERS: [f32; 4] = [27.0, 55.0, 83.0, 111.0];
const CAST: f32 = 66.0;

fn at(u: f32, w: f32) -> Vec2 {
    let (s, c) = TURN.sin_cos();
    MID + vec2(u * c + w * s, w * c - u * s)
}

fn v(u: f32, w: f32, y: f32) -> Vec3 {
    let p = at(u, w);
    v3(p.x, y, p.y)
}

/// u and w of a place on the map.
fn uw(p: Vec2) -> Vec2 {
    let (s, c) = TURN.sin_cos();
    let p = p - MID;
    vec2(p.x * c - p.y * s, p.x * s + p.y * c)
}

/// Metres outside of a box around c.
fn off(q: Vec2, c: (f32, f32), a: f32, b: f32) -> f32 {
    ((q.x - c.0).abs() - a).max((q.y - c.1).abs() - b)
}

/// Heaps of what came down or was never cleared: u, w, radius.
const RUBBLE: [(f32, f32, f32); 6] = [(66.0, 39.0, 4.6), (59.5, 46.5, 3.0), (24.5, -7.5, 3.4), (-30.5, -59.0, 2.8), (14.0, 54.5, 2.6), (128.5, -55.0, 2.6)];
/// Stock for the next storey: u, w, what, turn.
const STOCK: [(f32, f32, usize, f32); 17] = [
    (22.0, -74.0, 0, 0.2), (23.0, -70.0, 0, 0.1), (40.0, -52.0, 1, 1.3), (47.0, -56.0, 1, 1.5), (-36.0, -38.0, 2, 0.4), (-40.0, -34.0, 3, 0.2), (-41.5, -33.0, 3, 0.9), (-37.0, -30.0, 3, 1.4),
    (42.0, 6.0, 0, 1.2), (44.0, 28.0, 2, 0.8), (-46.0, 6.0, 1, 0.3), (-44.0, 30.0, 3, 0.5), (-80.0, 30.0, 0, 1.5), (-78.0, 12.0, 2, 0.1), (30.0, 60.0, 3, 0.3), (84.0, -8.0, 1, 0.1), (-70.0, -30.0, 0, 0.4),
];
/// Pipes for a sewer: u, w, turn.
const PIPES: [(f32, f32, f32); 9] = [(-84.0, -8.0, 0.05), (-84.2, -5.2, 0.0), (-81.0, -7.0, 0.1), (-88.0, -12.0, 0.9), (40.0, 52.0, 1.4), (43.4, 51.4, 1.5), (47.0, 53.0, 1.1), (96.0, 4.0, 0.3), (100.0, 5.0, 0.5)];

/// Where water stands: middle, half sizes.
const PUDDLES: [(f32, f32, f32, f32); 17] = [
    (-72.2, -20.0, 0.9, 3.4), (-87.0, 24.0, 1.0, 3.0), (-60.0, 64.6, 3.4, 1.0), (10.0, 65.0, 4.0, 1.1), (52.0, 66.0, 2.6, 0.9), (72.0, 20.0, 1.0, 3.6), (50.0, -15.6, 3.6, 1.0), (92.0, -14.6, 3.0, 0.9),
    (-6.0, -21.0, 3.0, 1.7), (14.0, -13.0, 2.2, 1.4), (4.0, 40.8, 3.4, 1.9), (-5.0, -45.0, 2.4, 1.2), (-61.0, 10.0, 1.6, 2.6), (60.0, 24.0, 1.8, 2.8), (100.0, -44.0, 3.6, 1.8), (-36.0, 20.0, 3.2, 2.2), (34.0, 18.0, 2.4, 3.0),
];

/// Metres to the nearest building, about.
fn built(q: Vec2) -> f32 {
    let mut d = off(q, TOWER, 23.5, 10.4).min(off(q, LOBBY, 29.0, 13.0)).min(off(q, WINGS[0], 7.2, 26.0)).min(off(q, WINGS[1], 7.2, 26.0)).min(off(q, POOL, 18.8, 10.4)).min(off(q, PARK, 25.0, 24.0)).min(off(q, CRANE, 3.6, 3.6)).min(off(q, WATER, 4.2, 4.2));
    for (u, w, r) in RUBBLE.into_iter().chain(STOCK.map(|s| (s.0, s.1, 3.2))).chain(PIPES.map(|s| (s.0, s.1, 1.8))) {
        d = d.min(off(q, (u, w), r * 1.2, r * 1.2));
    }
    d
}

/// Metres outside of the site.
fn yard(q: Vec2) -> f32 {
    off(q, (-10.0, 2.0), 104.0, 72.0).min(off(q, (94.0, -34.0), 58.0, 36.0))
}

/// Metres outside of the lanes on the site, and from the middle of the nearest.
fn road(q: Vec2) -> (f32, f32) {
    let l = [
        (q.y - 65.0 - 1.6 * (q.x / 27.0).sin(), -92.0, 74.0, q.x),
        (q.x + 87.0 - 1.5 * (q.y / 21.0).sin(), -70.0, 68.0, q.y),
        (q.x - 73.4 - 0.8 * (q.y / 19.0).sin(), -17.0, 67.0, q.y),
        (q.y + 15.0 - 1.0 * (q.x / 24.0).sin(), 34.0, 152.0, q.x),
    ];
    l.into_iter().map(|(o, a, b, t)| ((o.abs() - 2.7).max(a - t).max(t - b), o)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
}

fn cap(_: Vec2) -> f32 {
    f32::MAX
}

fn dig(p: Vec2) -> f32 {
    let q = uw(p);
    if yard(q) > 4.0 {
        return 0.0;
    }
    // the pit of the pool
    let pit = 1.95 * smooth(0.45, 0.05, off(q, POOL, 11.2, 4.8));
    let (out, o) = road(q);
    let rut = if out < 0.0 { 0.07 * smooth(0.6, 0.15, (o.abs() - 1.05).abs()) * smooth(0.0, -0.8, out) } else { 0.0 };
    let wet = PUDDLES.iter().map(|l| smooth(1.25, 0.35, ((q - vec2(l.0, l.1)) / vec2(l.2, l.3)).length())).fold(0.0, f32::max);
    let pool = PUDDLES.iter().map(|l| ((q - vec2(l.0, l.1)) / vec2(l.2, l.3)).length()).fold(9.0, f32::min);
    // nobody levelled what lies between the buildings
    let hump = 0.30 * noise2(q.x / 13.0, q.y / 13.0, 24.0) + 0.10 * noise2(q.x / 3.7, q.y / 3.7, 25.0);
    pit + 0.13 * wet + (rut + hump * smooth(0.0, 1.5, out) * smooth(1.0, 2.4, pool)) * smooth(0.2, 4.0, built(q)) * smooth(4.0, -4.0, yard(q))
}

fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| mix(a[i], b[i], t.clamp(0.0, 1.0)))
}

fn own(p: Vec2) -> Option<Own> {
    let q = uw(p);
    if yard(q) > 7.0 {
        return None;
    }
    let n = |a: f32, k: f32| noise2(p.x / a, p.y / a, k);
    let rough = 0.6 * n(1.8, 31.0) + 0.3 * n(0.6, 32.0);
    let side = yard(q) + 2.2 * rough + 2.4 * n(7.0, 36.0);
    if side > 2.0 {
        return None;
    }
    let much = smooth(2.0, 0.0, side);
    // floors: slabs full of dirt, moss where it rains in
    let floor = off(q, TOWER, 22.6, 8.6).min(off(q, LOBBY, 28.2, 12.2)).min(off(q, WINGS[0], 6.4, 25.4)).min(off(q, WINGS[1], 6.4, 25.4)).min(off(q, POOL, 17.4, 9.0)).min(off(q, PARK, 24.2, 16.2));
    if floor + 0.5 * rough < 0.0 {
        let dirt = smooth(-0.15, 0.45, n(5.0, 41.0) + 0.5 * n(1.5, 42.0));
        let c = blend([178.0, 172.0, 158.0], [142.0, 128.0, 108.0], dirt);
        let moss = smooth(0.40, 0.65, n(3.6, 43.0) + 0.4 * n(0.9, 44.0));
        return Some(Own { kind: if moss > 0.5 { GRASS } else { ASPHALT }, share: if moss > 0.5 { 0.7 * moss } else { 0.9 - 0.75 * dirt }, col: blend(c, [94.0, 102.0, 60.0], moss * 0.8), much: 1.0, short: moss < 0.6 });
    }
    // what miners left: grey shale and yellow clay
    let mut c = blend([128.0, 117.0, 99.0], [146.0, 122.0, 88.0], 0.5 + 0.9 * n(9.0, 38.0) + 0.3 * n(1.4, 39.0));
    let wet = PUDDLES.iter().map(|l| (q - vec2(l.0, l.1)).length() / l.2.max(l.3)).fold(9.0, f32::min);
    let lush = 0.56 + 0.50 * n(12.0, 45.0) + 0.30 * n(3.7, 46.0) + 0.20 * n(1.1, 51.0) + 0.14 * smooth(-10.0, 0.0, yard(q));
    let lush = lush * smooth(0.9, 1.7, wet) * (1.0 - 0.45 * smooth(2.5, 0.3, built(q)));
    let meadow = blend([112.0, 110.0, 72.0], [80.0, 94.0, 52.0], 0.5 + 0.9 * n(2.3, 52.0));
    let (out, o) = road(q);
    if out + 0.9 * rough < 0.0 {
        let rut = smooth(0.75, 0.2, (o.abs() - 1.05).abs() + 0.3 * rough);
        let between = smooth(0.6, 0.1, o.abs() + 0.3 * rough).max(smooth(-0.9, -0.1, out)) * smooth(0.25, 0.7, lush);
        let c = blend(blend(c, [152.0, 141.0, 118.0], 0.6), [108.0, 92.0, 72.0], 0.75 * rut);
        if between * (1.0 - rut) > 0.5 {
            return Some(Own { kind: GRASS, share: smooth(0.5, 0.9, between), col: blend(c, meadow, 0.75 * between), much, short: true });
        }
        return Some(Own { kind: GRAVEL, share: (0.10 + 0.7 * smooth(-0.3, 0.4, n(2.6, 47.0))) * (1.0 - 0.7 * rut) + 0.05, col: c, much, short: true });
    }
    c = blend(c, [88.0, 76.0, 60.0], 0.55 * smooth(1.6, 0.8, wet));
    if lush > 0.5 {
        return Some(Own { kind: GRASS, share: smooth(0.50, 0.95, lush), col: blend(c, meadow, 0.25 + 0.65 * smooth(0.45, 0.95, lush)), much, short: false });
    }
    let gravel = smooth(-0.35, 0.35, n(4.0, 40.0) + 0.4 * n(1.2, 53.0)) * smooth(0.50, 0.25, lush);
    Some(Own { kind: GRAVEL, share: 0.05 + 0.85 * gravel, col: blend(c, meadow, 0.25 * smooth(0.20, 0.5, lush)), much, short: true })
}

fn spec() -> Spec {
    let flat = |(u, w): (f32, f32), a: f32, b: f32, y: f32, rim: f32| { let p = at(u, w); Flat { x: p.x, z: p.y, yaw: TURN, a, b, y, rim, worn: 0.0 } };
    let way = |line: Vec<Vec2>, w: f32| Way { line, w, kind: GRAVEL, col: [156.0, 144.0, 120.0] };
    let p = at(PAD.0, PAD.1);
    Spec {
        name: NAME,
        style: &SHELLS,
        sheet: 1,
        flats: vec![
            // (what was levelled for all of it)
            flat((-8.0, 0.0), 92.0, 62.0, 0.0, 26.0),
            flat((-1.0, -30.0), 32.0, 29.0, FRONT, 9.0),
            flat(WINGS[0], 10.0, 29.0, WING[0], 7.0),
            flat(WINGS[1], 10.0, 31.0, WING[1], 7.0),
            flat(POOL, 21.0, 12.0, BATH, 7.0),
            flat(PARK, 27.0, 25.0, DECK, 9.0),
            // the bank the bridge starts from
            Flat { x: LEAVES.x - 7.0, z: LEAVES.y, yaw: 0.0, a: 6.6, b: 5.2, y: ROAD - 0.03, rim: 10.0, worn: 0.0 },
            flat((PAD.0 - 4.0, PAD.1), 9.0, 7.0, f32::NAN, 8.0),
        ],
        // the haul road along the plateau, from it to the site, out to the bridge
        ways: vec![
            way(vec![vec2(-117.0, -540.0), vec2(-102.0, -352.0), vec2(-94.0, -318.0), vec2(-142.0, -232.0), vec2(-182.0, -152.0), vec2(-222.0, -82.0), vec2(-282.0, -12.0), vec2(-332.0, 88.0), vec2(-412.0, 178.0), vec2(-445.0, 300.0)], 2.8),
            way(vec![vec2(-182.0, -152.0), vec2(-166.0, -96.0), at(-92.0, -92.0), at(-87.0, -66.0)], 2.6),
            way(vec![at(148.0, -15.4), LEAVES - vec2(1.0, 0.0)], 3.0),
        ],
        crags: 0.0,
        crag_at: |_| 0.0,
        treads: 0.0,
        pools: PUDDLES.iter().map(|(u, w, a, b)| { let p = at(*u, *w); [p.x, p.y, *a, *b, -TURN] }).collect(),
        rubble: RUBBLE.iter().map(|(u, w, r)| { let p = at(*u, *w); [p.x, p.y, r * 2.2] }).collect(),
        // the pad, and the swathe they cut for the bridge
        clear: std::iter::once([p.x, p.y, 14.0]).chain((0..9).map(|i| [LEAVES.x - 14.0 + 16.0 * i as f32, LEAVES.y, 15.0])).chain([[LEAVES.x + 34.0, LEAVES.y - 24.0, 14.0], [LEAVES.x + 40.0, LEAVES.y + 26.0, 14.0]]).collect(),
        stones: (0.09, [0.48, 0.44, 0.38]),
        kind: meadow,
        own,
        dig,
        cap,
        firs: 0.0,
        grass: true,
        sharp: (v3(-150.0, -1.0, 4.0), v3(77.0, 62.0, 152.0)),
        around: [[0.13, 0.19, 0.07], [0.27, 0.32, 0.15], [0.42, 0.38, 0.30]],
        bare: 2000.0,
        lakes: vec![],
    }
}

pub(super) fn plan() -> Plan {
    super::scape::plan(make(), vec![], (at(PAD.0, PAD.1), at(PAD.0 - 1.0, PAD.1) - at(PAD.0, PAD.1)))
}

/// Corners and triangles of all of it, a little more than there are.
const ROOM: (usize, usize) = (3_000_000, 1_800_000);

fn tower(k: &mut Kit) {
    let d = |l: usize, s: usize, b: usize| dice(l as i32 * 64 + s as i32 * 16 + b as i32, 901);
    // the stairs, and what was not cast any more
    let slab = |l: usize, i: usize, j: usize| !(i == 0 && j == 1) && !(l == 11 && i > 4) && !(l == 10 && i == 7 && j < 2) && !(l == 7 && i == 5 && j == 1) && !(l == 8 && i == 5 && j == 1);
    let fill = |l: usize, s: usize, b: usize| {
        let p = d(l, s, b);
        match (l, s) {
            (0, 0 | 2) => if b == 4 || p < 0.6 { Fill::Open } else if p < 0.8 { Fill::Broken } else { Fill::Low },
            (0, _) => if b == 1 { Fill::Full } else { Fill::Open },
            (6, _) => if s % 2 == 1 && b == 1 { Fill::Full } else { Fill::Open },
            (9.., _) if p < 0.25 * (l - 7) as f32 => if d(l, s, b + 9) < 0.35 { Fill::Broken } else { Fill::Open },
            (_, 0) => if p < 0.52 { Fill::Wide } else if p < 0.66 { Fill::Door } else if p < 0.80 { Fill::Broken } else { Fill::Open },
            (_, 2) => if p < 0.58 { Fill::Window } else if p < 0.70 { Fill::Full } else if p < 0.82 { Fill::Broken } else { Fill::Open },
            _ => if b == 1 || p < 0.55 { Fill::Full } else { Fill::Window },
        }
    };
    h::frame(k, &Frame { n: (8, 3), e: (5.6, 5.6), floors: &T_FLOORS, slab: &slab, fill: &fill, out: 1.7, clay: false, seed: 3 });
    h::stairs(k, (-22.4 + 0.3, -16.8 - 0.2), (-2.8 + 0.1, 2.8 - 0.1), &T_FLOORS[..11]);
    h::shaft(k, v3(-14.0, 0.0, 0.0), 1.5, &T_FLOORS[..11]);
}

fn lobby(k: &mut Kit) {
    let slab = |l: usize, i: usize, j: usize| if l == 0 { !(j == 1 && (i == 3 || i == 4)) && !(i == 6 && j == 2) && !(i == 0 && j == 0) } else { i >= 1 && i < 4 && j == 0 || i == 1 && j == 1 };
    let fill = |l: usize, s: usize, b: usize| {
        let p = dice(l as i32 * 64 + s as i32 * 16 + b as i32, 902);
        if l == 0 {
            // one flies along the middle and across it
            if s % 2 == 1 && b == 1 || s % 2 == 0 && b == 3 || p < 0.35 { Fill::Open } else if p < 0.55 { Fill::Low } else if p < 0.8 { Fill::Broken } else { Fill::Wide }
        } else if p < 0.5 { Fill::Open } else { Fill::Broken }
    };
    h::frame(k, &Frame { n: (7, 3), e: (8.0, 8.0), floors: &[5.6, 10.4], slab: &slab, fill: &fill, out: 0.0, clay: true, seed: 5 });
}

fn wing(k: &mut Kit, east: bool) {
    // (the frame's x runs to the north there)
    let j0 = if east { 1 } else { 0 };
    let slab = move |l: usize, i: usize, j: usize| !(i == 8 && j == j0) && if east { match i { 0 => false, 1 => l < 1 && j == 0, 2 => l < 2 + j, 3 => l < 4, _ => true } } else { !(l == 4 && i > 6) && !(l == 3 && i == 4 && j == 1) };
    let fill = move |l: usize, s: usize, b: usize| {
        let p = dice(l as i32 * 64 + s as i32 * 16 + b as i32 + if east { 400 } else { 0 }, 903);
        match (l, s) {
            (0, 1 | 3) => Fill::Open,
            (0, _) => if b == 4 || p < 0.35 { Fill::Open } else if p < 0.55 { Fill::Broken } else if p < 0.8 { Fill::Window } else { Fill::Door },
            (_, 1 | 3) => if p < 0.6 { Fill::Full } else { Fill::Window },
            (4, _) if p < 0.4 => Fill::Broken,
            _ => if p < 0.38 { Fill::Window } else if p < 0.62 { Fill::Wide } else if p < 0.74 { Fill::Broken } else if p < 0.84 { Fill::Full } else { Fill::Open },
        }
    };
    h::frame(k, &Frame { n: (9, 2), e: (5.6, 6.2), floors: &W_FLOORS, slab: &slab, fill: &fill, out: if east { 0.0 } else { 1.5 }, clay: true, seed: if east { 7 } else { 9 } });
    let z = if east { (0.1, 6.1) } else { (-6.1, -0.1) };
    h::stairs(k, (19.6 + 0.3, 25.2 - 0.2), z, &W_FLOORS[..if east { 5 } else { 4 }]);
}

fn park(k: &mut Kit) {
    let slab = |l: usize, i: usize, j: usize| !(l == 1 && i == 0 && j == 3);
    let fill = |l: usize, s: usize, b: usize| {
        let p = dice(l as i32 * 64 + s as i32 * 16 + b as i32, 904);
        if l == 0 || s % 2 == 1 && (b == 1 || b == 2) || s == 2 && b == 4 || p < 0.10 { Fill::Open } else { Fill::Low }
    };
    h::frame(k, &Frame { n: (6, 4), e: (8.0, 8.0), floors: &P_FLOORS, slab: &slab, fill: &fill, out: 0.0, clay: false, seed: 11 });
    // up to the first floor along the north side
    k.paint(M::Concrete, h::CAST);
    k.block(v3(9.0, 4.36, -23.0), v3(15.6, 4.585, -16.32), 0.02);
    for (x, z) in [(9.6f32, -22.4f32), (15.0, -22.4), (15.0, -17.4), (9.6, -17.4)] {
        k.block(v3(x - 0.2, -0.8, z - 0.2), v3(x + 0.2, 4.38, z + 0.2), 0.03);
    }
    for (lo, hi) in [(v3(9.0, 4.56, -23.0), v3(15.6, 5.45, -22.8)), (v3(15.4, 4.56, -22.8), v3(15.6, 5.45, -16.6))] {
        k.block(lo, hi, 0.02);
    }
    h::ramp(k, v3(-22.0, -0.04, -20.0), v3(9.05, 4.58, -20.0), 5.6);
}

pub(super) fn make() -> (Vec<f32>, Scene) {
    let mut d = data(NAME);
    let mut s = spec();
    let g = ground(&mut d, &mut s);
    let jobs: Vec<usize> = (0..10).collect();
    let mut kit = Kit::new().gather(ROOM, &jobs, |job| {
        let mut k = Kit::new();
        let put = |k: &mut Kit, (u, w): (f32, f32), y: f32, yaw: f32| k.place(v(u, w, y), TURN + yaw);
        match job {
            0 => {
                k.thing("tower", Kind::Stands, &[]);
                put(&mut k, TOWER, FRONT, 0.0);
                tower(&mut k);
            }
            1 => {
                k.thing("lobby", Kind::Stands, &["rubble"]);
                put(&mut k, LOBBY, FRONT, 0.0);
                lobby(&mut k);
            }
            2 | 3 => {
                let i = job - 2;
                k.thing(format!("wing {i}"), Kind::Stands, &["rubble"]);
                put(&mut k, WINGS[i], WING[i], FRAC_PI_2);
                wing(&mut k, i == 1);
            }
            4 => {
                k.thing("pool hall", Kind::Stands, &["basin"]);
                put(&mut k, POOL, BATH, 0.0);
                h::hall(&mut k, 7, 5.0, 9.4, 6.4, &|i, j| matches!((i, j), (2, 1) | (2, 2) | (3, 1) | (5, 3) | (0, 0)), 13);
                k.thing("basin", Kind::Stands, &["pool hall"]);
                put(&mut k, POOL, BATH, 0.0);
                h::basin(&mut k, 11.0, 4.6, 1.95);
            }
            5 => {
                k.thing("park", Kind::Stands, &[]);
                put(&mut k, PARK, DECK, 0.0);
                park(&mut k);
            }
            6 => {
                k.thing("bridge", Kind::Held, &["pier", "abutment"]);
                k.place(v3(LEAVES.x, ROAD, LEAVES.y), 0.0);
                h::span(&mut k, CAST, 17);
                k.thing("abutment", Kind::Stands, &["bridge"]);
                k.place(v3(LEAVES.x, ROAD, LEAVES.y), 0.0);
                let low = g.at(LEAVES.x + 1.5, LEAVES.y).min(g.at(LEAVES.x + 1.5, LEAVES.y + 5.0)).min(g.at(LEAVES.x + 1.5, LEAVES.y - 5.0)) - ROAD - 1.6;
                k.paint(M::Concrete, h::CAST);
                k.block(v3(-0.9, low, -5.0), v3(1.6, -h::BOX - 0.04, 5.0), 0.05);
                k.block(v3(-0.9, -h::BOX - 0.1, -5.0), v3(-0.05, -0.05, 5.0), 0.05);
                for (i, x) in PIERS.into_iter().enumerate() {
                    k.thing(format!("pier {i}"), Kind::Stands, &["bridge"]);
                    k.place(v3(LEAVES.x + x, ROAD, LEAVES.y), 0.0);
                    h::pier(&mut k, g.at(LEAVES.x + x, LEAVES.y) - ROAD, i as i32);
                }
            }
            7 => {
                k.thing("crane", Kind::Stands, &[]);
                put(&mut k, CRANE, FRONT, 0.0);
                h::crane(&mut k, 56.0, 34.0, 2.5);
                k.thing("water tower", Kind::Stands, &[]);
                let p = at(WATER.0, WATER.1);
                k.place(v3(p.x, g.at(p.x, p.y), p.y), 0.4);
                h::water_tower(&mut k, 31.0);
            }
            8 => {
                for (i, (u, w, r)) in RUBBLE.into_iter().enumerate() {
                    k.thing(format!("rubble {i}"), Kind::Stands, &["wing", "lobby"]);
                    let p = at(u, w);
                    k.place(v3(p.x, g.at(p.x, p.y), p.y), i as f32 * 0.9);
                    h::rubble(&mut k, r, 60 + i as i32);
                }
                for (i, (u, w, what, yaw)) in STOCK.into_iter().enumerate() {
                    k.thing(format!("stock {i}"), Kind::Stands, &[]);
                    let p = at(u, w);
                    k.place(v3(p.x, g.at(p.x, p.y), p.y), TURN + yaw);
                    h::stock(&mut k, what, 30 + i as i32);
                }
                for (i, (u, w, yaw)) in PIPES.into_iter().enumerate() {
                    k.thing(format!("pipe {i}"), Kind::Stands, &[]);
                    let p = at(u, w);
                    k.place(v3(p.x, g.at(p.x, p.y), p.y), TURN + yaw);
                    h::ring(&mut k, 1.25, 2.4, i as i32);
                }
            }
            _ => {
                // huts of the builders and what they drove, left behind
                for (i, (u, w, yaw, col)) in [(-46.0f32, -52.0f32, 0.1f32, [0.36f32, 0.40, 0.42]), (-54.5, -51.0, 0.16, [0.46, 0.42, 0.34])].into_iter().enumerate() {
                    k.thing(format!("hut {i}"), Kind::Stands, &[]);
                    let p = at(u, w);
                    parts::cabin_box(&mut k, v3(p.x, g.at(p.x, p.y), p.y), TURN + yaw, col, true);
                }
                k.thing("lorry", Kind::Stands, &[]);
                let p = at(-70.0, 56.0);
                parts::tipper(&mut k, v3(p.x, g.at(p.x, p.y), p.y), TURN + 0.2, [0.34, 0.22, 0.15], false);
                k.thing("digger", Kind::Stands, &[]);
                let p = at(55.0, -48.0);
                parts::digger(&mut k, v3(p.x, g.at(p.x, p.y), p.y), TURN + 0.8, 0.7, [0.44, 0.30, 0.13]);
            }
        }
        k
    });
    kit.sheet = 1;
    woods(&mut kit, ROOM, &g, &d, &s);
    pioneers(&mut kit, &g);
    kit.end();
    let full = boxes(&kit);
    let (fine, mut scene) = scene(kit, g, &s);
    let hills = scene.grass.take();
    scene.grass = Some(Box::new(move |k, g, lo, side| {
        if let Some(t) = &hills {
            t(k, g, lo, side);
        }
        weeds(k, g, lo, side, &full);
    }));
    (fine, scene)
}

/// Weeds on bare soil, thickest along walls, brambles between them, crumbs of
/// stone.
fn weeds(k: &mut Kit, g: &Ground, lo: Vec2, side: f32, full: &Boxes) {
    const E: f32 = 0.62;
    if yard(uw(lo + side * 0.5)) > side {
        return;
    }
    let n = (side / E).round() as i32;
    let e = side / n as f32;
    let (i0, j0) = ((lo.x / e).round() as i32, (lo.y / e).round() as i32);
    for j in j0..j0 + n {
        for i in i0..i0 + n {
            let s = j.wrapping_mul(4099) + i;
            let d = |c: i32| dice(s, c);
            let p = vec2((i as f32 + d(61)) * e, (j as f32 + d(62)) * e);
            let q = uw(p);
            if yard(q) > 0.0 || k.v.len() > 64_000 {
                continue;
            }
            let Some(o) = own(p) else { continue };
            let (out, off) = road(q);
            let track = out < 0.0 && off.abs() > 0.5 && off.abs() < 1.6;
            let foot = v3(p.x, g.at(p.x, p.y), p.y);
            let grass = o.kind == GRASS;
            let patch = 0.5 + 0.4 * noise2(p.x / 2.9, p.y / 2.9, 71.0) + 0.3 * noise2(p.x / 9.0, p.y / 9.0, 72.0);
            let wall = d(63) < 0.8 && !free(full, foot, 0.75, 0.4);
            let many = if wall { 0.55 } else if track { 0.02 } else if grass { 0.20 } else { 0.05 + 0.42 * smooth(0.45, 0.95, patch) };
            if d(64) > many {
                if !grass && d(65) < 0.20 * patch && free(full, foot, 0.04, 0.2) {
                    let col = [[0.44, 0.42, 0.38], [0.46, 0.38, 0.28], [0.52, 0.50, 0.46]][(d(66) * 2.99) as usize];
                    parts::stone(k, foot, 0.05 + 0.22 * d(67).powi(4), s, col);
                }
                continue;
            }
            if !free(full, foot, 0.10, 0.4) {
                continue;
            }
            let dry = d(68);
            let t = 0.80 + 0.35 * d(69);
            let tint = [mix(0.48, 0.86, dry) * t, mix(0.52, 0.58, dry) * t, mix(0.50, 0.86, dry) * t];
            let z = (0.55 + 0.75 * d(70)) * if wall { 1.35 } else { 1.0 };
            let slope = g.slope(p.x, p.y);
            if wall && d(71) < 0.36 {
                parts::herb(k, foot, (1.5 * z, 1.0 * z), 6, s, slope, [0.44 * t, 0.50 * t, 0.46 * t]);
            } else if d(72) < 0.45 {
                parts::herb(k, foot, (0.46 * z, 0.62 * z), [8, 9, 10, 15, 12][(d(73) * 4.99) as usize], s, slope, tint);
            } else {
                parts::tussock(k, foot, (0.22 * z, 0.32 * z), 9, s, slope, tint);
            }
        }
    }
}

/// Where one flies through gates: nothing grows there.
fn lane(q: Vec2) -> bool {
    // from, to, half width
    [
        ((-46.0f32, -38.4f32), (40.0f32, -38.4f32), 3.6f32),
        ((-46.0, -17.0), (46.0, -17.0), 3.8),
        ((0.0, 0.0), (0.0, 22.0), 7.0),
        ((0.0, -76.0), (0.0, 26.0), 3.8),
        ((-58.9, -32.0), (-58.9, 60.0), 3.6),
        ((58.9, -32.0), (58.9, 60.0), 3.6),
        ((-46.0, 40.0), (46.0, 40.0), 3.8),
        ((62.0, -36.0), (146.0, -36.0), 4.0),
        ((-30.0, 74.0), (-14.0, 74.0), 9.0),
        ((-78.0, 18.0), (78.0, 18.0), 3.2),
    ].iter().any(|(a, b, r)| off_line(&[vec2(a.0, a.1), vec2(b.0, b.1)], q) < *r) || road(q).0 < 1.4
}

/// Birches and poplars that came by themselves, bushes along the walls.
fn pioneers(k: &mut Kit, g: &Ground) {
    k.end();
    let full = boxes(k);
    k.thing("trees of the site", Kind::Grows, &[]);
    let mut done: Vec<Vec2> = Vec::new();
    for i in 0..5200 {
        let d = |c: i32| dice(i, 300 + c);
        let q = vec2(mix(-150.0, 160.0, d(1)), mix(-120.0, 110.0, d(2)));
        let p = at(q.x, q.y);
        let grove = 0.5 + 0.5 * noise2(p.x / 17.0, p.y / 17.0, 61.0) + 0.25 * noise2(p.x / 6.0, p.y / 6.0, 62.0);
        if lane(q) || d(3) > smooth(0.42, 0.85, grove) * 0.7 {
            continue;
        }
        let h = 0.9 + 8.0 * d(4).powi(2) * smooth(0.45, 0.95, grove);
        let foot = v3(p.x, g.at(p.x, p.y), p.y);
        if (q - vec2(PAD.0, PAD.1)).length() < 15.0 || done.iter().any(|o| o.distance(p) < 1.2 + 0.28 * h) || g.slope(p.x, p.y).y < 0.72 || !free(&full, foot, 0.35 + h * 0.16, h) {
            continue;
        }
        done.push(p);
        tree(k, foot, h, 9000 + i, false);
    }
    for i in 0..9000 {
        let d = |c: i32| dice(i, 400 + c);
        let q = vec2(mix(-112.0, 150.0, d(1)), mix(-72.0, 74.0, d(2)));
        let p = at(q.x, q.y);
        let foot = v3(p.x, g.at(p.x, p.y), p.y);
        let h = 0.8 + 1.5 * d(3).powi(2);
        let near = !free(&full, foot, 1.9, 0.6) && free(&full, foot, 0.25 + 0.30 * h, h);
        if !near || lane(q) || PUDDLES.iter().any(|l| ((q - vec2(l.0, l.1)) / vec2(l.2, l.3)).length() < 1.2) || d(4) > 0.25 + 0.7 * noise2(p.x / 7.0, p.y / 7.0, 63.0) || g.slope(p.x, p.y).y < 0.8 || done.iter().any(|o| o.distance(p) < 0.9 + 0.3 * h) {
            continue;
        }
        done.push(p);
        tree(k, foot, h, 14000 + i, false);
    }
}

/// What the courses pass, see route.rs.
#[cfg(test)]
pub fn routes(g: &dyn Fn(f32, f32) -> f32) -> (Vec<super::route::Route>, f32, Option<f32>, &'static str) {
    let p = |u: f32, w: f32, h: f32| { let q = at(u, w); v3(q.x, g(q.x, q.y) + h, q.y) };
    let run = |l: &[&[Vec3]]| std::iter::once(p(PAD.0 - 13.0, PAD.1, 3.4)).chain(l.iter().flat_map(|l| l.iter().copied())).collect::<Vec<_>>();
    let back = |l: &[Vec3]| l.iter().rev().copied().collect::<Vec<_>>();
    // lengthwise below the tower, through the lobby, across both
    let under = [p(-42.0, -38.4, 3.6), p(-22.4, -38.4, 2.7), p(0.0, -38.4, 2.8), p(16.8, -38.4, 2.7), p(36.0, -38.4, 3.8)];
    let hall = [p(-42.0, -17.0, 3.6), p(-24.0, -17.0, 2.8), p(0.0, -17.0, 3.0), p(24.0, -17.0, 2.8), p(42.0, -17.0, 3.6)];
    let cross = [p(0.0, -66.0, 4.0), p(0.0, -49.6, 2.7), p(0.0, -38.4, 2.7), p(0.0, -25.0, 2.8), p(0.0, -9.0, 2.8), p(0.0, 9.0, 4.0)];
    let wing = |u: f32| [p(u, -22.0, 3.8), p(u, -4.4, 2.5), p(u, 18.0, 2.6), p(u, 40.4, 2.5), p(u, 56.0, 3.8)];
    let (west, east) = (wing(-58.9), wing(58.9));
    let pool = [p(-34.0, 40.0, 3.8), p(-17.8, 40.0, 2.5), v(0.0, 40.0, BATH + 2.8), p(17.8, 40.0, 2.5), p(34.0, 40.0, 3.8)];
    let cars = [p(64.0, -36.0, 3.6), p(76.0, -36.0, 2.5), p(100.0, -36.0, 2.6), p(124.0, -36.0, 2.5), p(138.0, -36.0, 4.0)];
    let up = [p(62.0, -36.0, 8.0), v(76.0, -36.0, DECK + 7.1), v(100.0, -36.0, DECK + 7.1), v(124.0, -36.0, DECK + 7.1), p(140.0, -36.0, 8.0)];
    // through the storey without walls, half way up the tower
    let sky = [v(0.0, -78.0, FRONT + 26.6), v(0.0, -53.0, FRONT + 27.2), v(0.0, -35.0, FRONT + 27.2), v(0.0, -8.0, FRONT + 25.0)];
    let ring = |c: (f32, f32), r: f32, from: f32, n: usize, y0: f32, y1: f32| (0..=n).map(|i| { let a = from + FRAC_PI_2 * i as f32; v(c.0 + r * a.cos(), c.1 + r * a.sin(), mix(y0, y1, i as f32 / n as f32)) }).collect::<Vec<_>>();
    // below the road of the bridge, between its piers
    let b = |x: f32, z: f32, y: f32| v3(LEAVES.x + x, y, LEAVES.y + z);
    let arch = [b(20.0, -40.0, 0.0), b(39.0, -22.0, -8.0), b(41.0, 0.0, -9.0), b(41.0, 24.0, -7.0)];
    let list: Vec<(&str, Vec<Vec3>)> = vec![
        ("RoughcastRally", run(&[&[p(-52.0, 68.0, 4.0)], &back(&west), &[p(-50.0, -36.0, 4.0)], &under[1..], &[p(54.0, -38.0, 4.0)], &cars[1..], &[p(146.0, -18.0, 5.0), p(118.0, -12.0, 5.0), p(92.0, -14.0, 4.4), p(72.0, -20.0, 4.6), p(62.0, -27.0, 4.4), p(58.9, -16.0, 3.6)], &east[1..], &[p(46.0, 50.0, 4.0)], &back(&pool)[1..]])),
        ("HalfBuiltHustle", run(&[&[p(-44.0, 58.0, 4.0)], &pool[..], &[p(46.0, 28.0, 4.4), p(46.0, 0.0, 4.4)], &back(&hall)[..], &[p(-54.0, -26.0, 4.6)], &under[..], &[p(48.0, -28.0, 4.4), p(46.0, -4.0, 4.4)]])),
        ("BridgeToNowhere", run(&[&[p(-46.0, 54.0, 4.4), p(-34.0, 20.0, 4.4), p(-6.0, 12.0, 4.4), p(30.0, 6.0, 4.4), p(62.0, -14.0, 5.0), p(92.0, -14.0, 5.0), p(124.0, -14.0, 5.0)], &[b(-16.0, 0.0, 4.6), b(12.0, 0.0, 4.6), b(40.0, 0.0, 4.6), b(72.0, 2.0, 4.0), b(92.0, 22.0, -2.0), b(72.0, 42.0, -4.0), b(48.0, 22.0, -8.0), b(41.0, 0.0, -9.0), b(34.0, -24.0, -5.0), b(8.0, -44.0, 4.0)], &[p(108.0, -72.0, 7.0), p(66.0, -66.0, 7.0), p(50.0, -36.0, 5.0), p(48.0, -4.0, 4.4), p(42.0, 26.0, 4.4)], &back(&pool)[1..]])),
        ("TopStorey", run(&[&[p(-48.0, 62.0, 6.0), p(-76.0, 48.0, 10.0), p(-86.0, 10.0, 16.0), p(-78.0, -30.0, 21.0), p(-56.0, -66.0, 25.0), p(-22.0, -88.0, 27.0)], &sky, &[p(4.0, 20.0, 18.0), p(30.0, 34.0, 11.0), p(46.0, 14.0, 7.0), p(46.0, -14.0, 7.0), p(52.0, -34.0, 7.6)], &up[1..], &[p(146.0, -14.0, 7.0), p(112.0, -10.0, 5.0), p(84.0, -2.0, 5.0), p(74.0, 30.0, 4.6), p(66.0, 58.0, 4.6), p(30.0, 64.0, 4.4)]])),
        ("CorridorWest", run(&[&[p(-52.0, 68.0, 4.0)], &back(&west)])),
        ("LobbyCheckIn", run(&[&[p(-46.0, 58.0, 4.4), p(-44.0, 20.0, 4.4), p(-47.0, -6.0, 4.4)], &hall[1..]])),
        ("DeepEnd", run(&[&[p(-46.0, 58.0, 4.0)], &pool, &[p(44.0, 58.0, 4.4), p(16.0, 66.0, 4.0)]])),
        ("SkyLobby", run(&[&[p(-48.0, 62.0, 6.0), p(-76.0, 48.0, 10.0), p(-86.0, 10.0, 16.0), p(-78.0, -30.0, 21.0), p(-56.0, -66.0, 25.0), p(-22.0, -88.0, 27.0)], &sky])),
        ("LevelTwoPlease", run(&[&[p(-46.0, 52.0, 5.0), p(-30.0, 20.0, 5.0), p(10.0, 10.0, 5.0), p(44.0, -4.0, 6.0), p(50.0, -30.0, 7.4)], &up[1..], &[p(150.0, -14.0, 7.0)]])),
        ("ParkingFine", run(&[&[p(-46.0, 52.0, 5.0), p(-30.0, 20.0, 5.0), p(10.0, 10.0, 5.0), p(44.0, -4.0, 4.6), p(50.0, -30.0, 4.0)], &cars[1..], &[p(144.0, -16.0, 5.0), p(112.0, -14.0, 4.4), p(84.0, -14.0, 4.4)]])),
        ("CraneOperator", run(&[&[p(-50.0, 56.0, 6.0), p(-40.0, 20.0, 14.0), p(-34.0, -14.0, 24.0), p(-44.0, -60.0, 34.0), p(-10.0, -84.0, 38.0)], &ring(CRANE, 13.0, -FRAC_PI_2, 5, 40.0, 48.0)])),
        ("WaterTowerWaltz", run(&[&[p(-52.0, 60.0, 5.0), p(-80.0, 36.0, 7.0), p(-84.0, -10.0, 10.0)], &ring(WATER, 14.0, 0.0, 7, 12.0, 28.0), &[p(-72.0, -58.0, 20.0), p(-46.0, -40.0, 12.0), p(-42.0, -10.0, 7.0)]])),
        ("UnderTheDeck", run(&[&[p(-46.0, 54.0, 4.4), p(-34.0, 20.0, 4.4), p(4.0, 11.0, 5.0), p(44.0, -4.0, 5.0), p(62.0, -58.0, 7.0), p(92.0, -72.0, 7.0), p(124.0, -72.0, 6.0)], &arch])),
        ("GroundFloorTour", run(&[&[p(-46.0, 58.0, 4.4), p(-44.0, 14.0, 4.4), p(-52.0, -27.0, 4.4)], &under[..], &[p(46.0, -26.0, 4.4)], &back(&hall)[1..]])),
        ("ServiceEntrance", run(&[&[p(-52.0, 60.0, 5.0), p(-46.0, 26.0, 5.0), p(-42.0, -20.0, 5.0), p(-39.0, -47.0, 5.2), p(-32.0, -72.0, 5.2), p(-10.0, -79.0, 5.0)], &cross[..]])),
        ("InspectionRound", run(&[&[p(-58.0, 64.0, 4.4), p(-86.0, 44.0, 4.4), p(-86.0, 0.0, 4.4), p(-72.0, -36.0, 4.6), p(-44.0, -46.0, 4.6), p(-43.0, -6.0, 4.4), p(-34.0, 22.0, 4.4), p(4.0, 14.0, 4.4), p(40.0, 14.0, 4.4), p(44.0, 48.0, 4.4), p(22.0, 64.0, 4.0)]])),
    ];
    (list, 13.0, None, "src/places/ridge_courses.in")
}

#[test]
#[ignore]
fn bake_ridge() {
    crate::look::shade::bake(&make().1, &std::env::var("LIGHT").expect("LIGHT: where to write"));
}

/// Nothing clips, floats or flickers.
#[test]
fn built_well() {
    let (_, s) = make();
    // (its depth along the sun is stored in a byte)
    let deep = (super::sun(NAME).unwrap().normalize().abs() * (s.sharp.1 - s.sharp.0)).element_sum();
    assert!(deep < 250.0, "{deep} m");
    let f = crate::look::check::faults(&s.kit, |x, z| s.ground.at(x, z));
    assert!(f.is_empty(), "{} faults:\n{}", f.len(), f.join("\n"));
}

#[cfg(test)]
pub fn probes() -> (Vec<(Vec3, Vec3)>, Vec<Vec3>) {
    let open = vec![
        // below the tower, through the lobby, along both wings, through the pool, between the cars
        (v(-24.0, -38.4, FRONT + 2.8), v(20.0, -38.4, FRONT + 2.8)),
        (v(-30.0, -17.0, FRONT + 2.8), v(30.0, -17.0, FRONT + 2.8)),
        (v(-58.9, -8.0, WING[0] + 2.6), v(-58.9, 44.0, WING[0] + 2.6)),
        (v(-19.0, 40.0, BATH + 2.6), v(19.0, 40.0, BATH + 2.6)),
        (v(74.0, -36.0, DECK + 2.6), v(126.0, -36.0, DECK + 2.6)),
        (v(0.0, -56.0, FRONT + 27.2), v(0.0, -33.0, FRONT + 27.2)),
    ];
    (open, vec![v(0.0, 20.0, -3.0), v3(LEAVES.x + 10.0, ROAD - 1.0, LEAVES.y)])
}
