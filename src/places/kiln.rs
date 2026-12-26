//! A cement works in a dry valley of golden hills, with its quarry behind it.
//! The ground is surveyed (open data of USGS, tools/look_fetch_us.py,
//! tools/look_land.py, docs/PLACES.md); the works are made up.
use super::scape::*;
use super::*;
#[cfg(target_arch = "wasm32")]
use crate::platform::std;
use crate::look::cement::{self as c, Shed, Storeys};
use crate::look::kit::{v3, Kind, Kit, Mat as M};
use crate::look::parts::{self, dice};
use crate::look::{Ground, Scene, ASPHALT, CLIFF, GRASS, GRAVEL, KILNS};
use std::f32::consts::FRAC_PI_2;

const NAME: &str = "DryKiln";

pub const COURSES: &[Course] = &include!("kiln_courses.in");

/// The works lie along the wash: u runs down the valley to the north-east, w
/// across it, away from the hill with the quarry.
const TURN: f32 = 0.37;
/// Levels of the yard and of the quarry's floor.
const YARD: f32 = 0.0;
const PIT: f32 = 5.0;

const TOWER: (f32, f32) = (30.0, -50.0);
/// The kiln: from where to where along u, its piers from its start.
const KILN: (f32, f32) = (38.6, 62.0);
const PIERS: [f32; 3] = [10.0, 31.0, 52.0];
const COOLER: (f32, f32) = (109.0, -50.0);
const MEAL: (f32, f32) = (4.0, -52.0);
const MILL: (f32, f32) = (14.0, -82.0);
const STORE: (f32, f32) = (74.0, -81.0);
const FILTER: (f32, f32) = (34.0, -26.0);
const STACK: (f32, f32) = (10.0, -26.0);
const CLINKER: (f32, f32) = (141.0, -74.0);
const GRIND: (f32, f32) = (64.0, -22.0);
/// Silos for cement, in a row along u.
const SILOS: [f32; 4] = [93.0, 104.5, 116.0, 127.5];
const ROW: f32 = -22.0;
const SHOP: (f32, f32) = (-18.0, -22.0);
const CRUSHER: (f32, f32) = (150.0, -111.0);
/// Where the wall below the quarry stands.
const EDGE: f32 = 154.8;

const PAD: (f32, f32) = (-6.0, -36.5);

fn at(u: f32, w: f32) -> Vec2 {
    let (s, c) = TURN.sin_cos();
    vec2(u * c + w * s, w * c - u * s)
}

fn v(u: f32, w: f32, y: f32) -> Vec3 {
    let p = at(u, w);
    v3(p.x, y, p.y)
}

/// u and w of a place on the map.
fn uw(p: Vec2) -> Vec2 {
    let (s, c) = TURN.sin_cos();
    vec2(p.x * c - p.y * s, p.x * s + p.y * c)
}

/// Metres outside of a box around c.
fn off(q: Vec2, c: (f32, f32), a: f32, b: f32) -> f32 {
    ((q.x - c.0).abs() - a).max((q.y - c.1).abs() - b)
}

/// Metres outside of the quarry's floor; its edge is as they blasted it.
fn pit(q: Vec2) -> f32 {
    let d = (q - vec2(196.0, -140.0)) / vec2(38.0, 27.0);
    let l = d.length();
    let a = d.y.atan2(d.x);
    let edge = 1.0 + 0.10 * noise2(a.cos() * 2.4, a.sin() * 2.4, 3.0) + 0.035 * noise2(a.cos() * 8.0, a.sin() * 8.0, 4.0);
    (l - edge) * 30.0
}

/// The ground before the wall stays low, and the quarry goes into the hill by
/// benches.
fn cap(p: Vec2) -> f32 {
    let q = uw(p);
    // (far off nothing is dug)
    if off(q, (170.0, -112.0), 160.0, 160.0) > 0.0 {
        return f32::MAX;
    }
    let wall = if q.x < EDGE + 0.4 && q.x > 100.0 {
        let e = (-125.0 - q.y).max(q.y + 97.0).max(138.0 - q.x).max(0.0);
        YARD + e * 0.55
    } else {
        f32::MAX
    };
    let d = pit(q);
    // floor, face, bench, face
    let y = PIT + 7.5 * smooth(0.0, 2.6, d) + 9.5 * smooth(9.0, 12.0, d);
    let y = if d > 12.0 { y + (d - 12.0) * 1.5 } else { y };
    (y + heap(q)).min(wall)
}

/// Heaps of stone: middle, half sizes, height, what they are of.
const HEAPS: [(f32, f32, f32, f32, f32, u8); 6] = [
    (78.0, -86.3, 24.0, 5.6, 4.6, 0),
    (133.0, -100.5, 7.0, 5.5, 3.6, 0),
    (178.0, -159.0, 11.0, 6.0, 4.2, 1),
    (223.0, -130.0, 7.0, 6.0, 4.4, 1),
    (-20.0, -86.0, 9.0, 7.0, 3.8, 2),
    (-6.0, -92.0, 7.0, 5.5, 3.0, 2),
];

fn heap(q: Vec2) -> f32 {
    HEAPS.iter().map(|(u, w, a, b, h, _)| {
        let d = (q - vec2(*u, *w)).abs();
        // a ridge with round ends, as steep as stone lies
        let e = (vec2((d.x - (a - b).max(0.0)).max(0.0), d.y).length() / b).min(1.0);
        if e >= 1.0 {
            return 0.0;
        }
        let r = 0.10 * noise2(q.x / 2.6, q.y / 2.6, 61.0) + 0.05 * noise2(q.x / 0.8, q.y / 0.8, 62.0);
        (h * (1.0 - e + r * smooth(1.0, 0.8, e))).max(0.0)
    }).fold(0.0, f32::max)
}

fn dig(p: Vec2) -> f32 {
    let q = uw(p);
    if off(q, (62.0, -56.0), 101.0, 53.0) > 0.0 {
        return -heap(q);
    }
    let (out, o) = road(q);
    let rut = if out < 0.0 { 0.045 * smooth(0.6, 0.15, (o.abs() - 1.1).abs()) * smooth(0.0, -0.7, out) } else { 0.0 };
    let rough = if yard(q) < 0.0 { 0.06 * (0.5 + noise2(q.x / 3.4, q.y / 3.4, 25.0)).max(0.0) } else { 0.0 };
    (rut + rough) * smooth(0.0, 0.8, built(q)) - heap(q)
}

/// Metres to the nearest building, about.
fn built(q: Vec2) -> f32 {
    let mut d = off(q, TOWER, 10.6, 9.6).min(off(q, (KILN.0 + 31.0, -50.0), 31.0, 5.6)).min(off(q, COOLER, 11.0, 9.5)).min(off(q, MEAL, 7.4, 9.6)).min(off(q, MILL, 8.2, 8.2)).min(off(q, STORE, 37.0, 13.0)).min(off(q, FILTER, 9.8, 4.4)).min(off(q, STACK, 3.4, 3.4)).min(off(q, CLINKER, 10.0, 10.0)).min(off(q, GRIND, 17.0, 9.0)).min(off(q, (110.0, ROW), 27.0, 8.6)).min(off(q, SHOP, 13.0, 9.0)).min(off(q, CRUSHER, 5.5, 5.5));
    for (u, w, a, b, _, _) in HEAPS {
        d = d.min(off(q, (u, w), a, b));
    }
    d
}

/// Metres outside of the yard.
fn yard(q: Vec2) -> f32 {
    off(q, (62.0, -56.0), 97.0, 49.0)
}

/// Metres outside of the roads through the works, and from the middle of the
/// nearest one.
fn road(q: Vec2) -> (f32, f32) {
    let l = [
        // before the silos, between kiln and store, across at the west end
        ((q.y + 36.8).abs() - 3.4, q.y + 36.8, -34.0, 160.0, q.x),
        ((q.y + 63.0).abs() - 3.2, q.y + 63.0, 18.0, 126.0, q.x),
        ((q.x + 9.5 + 1.2 * (q.y / 14.0).sin()).abs() - 3.0, q.x + 9.5 + 1.2 * (q.y / 14.0).sin(), -98.0, -12.0, q.y),
        ((q.x - 125.5 - 1.5 * (q.y / 11.0).sin()).abs() - 3.2, q.x - 125.5 - 1.5 * (q.y / 11.0).sin(), -92.0, -36.0, q.y),
        ((q.y - ROW).abs() - 2.4, q.y - ROW, 80.0, 156.0, q.x),
    ];
    l.into_iter().map(|(d, o, a, b, t)| (d.max(a - t).max(t - b), o)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
}

fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| mix(a[i], b[i], t.clamp(0.0, 1.0)))
}

fn own(p: Vec2) -> Option<Own> {
    let q = uw(p);
    if yard(q) > 8.0 && off(q, (196.0, -140.0), 90.0, 80.0) > 0.0 {
        return None;
    }
    let n = |a: f32, k: f32| noise2(p.x / a, p.y / a, k);
    let rough = 0.6 * n(1.8, 31.0) + 0.3 * n(0.6, 32.0);
    // heaps: pale stone, coarse and fine by turns, runs down their sides
    let h = heap(q);
    if h > 0.12 {
        let kind = HEAPS.iter().min_by(|a, b| off(q, (a.0, a.1), a.2, a.3).total_cmp(&off(q, (b.0, b.1), b.2, b.3))).unwrap().5;
        let c = [[178.0, 170.0, 154.0], [170.0, 158.0, 138.0], [150.0, 122.0, 96.0]][kind as usize];
        let c = blend(c, c.map(|c| c * 0.80), 0.5 + 0.7 * n(2.2, 33.0) + 0.5 * n(0.7, 34.0));
        return Some(Own { kind: GRAVEL, share: 0.25 + 0.5 * smooth(-0.3, 0.4, n(1.5, 35.0)), col: c, much: 1.0, short: true });
    }
    let d = pit(q) + 0.8 * rough;
    if d < 40.0 && d > -40.0 && q.x > EDGE {
        let slope = d > 0.0 && d < 3.2 || d > 8.6 && d < 12.6;
        let top = smooth(12.6, 18.0, d + 2.0 * n(5.0, 36.0));
        if top < 1.0 {
            // stone in beds, stained by the soil above
            let bed = 0.5 + 0.5 * noise2(cap(p) / 0.9, q.x / 60.0, 37.0);
            let c = if slope { blend([184.0, 172.0, 148.0], [150.0, 128.0, 100.0], bed) } else { blend([176.0, 166.0, 146.0], [150.0, 138.0, 118.0], 0.5 + 0.8 * n(6.0, 38.0) + 0.4 * n(1.3, 39.0)) };
            let track = d < -2.0 && (q.y + 128.0 + 8.0 * (q.x / 18.0).sin()).abs() < 3.4;
            let c = if track { blend(c, [190.0, 181.0, 162.0], 0.6) } else { c };
            return Some(Own { kind: if slope { CLIFF } else { GRAVEL }, share: if slope { 1.0 } else if track { 0.12 } else { 0.10 + 0.6 * smooth(-0.3, 0.5, n(3.1, 40.0)) }, col: c, much: 1.0 - top, short: top < 0.5 });
        }
    }
    let o = yard(q) + 1.8 * rough + 2.2 * n(7.0, 41.0);
    if o > 2.5 {
        return None;
    }
    let much = smooth(2.5, 0.0, o);
    // cement dust lies over all of it: pale, darker where oil and tyres were
    let near = |c: (f32, f32), r: f32| smooth(r, r * 0.35, (q - vec2(c.0, c.1)).length() + 4.0 * n(5.0, 42.0));
    let dust = near((110.0, ROW), 30.0).max(near(MEAL, 17.0)).max(near(GRIND, 24.0)).max(near(FILTER, 18.0));
    let stone = near((112.0, -86.0), 22.0).max(near(CRUSHER, 18.0));
    let mut c = blend([160.0, 143.0, 116.0], [136.0, 120.0, 98.0], 0.5 + 0.8 * n(9.0, 43.0) + 0.4 * n(1.6, 44.0));
    c = blend(c, [184.0, 178.0, 164.0], 0.65 * dust);
    c = blend(c, [184.0, 172.0, 148.0], 0.6 * stone);
    let (out, m) = road(q);
    let (inside, slabs) = {
        let sheds = off(q, STORE, 34.0, 11.6).min(off(q, GRIND, 15.0, 7.5)).min(off(q, SHOP, 10.4, 6.6)).min(off(q, COOLER, 10.0, 8.6)).min(off(q, TOWER, 9.6, 8.2)).min(off(q, MILL, 7.2, 7.2));
        (sheds < 0.0, sheds < 1.6 + 0.5 * rough || off(q, (110.0, ROW), 27.0, 6.6) < 0.6 * rough)
    };
    if out + 0.7 * rough < 0.0 || slabs {
        // slabs of concrete: joints full of dirt, tracks of tyres, spills
        let grime = smooth(-0.3, 0.5, n(4.4, 45.0) + 0.5 * n(1.1, 46.0));
        let tyre = if out < 0.0 { smooth(0.7, 0.2, (m.abs() - 1.1).abs() + 0.25 * rough) } else { 0.0 };
        let edge = if inside { 0.0 } else { smooth(-1.3, 0.0, out.min(0.0) + 0.7 * rough) * (out < 0.6) as i32 as f32 };
        let mut col = blend([168.0, 162.0, 149.0], [138.0, 127.0, 110.0], grime);
        col = blend(col, [120.0, 113.0, 102.0], 0.55 * tyre);
        col = blend(col, [186.0, 180.0, 167.0], 0.55 * dust * (1.0 - tyre));
        let oil = smooth(0.52, 0.68, n(2.3, 47.0) + 0.3 * n(0.7, 48.0));
        col = blend(col, [84.0, 78.0, 70.0], 0.55 * oil);
        return Some(Own { kind: ASPHALT, share: ((0.92 - 0.55 * grime) * (1.0 - 0.8 * edge)).max(0.05), col: blend(col, c, edge * 0.8), much, short: true });
    }
    // dry weeds stand where nobody drives
    let calm = smooth(0.6, 3.0, out + rough) * smooth(-0.1, 0.45, 0.8 * n(11.0, 49.0) + 0.5 * n(3.0, 50.0) + 0.3 * n(1.0, 51.0) + 0.35 * smooth(-14.0, 0.0, yard(q))) * (1.0 - stone);
    if calm > 0.5 {
        return Some(Own { kind: GRASS, share: smooth(0.4, 1.0, calm), col: blend(c, [158.0, 138.0, 92.0], 0.7 * calm), much, short: false });
    }
    let gravel = smooth(-0.35, 0.4, n(4.0, 52.0) + 0.4 * n(1.2, 53.0)).max(stone);
    Some(Own { kind: GRAVEL, share: 0.05 + 0.75 * gravel, col: c, much, short: true })
}

/// Straw on the hills, pale stone where it is steep or bleached.
fn golden(c: [f32; 3], steep: f32, p: Vec2) -> (u8, f32) {
    if steep > 1.45 {
        return (CLIFF, 1.0);
    }
    let warm = smooth(8.0, 34.0, c[0] - c[2]);
    let v = 0.5 + 0.5 * noise2(p.x / 14.0, p.y / 14.0, 21.0) + 0.25 * noise2(p.x / 4.0, p.y / 4.0, 22.0);
    let grass = warm * smooth(0.05, 0.55, v + 0.25);
    if grass > 0.4 { (GRASS, grass) } else { (GRAVEL, 0.05 + 0.6 * smooth(0.5, 0.1, v)) }
}

fn spec() -> Spec {
    let flat = |(u, w): (f32, f32), a: f32, b: f32, y: f32, rim: f32| { let p = at(u, w); Flat { x: p.x, z: p.y, yaw: TURN, a, b, y, rim, worn: 0.0 } };
    let line = |l: &[(f32, f32)]| l.iter().map(|p| at(p.0, p.1)).collect::<Vec<_>>();
    let way = |l: &[(f32, f32)], w: f32| Way { line: line(l), w, kind: GRAVEL, col: [172.0, 158.0, 132.0] };
    let p = at(PAD.0, PAD.1);
    Spec {
        name: NAME,
        style: &KILNS,
        sheet: 1,
        flats: vec![flat((62.0, -56.0), 97.0, 49.0, YARD, 22.0), flat((172.0, -128.0), 15.0, 22.0, PIT, 9.0)],
        // up the valley, down the valley, and up into the quarry
        ways: vec![
            way(&[(-36.0, -36.8), (-70.0, -34.0), (-110.0, -20.0), (-170.0, 0.0), (-260.0, 14.0), (-420.0, 8.0)], 2.8),
            way(&[(161.0, -36.8), (190.0, -34.0), (240.0, -20.0), (320.0, -22.0), (460.0, -30.0)], 2.8),
            way(&[(158.0, -52.0), (178.0, -66.0), (190.0, -84.0), (188.0, -100.0), (180.0, -114.0)], 3.2),
        ],
        crags: 0.9,
        crag_at: |p| { let q = uw(p); let d = pit(q); if q.x > EDGE + 3.0 && d > -2.0 && d < 14.0 { 1.0 } else { 0.35 * smooth(4.0, 30.0, yard(q)) } },
        treads: 0.0,
        pools: vec![],
        rubble: vec![],
        clear: vec![[p.x, p.y, 14.0]],
        stones: (0.12, [0.62, 0.56, 0.46]),
        kind: golden,
        own,
        dig,
        cap,
        firs: 0.0,
        grass: true,
        sharp: (v3(-60.0, 0.0, -160.0), v3(170.0, 62.0, 20.0)),
        around: [[0.25, 0.24, 0.14], [0.52, 0.44, 0.28], [0.56, 0.50, 0.40]],
        bare: 900.0,
        lakes: vec![],
    }
}

pub(super) fn plan() -> Plan {
    super::scape::plan(make(), vec![], (at(PAD.0, PAD.1), at(-1.0, 0.0)))
}

/// Corners and triangles of all of it, a little more than there are.
const ROOM: (usize, usize) = (3_000_000, 1_800_000);

/// Colours of the sheets: sand, faded green, faded blue.
const SAND: [f32; 3] = [0.56, 0.52, 0.44];
const SAGE: [f32; 3] = [0.42, 0.47, 0.41];
const PALE: [f32; 3] = [0.55, 0.57, 0.56];

pub(super) fn make() -> (Vec<f32>, Scene) {
    let mut d = data(NAME);
    let mut s = spec();
    let g = ground(&mut d, &mut s);
    let up = |x: f32, z: f32| g.at(x, z);
    let jobs: Vec<usize> = (0..11).collect();
    let mut kit = Kit::new().gather(ROOM, &jobs, |job| {
        let mut k = Kit::new();
        let put = |k: &mut Kit, (u, w): (f32, f32), y: f32, yaw: f32| k.place(v(u, w, y), TURN + yaw);
        match job {
            0 => {
                k.thing("tower", Kind::Stands, &["filter"]);
                put(&mut k, TOWER, YARD, 0.0);
                c::tower(&mut k);
            }
            1 => {
                k.thing("kiln", Kind::Stands, &["tower", "cooler"]);
                put(&mut k, (KILN.0, TOWER.1), YARD, 0.0);
                c::kiln(&mut k, c::INLET, KILN.1, &PIERS);
                k.thing("cooler", Kind::Stands, &[]);
                put(&mut k, COOLER, YARD, 0.0);
                c::storeys(&mut k, &Storeys { a: 9.0, b: 7.6, n: (2, 1), floors: &[7.2, 16.4], clad: &[1], col: PALE, heavy: true, holes: &[(3, 0.0, 2.6)], seed: 21 });
                // the cooler itself, and where clinker falls out of it
                k.paint(M::Metal, [0.36, 0.38, 0.36]);
                k.wear = 0.55;
                k.block(v3(-8.0, 0.4, -5.6), v3(10.4, 4.0, -1.8), 0.06);
                k.block(v3(8.6, 2.7, -7.0), v3(12.4, 6.1, -2.2), 0.05);
                k.paint(M::Concrete, c::CEMENT);
                k.block(v3(-8.3, -0.5, -5.9), v3(10.7, 0.42, -1.5), 0.04);
                for i in 0..4 {
                    let x = -6.6 + 3.6 * i as f32;
                    k.paint(M::Metal, [0.20, 0.32, 0.40]);
                    k.wear = 0.35;
                    k.tube(v3(x, 1.5, -5.6), v3(x, 1.5, -6.5), 0.75, 18);
                }
            }
            2 => {
                k.thing("raw mill", Kind::Stands, &[]);
                put(&mut k, MILL, YARD, 0.0);
                c::storeys(&mut k, &Storeys { a: 7.0, b: 7.0, n: (2, 2), floors: &[12.5, 19.0, 25.0], clad: &[1, 2], col: SAGE, heavy: false, holes: &[], seed: 33 });
                c::mill(&mut k);
                k.thing("meal silo", Kind::Stands, &["raw mill"]);
                put(&mut k, MEAL, YARD, 0.0);
                c::silo(&mut k, 6.4, 0.0, 38.0, 4);
                c::lift(&mut k, v3(0.0, 0.0, -7.6), 40.2, PALE);
                c::duct(&mut k, &[v3(10.0, 14.6, -30.0 + 6.4), v3(10.0, 14.6, -15.0), v3(1.0, 9.0, -8.1)], 0.42, [0.5, 0.5, 0.48]);
                c::duct(&mut k, &[v3(0.0, 41.4, -7.2), v3(0.0, 41.4, -4.0), v3(0.0, 37.9, -2.0)], 0.40, [0.5, 0.5, 0.48]);
                k.thing("stack", Kind::Stands, &[]);
                put(&mut k, STACK, YARD, 0.0);
                c::stack(&mut k, 62.0, 2.1);
                k.thing("filter", Kind::Stands, &["stack"]);
                put(&mut k, FILTER, YARD, 0.0);
                c::filter(&mut k);
                c::duct(&mut k, &[v3(-8.9, 11.0, 0.0), v3(STACK.0 - FILTER.0 + 1.2, 11.0, 0.0)], 1.02, [0.56, 0.555, 0.53]);
                k.thing("meal lift", Kind::Stands, &["tower", "meal silo"]);
                put(&mut k, (TOWER.0 - 11.4, TOWER.1 - 5.4), YARD, FRAC_PI_2);
                c::lift(&mut k, v3(0.0, 0.0, 0.0), 57.0, SAND);
            }
            3 => {
                k.thing("store", Kind::Stands, &[]);
                put(&mut k, STORE, YARD, 0.0);
                c::shed(&mut k, &Shed { a: 12.0, bays: 10, bay: 6.8, kerb: 2.6, eaves: 8.6, ridge: 15.8, gate: (10.0, 7.6), open: [true, false], hatch: Some(11.5), col: SAGE, seed: 41 });
            }
            4 => {
                k.thing("grinding hall", Kind::Stands, &[]);
                put(&mut k, GRIND, YARD, 0.0);
                c::shed(&mut k, &Shed { a: 7.8, bays: 5, bay: 6.0, kerb: 1.4, eaves: 9.4, ridge: 12.4, gate: (5.6, 6.0), open: [false, false], hatch: None, col: SAND, seed: 43 });
                k.thing("workshop", Kind::Stands, &[]);
                put(&mut k, SHOP, YARD, 0.0);
                c::shed(&mut k, &Shed { a: 7.0, bays: 4, bay: 5.2, kerb: 1.2, eaves: 6.4, ridge: 8.6, gate: (5.4, 5.0), open: [false, true], hatch: None, col: PALE, seed: 44 });
            }
            5 | 6 => {
                for (i, u) in SILOS.iter().enumerate().skip((job - 5) * 2).take(2) {
                    k.thing(format!("cement silo {i}"), Kind::Stands, &[]);
                    put(&mut k, (*u, ROW), YARD, 0.0);
                    c::silo(&mut k, 5.2, 7.0, 27.0, 50 + i as i32);
                }
            }
            7 => {
                // cement goes up beside the row and along the heads
                k.thing("heads", Kind::Held, &["cement silo", "cement lift"]);
                put(&mut k, (110.25, ROW), YARD, 0.0);
                c::head(&mut k, 22.4, 1.6, 27.0, 3.4, SAND, 61, None);
                k.thing("cement lift", Kind::Stands, &[]);
                put(&mut k, (86.4, ROW + 7.4), YARD, 0.0);
                c::lift(&mut k, Vec3::ZERO, 32.0, PALE);
                c::duct(&mut k, &[v3(0.0, 32.8, -0.6), v3(0.6, 32.6, -3.0), v3(3.4, 30.2, -7.2)], 0.36, [0.5, 0.5, 0.48]);
                k.thing("clinker silo", Kind::Stands, &[]);
                put(&mut k, CLINKER, YARD, 0.0);
                c::silo(&mut k, 9.0, 0.0, 12.0, 71);
                c::head(&mut k, 3.2, 3.2, 12.0, 12.0, SAGE, 72, Some((3, 0.3, 1.5)));
                k.thing("clinker belt", Kind::Runs, &["cooler", "clinker silo", "clinker leg"]);
                k.place(Vec3::ZERO, 0.0);
                let (a, b) = (v(120.4, -55.6, YARD + 1.5), v(139.5, -75.0, YARD + 22.4));
                parts::belt(&mut k, a, b, 1.0, c::FRAME, true, true);
                parts::walk(&mut k, a, b, 0.75);
            }
            8 => {
                k.thing("crusher", Kind::Stands, &["wall"]);
                put(&mut k, CRUSHER, YARD, -FRAC_PI_2);
                c::crusher(&mut k, PIT + 0.1);
                k.thing("wall", Kind::Stands, &["crusher"]);
                put(&mut k, (EDGE, -125.5), YARD, -FRAC_PI_2);
                c::hold(&mut k, 28.0, &|x| { let q = at(EDGE + 1.6, -125.5 + x.clamp(0.0, 28.0)); (up(q.x, q.y) - YARD + 0.25).max(0.6) });
                // from the crusher up to the ridge of the store, and along below it
                k.thing("stone belt", Kind::Runs, &["crusher", "store", "belt leg", "belt house"]);
                k.place(Vec3::ZERO, 0.0);
                let (a, b) = (v(145.0, -108.4, YARD + 1.3), v(112.6, -82.8, YARD + 13.6));
                parts::belt(&mut k, a, b, 1.0, c::FRAME, true, true);
                parts::walk(&mut k, a, a.lerp(b, 0.84), 0.75);
                k.thing("belt house", Kind::Stands, &["stone belt", "tripper"]);
                put(&mut k, (115.0, -81.0), YARD, 0.0);
                c::storeys(&mut k, &Storeys { a: 2.8, b: 2.8, n: (1, 1), floors: &[11.4, 17.4], clad: &[1], col: SAGE, heavy: false, holes: &[(2, 0.0, 1.6), (3, 0.0, 1.0)], seed: 81 });
                k.thing("tripper", Kind::Runs, &["store", "belt house"]);
                k.place(Vec3::ZERO, 0.0);
                parts::belt(&mut k, v(113.6, -81.0, YARD + 12.9), v(44.0, -81.0, YARD + 12.7), 1.0, c::FRAME, false, true);
                // it hangs from the frames of the roof
                for i in 1..10 {
                    for s in [-0.72f32, 0.72] {
                        let u = 40.0 + 6.8 * i as f32;
                        k.paint(M::Metal, c::FRAME);
                        k.bar(v(u, -81.0 + s, YARD + 12.0), v(u, -81.0 + s, YARD + 15.0), 0.07, 0.07);
                    }
                }
                for (i, t) in [0.42f32, 0.74].into_iter().enumerate() {
                    k.thing(format!("belt leg {i}"), Kind::Stands, &["stone belt"]);
                    parts::trestle(&mut k, a.lerp(b, t) - Vec3::Y * 0.92, b - a, 1.5, 1.6, &up, c::FRAME);
                }
                let (a, b) = (v(120.4, -55.6, YARD + 1.5), v(139.5, -75.0, YARD + 22.4));
                k.thing("clinker leg 0", Kind::Stands, &["clinker belt"]);
                parts::trestle(&mut k, a.lerp(b, 0.42) - Vec3::Y * 1.0, b - a, 1.5, 1.6, &up, c::FRAME);
            }
            9 => {
                for (i, (u, w, yaw, load)) in [(161.4f32, -111.0f32, 0.0f32, true), (193.0, -137.0, 0.7, false)].into_iter().enumerate() {
                    k.thing(format!("dumper {i}"), Kind::Stands, &[]);
                    put(&mut k, (u, w), PIT, yaw);
                    parts::dumper(&mut k, load);
                }
                k.thing("digger", Kind::Stands, &[]);
                let p = v(203.0, -142.0, PIT);
                parts::digger(&mut k, v3(p.x, up(p.x, p.z), p.z), TURN + 0.4, 0.5, parts::YELLOW);
                k.thing("loader", Kind::Stands, &[]);
                parts::loader(&mut k, v(-7.0, -78.0, YARD), TURN + 1.5);
                for (i, (u, w, yaw, col, load)) in [(150.5f32, -14.6, 0.12f32, [0.62f32, 0.60, 0.55], false), (-22.0, -52.0, 1.45, [0.52, 0.22, 0.16], true), (-27.5, -52.5, 1.6, [0.24, 0.34, 0.46], false)].into_iter().enumerate() {
                    k.thing(format!("lorry {i}"), Kind::Stands, &[]);
                    let p = v(u, w, YARD);
                    parts::tipper(&mut k, v3(p.x, up(p.x, p.z), p.z), TURN + yaw, col, load);
                }
                k.thing("office", Kind::Stands, &[]);
                parts::cabin_box(&mut k, v(150.0, -61.0, YARD), TURN, [0.62, 0.60, 0.54], true);
                for (i, (u, w, yaw, col, kind)) in [(140.6f32, -58.2f32, 1.5f32, [0.55f32, 0.54, 0.5], 1u8), (143.4, -58.0, 1.62, [0.30, 0.12, 0.10], 0), (134.6, -50.4, 0.2, [0.16, 0.22, 0.28], 2)].into_iter().enumerate() {
                    k.thing(format!("car {i}"), Kind::Stands, &[]);
                    put(&mut k, (u, w), YARD, yaw);
                    parts::car(&mut k, col, kind);
                }
            }
            _ => yard_things(&mut k, &g, &s),
        }
        k
    });
    kit.sheet = 1;
    woods(&mut kit, ROOM, &g, &d, &s);
    shrubs(&mut kit, &g, &s);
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

/// Sacks on pallets: u, w, turn, rows.
const SACKS: [(f32, f32, f32, usize); 9] = [(82.5, -31.0, 0.05, 6), (84.1, -31.1, -0.04, 6), (85.7, -30.9, 0.1, 4), (82.6, -29.5, 0.0, 6), (84.2, -29.4, 0.06, 5), (-33.4, -30.6, 0.3, 3), (52.0, -31.6, 0.1, 5), (53.7, -31.5, 0.0, 6), (133.6, -28.6, 0.2, 5)];
/// Drums: u, w, colour.
const DRUMS: [(f32, f32, usize); 11] = [(-3.6, -23.0, 0), (-2.9, -22.6, 1), (-3.4, -22.2, 0), (46.2, -31.9, 2), (46.9, -31.6, 0), (22.4, -73.0, 1), (22.9, -73.7, 2), (120.4, -61.0, 0), (131.6, -53.2, 2), (146.6, -104.6, 1), (147.2, -104.0, 0)];

/// Poles with wires, masts with lights, pipes, tanks and what was put down in
/// the yard and stayed.
fn yard_things(k: &mut Kit, g: &Ground, s: &Spec) {
    let up = |u: f32, w: f32| { let p = at(u, w); v3(p.x, g.at(p.x, p.y), p.y) };
    for (i, (u, w, yaw)) in [(-13.6f32, -33.0f32, 0.6f32), (47.0, -33.2, 1.5), (87.5, -33.2, 1.5), (128.0, -33.0, 1.6), (37.0, -66.8, -1.5), (156.4, -57.0, 2.9), (150.6, -97.5, 2.0)].into_iter().enumerate() {
        k.thing(format!("mast {i}"), Kind::Stands, &[]);
        parts::mast(k, up(u, w), 10.0, TURN + yaw);
    }
    k.thing("wires", Kind::Stands, &[]);
    k.place(Vec3::ZERO, 0.0);
    let line: Vec<Vec3> = [(157.0f32, -9.0f32), (194.0, -13.0), (232.0, -12.5), (276.0, -14.0), (320.0, -13.5), (364.0, -16.0), (408.0, -18.0), (450.0, -21.0)].iter().map(|p| up(p.0, p.1)).collect();
    c::wires(k, &line);
    k.thing("rack", Kind::Stands, &[]);
    k.place(Vec3::ZERO, 0.0);
    c::rack(k, v(45.6, -40.9, YARD + 5.6), v(86.0, -40.9, YARD + 5.6), YARD);
    k.thing("water tank", Kind::Stands, &[]);
    k.place(up(-30.0, -74.0), TURN + 0.4);
    c::tank(k, 3.6, 7.2, [0.52, 0.52, 0.47]);
    k.thing("oil tank", Kind::Stands, &[]);
    k.place(up(132.0, -57.8), TURN + 2.4);
    c::tank(k, 1.9, 5.0, [0.44, 0.40, 0.34]);
    for (i, (u, w, yaw, rows)) in SACKS.into_iter().enumerate() {
        k.thing(format!("sacks {i}"), Kind::Stands, &[]);
        k.place(up(u, w), TURN + yaw);
        c::sacks(k, rows, i as i32);
    }
    let mut set = |name: &str, n: usize, u: f32, w: f32, yaw: f32, low: f32, col: [f32; 3]| {
        k.thing(format!("{name} {n}"), Kind::Stands, &[]);
        k.place(Vec3::ZERO, 0.0);
        parts::prop(k, name, macroquad::math::Affine3A::from_translation(up(u, w) - Vec3::Y * low) * macroquad::math::Affine3A::from_rotation_y(TURN + yaw), col);
    };
    for (i, (u, w, c)) in DRUMS.into_iter().enumerate() {
        set("barrel", i, u, w, 1.7 * i as f32, 0.02, [[0.5, 0.7, 0.9], [0.9, 0.55, 0.35], [0.8, 0.8, 0.75]][c]);
    }
    // barriers keep lorries off the legs of the kiln and the belt
    for (i, (u, w, yaw)) in [(49.0f32, -44.6f32, 0.05f32), (51.2, -44.5, -0.04), (70.0, -44.6, 0.02), (91.0, -44.4, 0.1), (93.2, -44.7, -0.1), (127.6, -66.2, 1.3), (152.6, -36.0, 1.5), (152.4, -39.0, 1.62)].into_iter().enumerate() {
        set(if i % 3 == 2 { "striped" } else { "barrier" }, i, u, w, yaw, 0.04, [1.0; 3]);
    }
    boulders(k, g, s, 40, (at(200.0, -142.0).x, at(200.0, -142.0).y, 40.0), (0.4, 1.9), [0.62, 0.61, 0.57], 1);
}

/// Low bushes in groups on the hills, thickest in the folds of the ground.
fn shrubs(k: &mut Kit, g: &Ground, s: &Spec) {
    k.end();
    let full = boxes(k);
    k.thing("shrubs", Kind::Grows, &[]);
    let mut done: Vec<Vec2> = Vec::new();
    for i in 0..9000 {
        let d = |c: i32| dice(i, 500 + c);
        let q = vec2(mix(-260.0, 340.0, d(1)), mix(-300.0, 230.0, d(2)));
        let p = at(q.x, q.y);
        let fold = g.at(p.x - 7.0, p.y) + g.at(p.x + 7.0, p.y) + g.at(p.x, p.y - 7.0) + g.at(p.x, p.y + 7.0) - 4.0 * g.at(p.x, p.y);
        let many = (0.75 * grove(p) + 0.10 * fold.clamp(-1.0, 5.0)).clamp(0.015, 0.8);
        if d(3) > many || yard(q) < 4.0 || pit(q) < 17.0 && q.x > 140.0 || g.slope(p.x, p.y).y < 0.75 || s.ways.iter().any(|w| off_line(&w.line, p) < w.w + 1.5) {
            continue;
        }
        let h = 0.6 + 1.3 * d(4).powi(2);
        let foot = v3(p.x, g.at(p.x, p.y), p.y);
        if done.iter().any(|o| o.distance(p) < 1.1 + 0.7 * h) || !free(&full, foot, 0.5 + 0.3 * h, h) {
            continue;
        }
        done.push(p);
        // low and dense, down to the ground, grey green as in a dry summer
        let from = k.v.len();
        parts::tree(k, foot - Vec3::Y * 0.22 * h, h, 21000 + i, false);
        let t = 0.62 + 0.22 * d(5);
        for v in &mut k.v[from..] {
            v.color = [(1.12 * t, 0), (0.76 * t, 1), (1.05 * t, 2)].iter().fold(v.color, |mut c, &(m, n)| {
                c[n] = (c[n] as f32 * m).min(255.0) as u8;
                c
            });
        }
    }
}

/// Weeds that dried where they grew: along walls, in joints, at the edges of
/// the yard; crumbs of stone all over.
fn weeds(k: &mut Kit, g: &Ground, lo: Vec2, side: f32, full: &Boxes) {
    const E: f32 = 0.60;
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
            if !o.short || heap(q) > 0.1 {
                continue;
            }
            let foot = v3(p.x, g.at(p.x, p.y), p.y);
            let patch = 0.5 + 0.4 * noise2(p.x / 2.9, p.y / 2.9, 71.0) + 0.3 * noise2(p.x / 9.0, p.y / 9.0, 72.0);
            let laid = o.kind == ASPHALT;
            let wall = d(63) < 0.8 && !free(full, foot, 0.65, 0.4);
            let many = if wall { 0.42 * patch } else if laid { 0.012 } else { 0.02 + 0.30 * smooth(0.5, 1.0, patch) };
            if d(64) > many {
                if d(65) < if laid { 0.06 } else { 0.22 } * patch && free(full, foot, 0.04, 0.2) {
                    parts::stone(k, foot, 0.04 + 0.20 * d(67).powi(4), s, [[0.62, 0.58, 0.50], [0.52, 0.47, 0.39], [0.68, 0.65, 0.58]][(d(66) * 2.99) as usize]);
                }
                continue;
            }
            if !free(full, foot, 0.10, 0.4) {
                continue;
            }
            let t = 0.80 + 0.35 * d(69);
            let dry = 0.5 + 0.5 * d(68);
            let tint = [mix(0.60, 1.0, dry) * t, mix(0.56, 0.66, dry) * t, mix(0.60, 0.95, dry) * t];
            let z = (0.45 + 0.70 * d(70)) * if wall { 1.25 } else { 1.0 };
            let slope = g.slope(p.x, p.y);
            if d(72) < 0.40 {
                parts::herb(k, foot, (0.42 * z, 0.60 * z), [8, 9, 10, 15, 12][(d(73) * 4.99) as usize], s, slope, tint);
            } else {
                parts::tussock(k, foot, (0.24 * z, 0.32 * z), 9, s, slope, tint);
            }
        }
    }
}


/// What the courses pass, see route.rs.
#[cfg(test)]
pub fn routes(g: &dyn Fn(f32, f32) -> f32) -> (Vec<super::route::Route>, f32, Option<f32>, &'static str) {
    let p = |u: f32, w: f32, h: f32| { let q = at(u, w); v3(q.x, g(q.x, q.y) + h, q.y) };
    let run = |l: &[&[Vec3]]| std::iter::once(p(PAD.0 - 13.0, PAD.1, 3.4)).chain(l.iter().flat_map(|l| l.iter().copied())).collect::<Vec<_>>();
    let back = |l: &[Vec3]| l.iter().rev().copied().collect::<Vec<_>>();
    // around the west end, into the workshop, past the stack
    let west = [p(-41.0, -38.0, 4.6), p(-52.0, -30.0, 5.0), p(-42.0, -22.4, 4.0)];
    let shop = [p(-31.0, -22.0, 2.8), p(-18.0, -22.0, 2.8), p(-5.0, -21.6, 3.0)];
    let past = [p(10.0, -17.6, 4.6), p(28.0, -16.4, 5.0), p(41.0, -18.6, 4.0)];
    // through the grinding hall and below the row of silos
    let hall = [p(48.0, -21.8, 2.9), p(64.0, -21.8, 3.2), p(80.0, -21.8, 2.9)];
    let row = [p(93.0, -22.0, 3.0), p(116.0, -22.0, 3.0), p(135.0, -22.0, 3.2)];
    let east = [p(150.0, -27.0, 5.0), p(156.0, -39.0, 5.0), p(142.0, -46.6, 4.6)];
    let cooler = [p(120.0, -46.4, 3.3), p(99.0, -46.0, 3.3)];
    let south = [p(84.0, -37.4, 4.0), p(62.0, -36.8, 3.6)];
    // across, below the tower, and along the kiln
    let gap = [p(40.0, -38.0, 4.0), p(34.6, -48.0, 4.0), p(35.0, -60.0, 4.0)];
    let north = [p(52.0, -62.8, 4.0), p(74.0, -62.8, 3.6), p(94.0, -62.4, 4.0)];
    let hills = [p(-41.0, -44.0, 5.0), p(-48.0, -66.0, 6.0), p(-36.0, -92.0, 7.0), p(-10.0, -104.0, 7.0), p(14.0, -98.0, 6.0), p(29.0, -84.5, 4.2)];
    let store = [p(40.4, -81.0, 3.0), p(57.0, -76.6, 3.0), p(84.0, -76.4, 3.2), p(107.6, -80.4, 3.0), p(115.0, -81.0, 3.0)];
    let pit = [p(134.0, -89.0, 8.0), p(158.0, -98.0, 8.0), p(180.0, -119.0, 6.0), p(204.0, -125.0, 6.5), p(219.0, -142.0, 6.5), p(204.0, -157.0, 6.5), p(182.0, -148.0, 6.0)];
    let out = [p(168.0, -132.0, 6.0), p(172.0, -106.0, 8.0), p(166.0, -80.0, 8.0), p(158.0, -52.0, 6.0)];
    // between the first two floors of the tower
    let floor = [p(-14.0, -45.0, 18.0), p(1.0, -38.6, 21.5), v(19.0, -44.6, 23.0), v(34.5, -45.4, 23.0), v(48.0, -46.0, 23.0)];
    let ring = |c: (f32, f32), r: f32, from: f32, n: usize, y0: f32, y1: f32| (0..=n).map(|i| { let a = from + std::f32::consts::FRAC_PI_2 * i as f32; let q = at(c.0 + r * a.cos(), c.1 + r * a.sin()); v3(q.x, mix(y0, y1, i as f32 / n as f32), q.y) }).collect::<Vec<_>>();
    let list: Vec<super::route::Route> = vec![
        ("ClinkerExpress", run(&[&west, &shop, &past, &hall, &row, &east, &cooler, &south, &gap, &north])),
        ("LimestoneLoop", run(&[&hills, &store, &pit, &out, &[p(144.0, -37.6, 5.0), p(116.0, -36.8, 4.0)], &south, &[p(38.0, -36.6, 4.0), p(12.0, -37.4, 4.0)]])),
        ("HighFeed", run(&[&[p(-41.0, -44.0, 5.0), p(-51.0, -57.0, 7.0), p(-43.0, -68.0, 10.0), p(-28.0, -60.0, 14.0)], &floor, &[p(62.0, -48.0, 22.0), p(90.0, -52.0, 23.0), p(118.0, -47.0, 21.0), p(144.0, -38.0, 13.0), p(152.0, -27.0, 6.0)], &back(&row), &back(&hall), &back(&past), &back(&shop)])),
        ("DustDevil", run(&[&[p(-41.0, -31.0, 5.0), p(-32.0, -12.0, 5.0), p(-4.0, -12.0, 5.0)], &past[1..], &hall, &row, &[p(152.0, -28.0, 5.0), p(163.0, -52.0, 7.0), p(166.0, -84.0, 8.0)], &pit[2..], &[p(170.0, -126.0, 7.0), p(155.0, -98.0, 11.0), p(138.0, -91.5, 8.0), p(126.0, -86.0, 5.0)], &back(&store)])),
        ("WorkshopDash", run(&[&west, &shop, &past, &hall])),
        ("UnderTheSilos", run(&[&[p(-42.0, -30.0, 5.0), p(-33.0, -13.0, 5.0), p(-10.0, -10.0, 5.0), p(18.0, -14.0, 5.0)], &past[2..], &hall, &row, &east])),
        ("KilnShadow", run(&[&[p(-42.0, -44.0, 5.0), p(-36.0, -60.0, 5.0), p(-14.0, -66.0, 5.0), p(14.0, -68.0, 4.6)], &[p(34.0, -64.0, 4.0)], &north])),
        ("StoneStore", run(&[&hills, &store, &[p(134.0, -88.0, 7.0)]])),
        ("BenchBowl", run(&[&hills[..4], &[p(20.0, -110.0, 9.0), p(60.0, -112.0, 9.0), p(100.0, -112.0, 10.0), p(140.0, -124.0, 12.0)], &[p(180.0, -117.0, 7.0)], &pit[3..], &[p(166.0, -128.0, 7.0)]])),
        ("StackSpiral", run(&[&[p(-40.0, -40.0, 8.0), p(-44.0, -26.0, 14.0), p(-24.0, -14.0, 18.0)], &ring((10.0, -26.0), 9.0, 1.9, 9, 20.0, 46.0), &[p(-12.0, -26.0, 40.0), p(-34.0, -30.0, 24.0)]])),
        ("CycloneFloor", run(&[&[p(-41.0, -44.0, 5.0), p(-51.0, -57.0, 7.0), p(-43.0, -68.0, 10.0), p(-28.0, -60.0, 14.0)], &floor, &[p(62.0, -48.0, 22.0), p(90.0, -52.0, 23.0)]])),
        ("GapAtTheTower", run(&[&west, &[p(-30.0, -10.0, 5.0), p(0.0, -12.0, 5.0), p(20.0, -14.0, 5.0), p(38.0, -14.6, 5.0), p(45.7, -21.8, 4.4), p(45.4, -29.5, 4.2), p(39.0, -35.0, 4.0)], &gap[1..], &north])),
        ("CoolerThread", run(&[&[p(-42.0, -28.0, 5.0), p(-28.0, -9.0, 5.0), p(10.0, -10.0, 6.0), p(60.0, -9.0, 6.0), p(110.0, -9.0, 6.0), p(144.0, -12.0, 6.0)], &east, &cooler, &south])),
        ("DayShift", run(&[&[p(-44.0, -40.0, 5.0), p(-54.0, -52.0, 6.0), p(-42.0, -64.0, 6.0), p(-14.0, -66.0, 5.0), p(14.0, -68.0, 5.0), p(36.0, -64.0, 4.6)], &north])),
        ("BeltLine", run(&[&hills[..4], &[p(24.0, -108.0, 9.0), p(70.0, -104.0, 9.0), p(104.0, -104.0, 9.0), p(126.0, -110.0, 11.0), p(150.0, -96.0, 13.0), p(161.0, -70.0, 9.0), p(158.0, -46.0, 6.0), p(140.0, -37.0, 5.0), p(112.0, -36.8, 4.4)]])),
        ("NightWatchman", run(&[&west, &[p(-30.0, -9.0, 5.0), p(10.0, -10.0, 5.0), p(60.0, -9.0, 5.0), p(110.0, -9.0, 5.0), p(146.0, -20.0, 6.0), p(156.0, -36.0, 6.0), p(134.0, -37.0, 5.0), p(104.0, -36.8, 4.4)], &south])),
    ];
    (list, 14.0, None, "src/places/kiln_courses.in")
}

#[test]
#[ignore]
fn bake_kiln() {
    crate::look::shade::bake(&make().1, &std::env::var("LIGHT").expect("LIGHT: where to write"));
}

/// Nothing clips, floats or flickers.
#[test]
fn straw_everywhere() {
    let (_, scene) = make();
    let grow = scene.grass.as_ref().unwrap();
    for j in -14..10 {
        let row: Vec<String> = (-15..18).map(|i| {
            let mut k = Kit::new();
            k.sheet = 1;
            grow(&mut k, &scene.ground, vec2(i as f32, j as f32) * 20.0, 20.0);
            assert!(k.v.len() < 65_536, "a square of grass with {} corners", k.v.len());
            format!("{:2}", k.v.len() / 1000)
        }).collect();
        println!("G {}", row.join(" "));
    }
}

#[test]
fn built_well() {
    let (_, s) = make();
    let f = crate::look::check::faults(&s.kit, |x, z| s.ground.at(x, z));
    assert!(f.is_empty(), "{} faults:\n{}", f.len(), f.join("\n"));
}

#[cfg(test)]
pub fn probes() -> (Vec<(Vec3, Vec3)>, Vec<Vec3>) {
    let open = vec![
        // through the store, below the silos, through the grinding hall, below the tower
        (v(36.0, -76.4, YARD + 3.0), v(112.0, -76.4, YARD + 3.0)),
        (v(86.6, ROW - 0.3, YARD + 3.0), v(136.0, ROW - 0.3, YARD + 3.0)),
        (v(46.0, ROW + 0.4, YARD + 3.0), v(82.0, ROW + 0.4, YARD + 3.0)),
        (v(16.0, -50.0, YARD + 4.0), v(39.5, -50.0, YARD + 4.0)),
    ];
    (open, vec![v(62.0, -56.0, -3.0), v(172.0, -128.0, 2.0)])
}
