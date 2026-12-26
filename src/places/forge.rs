//! An ironworks nobody has worked in for decades, on two terraces in a wooded
//! valley. The ground is surveyed (open data of IGN, tools/look_land.py,
//! docs/PLACES.md); the works are made up.
use super::scape::*;
use super::*;
#[cfg(target_arch = "wasm32")]
use crate::platform::std;
use crate::look::iron::{self, Hall, Side};
use crate::look::kit::{v3, Kind, Kit, Mat as M};
use crate::look::parts::{self, dice, tree};
use crate::look::{Ground, Scene, ASPHALT, GRASS, GRAVEL, WORKS};
use std::f32::consts::{FRAC_PI_2, PI};

const NAME: &str = "OldForge";

pub const COURSES: &[Course] = &include!("forge_courses.in");

/// The works lie along the valley: u runs down its length to the south-east,
/// w across it, up to the terrace.
const TURN: f32 = -0.527;
const LOW: f32 = 1.0;
const HIGH: f32 = 9.0;
/// Face of the wall between the terraces, and from where to where it goes.
const FACE: f32 = 13.2;
const BANK: (f32, f32) = (-66.0, 126.0);

/// Middle of the steel furnace, of the old one, of the dust catcher.
const FURNACE: (f32, f32) = (30.0, -1.0);
const OLD: (f32, f32) = (-30.0, 5.0);
const CATCHER: (f32, f32) = (8.0, -4.0);
/// The hall where the iron was cast, the rolling mill (two naves), the shed.
const CAST: (f32, f32) = (30.0, -28.0);
const MILL: (f32, f32) = (-55.0, -69.0);
const SHED: (f32, f32) = (50.0, -72.0);
const ENGINES: (f32, f32) = (86.0, -27.0);
const TOWER: (f32, f32) = (112.0, -30.0);
const POND: (f32, f32) = (106.0, -76.0);
const BINS: (f32, f32) = (78.0, 30.0);
const HEAP: (f32, f32) = (-95.0, 40.0);
const RAILS: f32 = -46.0;
/// Scrap: where, which, turn.
const SCRAP: [(f32, f32, usize, f32); 15] = [
    (-28.0, -39.0, 0, 0.2), (-47.0, -27.5, 1, 1.1), (15.5, -8.0, 2, 0.5), (-90.0, -22.0, 0, 1.4), (47.0, -20.0, 3, 0.1), (47.5, -36.0, 3, 0.0), (68.0, -20.0, 2, 1.3), (-16.0, -40.5, 1, 2.4),
    (14.0, -61.0, 2, 0.2), (84.0, -74.0, 0, 0.9), (110.0, -10.0, 1, 0.4), (44.0, 40.0, 0, 0.3), (-4.0, 34.0, 2, 2.0), (-66.0, -34.0, 3, 0.4), (17.0, -90.0, 0, 1.2),
];
/// Offices and houses of the foremen: middle, half sizes, turn.
const RUINS: [(f32, f32, f32, f32, f32); 3] = [(-24.0, 40.0, 7.4, 4.6, 0.0), (-4.0, 69.0, 6.0, 4.0, 0.0), (18.0, 69.0, 6.0, 4.0, 0.0)];
/// Heaps of brick and beams, and how wide.
const DEBRIS: [(f32, f32, f32); 17] = [
    (25.0, -22.0, 1.7), (35.6, -33.0, 2.1), (24.6, -37.6, 1.2), (-90.0, -79.0, 1.9), (-71.0, -64.5, 1.6), (-47.0, -80.0, 2.2), (-28.0, -58.0, 1.7), (-17.0, -74.0, 1.4), (33.0, -80.0, 1.8), (54.0, -64.0, 1.5),
    (72.6, -80.4, 1.3), (-42.0, -4.0, 1.8), (-19.0, -4.5, 1.3), (83.0, -31.0, 1.3), (16.0, 52.0, 1.7), (-14.0, 26.0, 2.0), (52.0, -44.0 + 4.0, 1.1),
];

const PAD: (f32, f32) = (-14.0, -25.0);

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

/// The ground before the wall stays low.
fn cap(p: Vec2) -> f32 {
    let q = uw(p);
    if q.y < FACE + 0.7 && q.y > 0.0 && q.x > BANK.0 && q.x < BANK.1 { LOW } else { f32::MAX }
}

fn dig(p: Vec2) -> f32 {
    let q = uw(p);
    // slag that was tipped for a hundred years: flat on top, steep, with gullies
    let d = (q - vec2(HEAP.0, HEAP.1)) * vec2(0.8, 1.0);
    let (l, a) = (d.length(), d.y.atan2(d.x));
    let r = 33.0 + 5.0 * noise2(a.cos() * 2.0, a.sin() * 2.0, 21.0) + 1.6 * noise2(a.cos() * 9.0, a.sin() * 9.0, 22.0);
    let heap = if l < r { 15.0 * smooth(r, r * 0.42, l) + smooth(r, r * 0.7, l) * (0.7 * noise2(q.x / 5.0, q.y / 5.0, 23.0) + 0.25 * noise2(q.x / 1.3, q.y / 1.3, 24.0)) } else { 0.0 };
    let pond = if (q.x - POND.0).abs() < 13.0 && (q.y - POND.1).abs() < 7.0 { 2.4 } else { 0.0 };
    let (out, off) = road(q);
    // wheels sank in
    let rut = if out < 0.0 { 0.07 * smooth(0.55, 0.15, (off.abs() - 0.95).abs()) * smooth(0.0, -0.6, out) } else { 0.0 };
    // nobody levels a yard like this one any more
    let rough = if yard(q) < 0.0 { 0.05 * (noise2(q.x / 3.1, q.y / 3.1, 25.0) - 0.6).min(0.0).abs() } else { 0.0 };
    pond - heap + (rut + rough) * smooth(0.0, 0.5, built(q))
}

/// Metres to the nearest floor or footing, about.
fn built(q: Vec2) -> f32 {
    let r = |c: (f32, f32), a: f32, b: f32| ((q.x - c.0).abs() - a).max((q.y - c.1).abs() - b);
    let mut d = r(CAST, 11.5, 17.0).min(r(MILL, 47.5, 20.0)).min(r(SHED, 29.0, 17.0)).min(r(ENGINES, 9.0, 17.0)).min(r(FURNACE, 9.5, 9.5)).min(r(CATCHER, 5.0, 5.0)).min(r(OLD, 7.0, 7.0)).min(r(TOWER, 5.5, 5.5)).min(r(BINS, 20.0, 6.0)).min(r((61.0, 0.0), 15.0, 7.5)).min(r((85.0, 1.0), 4.5, 4.5)).min(r((-58.0, -40.5), 3.6, 3.6)).min(r(POND, 15.0, 9.0)).min(r((10.0, RAILS), 125.0, 2.0)).min(r((30.0, 13.9), 98.0, 2.2)).min(r((30.0, 30.0), 3.5, 13.5)).min(r((50.0, -51.5), 52.0, 3.8)).min(r((8.0, -27.0), 3.8, 24.0)).min(r((99.0, -39.0), 3.8, 14.0));
    for (u, w, a, b, _) in RUINS {
        d = d.min(r((u, w), a + 1.0, b + 1.0));
    }
    for (u, w, z) in DEBRIS.into_iter().chain(SCRAP.map(|s| (s.0, s.1, 2.6))) {
        d = d.min(r((u, w), z * 1.7, z * 1.7));
    }
    d
}

fn yard(q: Vec2) -> f32 {
    // metres outside of both terraces
    let low = (q.x - 10.0).abs().max(0.0) - 125.0;
    let low = low.max((q.y + 44.0).abs() - 57.0);
    let high = ((q.x - 30.0).abs() - 80.0).max((q.y - 45.0).abs() - 30.0);
    low.min(high)
}

fn own(p: Vec2) -> Option<Own> {
    let q = uw(p);
    let n = |a: f32, k: f32| noise2(p.x / a, p.y / a, k);
    let rough = 0.6 * n(1.8, 31.0) + 0.3 * n(0.6, 32.0);
    let blend = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|i| mix(a[i], b[i], t.clamp(0.0, 1.0)));
    let d = (q - vec2(HEAP.0, HEAP.1)) * vec2(0.8, 1.0);
    let heap = smooth(39.0, 33.0, d.length() + 3.0 * rough);
    if heap > 0.0 && heap >= smooth(3.0, 0.0, yard(q)) {
        // slag: grey and violet, rusty bands, grass where it lies level
        let c = blend([104.0, 98.0, 98.0], [122.0, 92.0, 74.0], 0.5 + 0.8 * noise2(q.x / 11.0, q.y / 3.0, 33.0));
        let top = smooth(15.0, 9.0, d.length()).max(smooth(26.0, 34.0, d.length()));
        let green = smooth(0.0, 0.4, n(8.0, 34.0) + 0.5 * n(2.4, 35.0) - 0.1) * top;
        return Some(Own { kind: if green > 0.5 { GRASS } else { GRAVEL }, share: if green > 0.5 { green } else { 0.85 }, col: blend(c, [96.0, 102.0, 62.0], green), much: heap, short: green < 0.35 });
    }
    let off = yard(q) + 2.2 * rough + 2.0 * n(7.0, 36.0);
    if off > 2.0 {
        return None;
    }
    let much = smooth(2.0, 0.0, off);
    // cinders, trodden black and brown; rust below the furnaces
    let near = |c: (f32, f32), r: f32| smooth(r, r * 0.3, (q - vec2(c.0, c.1)).length() + 4.0 * n(5.0, 37.0));
    let mut c = blend([112.0, 101.0, 90.0], [84.0, 78.0, 73.0], 0.5 + 0.9 * n(9.0, 38.0) + 0.3 * n(1.4, 39.0));
    c = blend(c, [128.0, 90.0, 68.0], 0.75 * near(FURNACE, 24.0).max(near(CATCHER, 14.0)).max(0.7 * near(OLD, 18.0)));
    // inside there is a floor of slabs and brick, full of dirt
    let inside = |c: (f32, f32), a: f32, b: f32| (q.x - c.0).abs() < a && (q.y - c.1).abs() < b;
    if inside(CAST, 9.9, 15.4) || inside(MILL, 45.4, 17.9) || inside(SHED, 26.9, 14.9) || inside(ENGINES, 7.5, 15.4) {
        let dirt = smooth(-0.15, 0.45, n(5.0, 41.0) + 0.5 * n(1.5, 42.0));
        let c = blend([128.0, 122.0, 114.0], [96.0, 84.0, 72.0], dirt);
        let moss = smooth(0.35, 0.6, n(3.6, 43.0) + 0.4 * n(0.9, 44.0));
        return Some(Own { kind: if moss > 0.5 { GRASS } else { ASPHALT }, share: if moss > 0.5 { 0.7 * moss } else { 0.9 - 0.75 * dirt }, col: blend(c, [92.0, 98.0, 60.0], moss * 0.8), much: 1.0, short: moss < 0.6 });
    }
    // how green it is: wide, soft patches, and between grass and gravel always
    // a strip of bare soil
    let wet = PUDDLES.iter().map(|l| (q - vec2(l.0, l.1)).length() / l.2.max(l.3)).fold(9.0, f32::min);
    let lush = 0.48 + 0.50 * n(12.0, 45.0) + 0.30 * n(3.7, 46.0) + 0.20 * n(1.1, 51.0) + if q.y > 14.0 { 0.16 } else { 0.0 };
    let lush = lush * (1.0 - 0.8 * near(FURNACE, 17.0)) * smooth(0.4, 2.8, (q.y - RAILS).abs() + rough) * smooth(0.9, 1.7, wet);
    let meadow = blend([104.0, 100.0, 74.0], [78.0, 87.0, 56.0], 0.5 + 0.9 * n(2.3, 52.0));
    let (road, off) = road(q);
    if road + 0.9 * rough < 0.0 {
        // slabs that broke; mud in the ruts, grass between them
        let rut = smooth(0.75, 0.2, (off.abs() - 0.95).abs() + 0.3 * rough);
        let worn = smooth(-0.35, 0.35, n(3.4, 47.0) + 0.5 * n(0.8, 48.0) + 0.5 * rut);
        let between = smooth(0.55, 0.1, off.abs() + 0.3 * rough).max(smooth(-0.9, -0.1, road)) * smooth(0.25, 0.7, lush);
        let c = blend(blend([128.0, 123.0, 115.0], [98.0, 87.0, 76.0], worn), [70.0, 61.0, 53.0], 0.7 * rut);
        let grass = between * (1.0 - rut) > 0.5;
        return Some(Own { kind: if grass { GRASS } else { ASPHALT }, share: if grass { smooth(0.5, 0.9, between) } else { (0.9 - 0.85 * worn).max(0.05) * smooth(0.5, 0.2, between * (1.0 - rut)) }, col: blend(c, meadow, 0.75 * between * (1.0 - rut)), much, short: true });
    }
    c = blend(c, [66.0, 58.0, 51.0], 0.55 * smooth(1.6, 0.8, wet));
    if lush > 0.5 {
        return Some(Own { kind: GRASS, share: smooth(0.50, 0.95, lush), col: blend(c, meadow, 0.25 + 0.65 * smooth(0.45, 0.95, lush)), much, short: false });
    }
    let gravel = smooth(-0.35, 0.35, n(4.0, 40.0) + 0.4 * n(1.2, 53.0)) * smooth(0.50, 0.25, lush);
    Some(Own { kind: GRAVEL, share: 0.05 + 0.85 * gravel, col: blend(c, meadow, 0.25 * smooth(0.20, 0.5, lush)), much, short: true })
}

/// Metres outside of the roads through the works, and from the middle of the
/// nearest one.
fn road(q: Vec2) -> (f32, f32) {
    let a = q.y + 20.0 + 2.0 * (q.x / 30.0).sin();
    let b = q.x + 4.0 + 1.5 * (q.y / 17.0).sin();
    let c = q.y - 58.0 + 2.0 * (q.x / 23.0).sin();
    let l = [((a.abs() - 2.6).max(-62.0 - q.x).max(q.x - 3.0), a), ((b.abs() - 2.6).max(q.y - 2.0).max(-100.0 - q.y), b), ((c.abs() - 2.6).max(-48.0 - q.x).max(q.x - 108.0), c)];
    l.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
}

/// Where water stands: middle, half sizes.
const PUDDLES: [(f32, f32, f32, f32); 16] = [
    (-40.0, -30.0, 4.2, 2.2), (-3.0, -58.0, 1.1, 3.4), (16.0, -48.0, 2.0, 1.2), (60.0, -30.0, 3.4, 1.9), (10.0, 58.6, 3.0, 0.9), (-72.0, -24.0, 2.4, 1.5), (-52.0, -19.4, 3.2, 0.7), (-24.0, -20.2, 2.6, 0.6),
    (-86.0, -34.0, 3.6, 2.0), (12.0, -84.0, 2.4, 3.2), (-6.4, -78.0, 0.7, 2.6), (62.0, -12.0, 2.6, 1.3), (108.0, -12.0, 3.0, 2.2), (60.0, 57.0, 3.4, 0.8), (-104.0, -14.0, 3.0, 2.2), (44.0, -49.0, 1.6, 1.0),
];

fn spec() -> Spec {
    let flat = |(u, w): (f32, f32), a: f32, b: f32, y: f32, rim: f32| { let p = at(u, w); Flat { x: p.x, z: p.y, yaw: TURN, a, b, y, rim, worn: 0.0 } };
    // the lane that comes up the valley to the gate, a track up to the terrace
    let line = |l: &[(f32, f32)]| l.iter().map(|p| at(p.0, p.1)).collect::<Vec<_>>();
    let ways = vec![
        Way { line: line(&[(-420.0, -30.0), (-330.0, -44.0), (-250.0, -40.0), (-180.0, -34.0), (-118.0, -30.0)]), w: 2.4, kind: GRAVEL, col: [138.0, 126.0, 108.0] },
        Way { line: line(&[(136.0, -46.0), (190.0, -48.0), (250.0, -40.0), (330.0, -22.0)]), w: 2.2, kind: GRAVEL, col: [138.0, 126.0, 108.0] },
        Way { line: line(&[(-52.0, 58.0), (-66.0, 74.0), (-76.0, 100.0), (-78.0, 140.0), (-70.0, 200.0)]), w: 2.0, kind: GRAVEL, col: [138.0, 126.0, 108.0] },
    ];
    let p = at(PAD.0, PAD.1);
    Spec {
        name: NAME,
        style: &WORKS,
        sheet: 1,
        flats: vec![flat((10.0, -44.0), 125.0, 57.0, LOW, 11.0), flat((30.0, 45.0), 80.0, 30.0, HIGH, 13.0)],
        ways,
        crags: 0.0,
        crag_at: |_| 0.0,
        treads: 0.0,
        pools: PUDDLES.iter().map(|(u, w, a, b)| { let p = at(*u, *w); [p.x, p.y, *a, *b, -TURN] }).collect(),
        rubble: [(CAST, 15.0f32), ((-20.0, 45.0), 14.0), ((-80.0, -48.0), 8.0), (OLD, 9.0)].iter().map(|(c, r)| { let p = at(c.0, c.1); [p.x, p.y, *r] }).collect(),
        clear: vec![[p.x, p.y, 14.0]],
        stones: (0.10, [0.46, 0.42, 0.39]),
        kind: meadow,
        own,
        dig,
        cap,
        firs: 0.0,
        grass: true,
        sharp: (v3(-100.0, 0.0, -100.0), v3(110.0, 42.0, 90.0)),
        around: [[0.16, 0.21, 0.09], [0.30, 0.34, 0.17], [0.42, 0.38, 0.32]],
        bare: 2000.0,
        lakes: vec![],
    }
}

/// Height of the water in the cooling pond, and the box it fills.
const WATER: f32 = 0.25;

pub(super) fn plan() -> Plan {
    let p = at(POND.0, POND.1);
    let water = vec![(v3(p.x, WATER - 0.5, p.y), v3(29.6, 1.0, 25.4), Color::new(0.07, 0.12, 0.08, 1.0))];
    let pad = at(PAD.0, PAD.1);
    super::scape::plan(make(), water, (pad, at(-1.0, 0.0)))
}

/// Corners and triangles of all of it, a little more than there are.
const ROOM: (usize, usize) = (3_000_000, 1_800_000);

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
                k.thing("bank", Kind::Stands, &[]);
                put(&mut k, (BANK.1, FACE), LOW, PI);
                iron::bank(&mut k, BANK.1 - BANK.0, &|x| { let q = at(BANK.1 - x.clamp(0.0, BANK.1 - BANK.0), FACE + 2.4); (up(q.x, q.y) - LOW + 0.05).max(0.5) }, 1.5);
            }
            1 => {
                k.thing("furnace", Kind::Stands, &[]);
                put(&mut k, FURNACE, LOW, 0.0);
                iron::furnace(&mut k);
                k.thing("downcomer", Kind::Held, &["furnace", "catcher"]);
                put(&mut k, FURNACE, LOW, 0.0);
                iron::downcomer(&mut k, v3(CATCHER.0 - FURNACE.0, 16.9, CATCHER.1 - FURNACE.1));
                k.thing("catcher", Kind::Stands, &[]);
                put(&mut k, CATCHER, LOW, 0.0);
                iron::catcher(&mut k);
                // the hoist up from the terrace
                k.thing("hoist", Kind::Stands, &["furnace"]);
                let (a, b) = (v(30.0, 41.0, HIGH + 0.2), v(30.0, 1.7, LOW + 27.4));
                iron::lattice(&mut k, a, b, 3.0, 2.2);
                k.paint(M::Concrete, [0.52, 0.50, 0.47]);
                put(&mut k, (30.0, 41.0), HIGH, 0.0);
                k.block(v3(-2.2, -0.5, -1.2), v3(2.2, 0.35, 1.0), 0.04);
                for w in [18.5f32, 29.0] {
                    let t = (41.0 - w) / (41.0 - 1.7);
                    k.place(Vec3::ZERO, 0.0);
                    iron::trestle(&mut k, v(30.0, w, 0.0), v(0.0, -1.0, 0.0), (3.0, 2.4), &|_| HIGH, mix(a.y, b.y, t) - 0.55);
                }
            }
            2 => {
                for (i, u) in [52.0f32, 61.0, 70.0].into_iter().enumerate() {
                    k.thing(format!("stove {i}"), Kind::Stands, &[]);
                    put(&mut k, (u, 0.0), LOW, 0.0);
                    iron::stove(&mut k, i as i32);
                }
                k.thing("blast", Kind::Runs, &["stove", "furnace"]);
                k.place(Vec3::ZERO, 0.0);
                iron::main_pipe(&mut k, &[v(72.0, -6.4, LOW + 5.6), v(41.0, -6.4, LOW + 5.6), v(35.6, -3.3, LOW + 5.6)], 0.5);
                for u in [52.0f32, 61.0, 70.0] {
                    iron::main_pipe(&mut k, &[v(u, -6.4, LOW + 5.6), v(u, -2.9, LOW + 5.6)], 0.42);
                }
                k.thing("chimney 0", Kind::Stands, &[]);
                put(&mut k, (85.0, 1.0), LOW, 0.0);
                iron::chimney(&mut k, 44.0, 2.3, 1);
                k.thing("chimney 1", Kind::Stands, &[]);
                put(&mut k, (-58.0, -40.5), LOW, 0.0);
                iron::chimney(&mut k, 33.0, 1.8, 2);
            }
            3 => {
                k.thing("casting hall", Kind::Stands, &[]);
                put(&mut k, CAST, LOW, 0.0);
                iron::hall(&mut k, &Hall { a: 10.0, bays: 5, bay: 6.2, eaves: 9.0, ridge: 13.6, sides: [Side::Wall; 2], torn: 0.52, cross: true, seed: 3 });
            }
            4 | 5 => {
                let i = job - 4;
                k.thing(format!("mill {i}"), Kind::Stands, &["mill"]);
                put(&mut k, (MILL.0, MILL.1 - 9.0 + 18.0 * i as f32), LOW, FRAC_PI_2);
                iron::hall(&mut k, &Hall { a: 9.0, bays: 18, bay: 5.0, eaves: 8.4, ridge: 12.4, sides: if i == 0 { [Side::Wall, Side::Columns] } else { [Side::None, Side::Wall] }, torn: 0.36 + 0.06 * i as f32, cross: false, seed: 5 + i as i32 });
            }
            6 => {
                k.thing("shed", Kind::Stands, &[]);
                put(&mut k, SHED, LOW, 0.0);
                iron::sawtooth(&mut k, 6, 9.0, 30.0, 5.6, 9.0, 11);
            }
            7 => {
                k.thing("engine house", Kind::Stands, &[]);
                put(&mut k, ENGINES, LOW, 0.0);
                iron::hall(&mut k, &Hall { a: 7.6, bays: 5, bay: 6.2, eaves: 10.0, ridge: 13.4, sides: [Side::Wall; 2], torn: 0.24, cross: true, seed: 17 });
                k.thing("old furnace", Kind::Stands, &["bank"]);
                put(&mut k, OLD, LOW, 0.0);
                iron::old_furnace(&mut k);
                k.thing("water tower", Kind::Stands, &[]);
                put(&mut k, TOWER, LOW, 0.0);
                iron::water_tower(&mut k);
                k.thing("bins", Kind::Stands, &[]);
                put(&mut k, BINS, HIGH, 0.0);
                iron::bins(&mut k, 6);
                for (i, (u, w, a, b, yaw)) in RUINS.into_iter().enumerate() {
                    k.thing(format!("ruin {i}"), Kind::Stands, &[]);
                    put(&mut k, (u, w), HIGH, yaw);
                    iron::ruin(&mut k, a, b, 1 + i as i32);
                }
            }
            8 => {
                // gas from the catcher over the yard to the engines
                k.thing("gas main", Kind::Runs, &["catcher", "gas stand"]);
                k.place(Vec3::ZERO, 0.0);
                let y = LOW + 11.0;
                iron::main_pipe(&mut k, &[v(CATCHER.0, -6.9, y), v(CATCHER.0, -51.5, y), v(99.0, -51.5, y), v(99.0, -27.0, y), v(94.3, -27.0, y)], 0.9);
                for (i, (u, w, a)) in [(8.0f32, -19.0f32, 0), (8.0, -34.0, 0), (17.0, -51.5, 1), (33.0, -51.5, 1), (49.0, -51.5, 1), (65.0, -51.5, 1), (81.0, -51.5, 1), (99.0, -38.0, 0)].into_iter().enumerate() {
                    k.thing(format!("gas stand {i}"), Kind::Stands, &["gas main"]);
                    k.place(Vec3::ZERO, 0.0);
                    k.foot = LOW;
                    iron::stand(&mut k, v(u, w, y), if a == 1 { v(1.0, 0.0, 0.0) } else { v(0.0, 1.0, 0.0) }, LOW, 0.9);
                }
            }
            9 => {
                k.thing("rails", Kind::Stands, &["wagon"]);
                let line: Vec<Vec3> = (0..=20).map(|i| v(-112.0 + 12.0 * i as f32, RAILS, LOW + 0.2)).collect();
                parts::track(&mut k, &line);
                for (i, (u, full)) in [(-92.0f32, 0.0f32), (-79.6, 0.6), (72.0, 0.0), (84.4, 0.0), (96.8, 0.8)].into_iter().enumerate() {
                    k.thing(format!("wagon {i}"), Kind::Held, &["wagon", "rails"]);
                    k.twice(|k| parts::wagon(k, v(u, RAILS, LOW + 0.2), TURN, [[0.34, 0.24, 0.19], [0.30, 0.27, 0.24], [0.36, 0.23, 0.18]][i % 3], full));
                }
                k.thing("pond", Kind::Stands, &[]);
                put(&mut k, POND, LOW, 0.0);
                k.paint(M::Concrete, [0.50, 0.49, 0.46]);
                for (lo, hi) in [(v3(-13.6, -2.9, -7.6), v3(13.6, 0.35, -6.7)), (v3(-13.6, -2.9, 6.7), v3(13.6, 0.35, 7.6)), (v3(-13.6, -2.9, -6.7), v3(-12.7, 0.351, 6.7)), (v3(12.7, -2.9, -6.7), v3(13.6, 0.351, 6.7))] {
                    k.block(lo, hi, 0.05);
                }
            }
            _ => {
                for (i, (u, w, r)) in DEBRIS.into_iter().enumerate() {
                    k.thing(format!("debris {i}"), Kind::Stands, &[]);
                    put(&mut k, (u, w), if w > 14.0 { HIGH } else { LOW }, 0.7 * i as f32);
                    iron::debris(&mut k, r, 40 + i as i32);
                }
                for (i, (u, w, what, yaw)) in SCRAP.into_iter().enumerate() {
                    k.thing(format!("scrap {i}"), Kind::Stands, &[]);
                    put(&mut k, (u, w), if w > 14.0 { HIGH } else { LOW }, yaw);
                    iron::scrap(&mut k, what, 70 + i as i32);
                }
                boulders(&mut k, &g, &s, 46, (at(HEAP.0, HEAP.1).x, at(HEAP.0, HEAP.1).y, 52.0), (0.4, 1.7), [0.46, 0.40, 0.38], 1);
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
    let meadow = scene.grass.take();
    scene.grass = Some(Box::new(move |k, g, lo, side| {
        if let Some(t) = &meadow {
            t(k, g, lo, side);
        }
        weeds(k, g, lo, side, &full);
    }));
    (fine, scene)
}

/// Weeds in the cinders, more of them at the edge of the grass and along
/// walls; crumbs of slag and brick between them.
fn weeds(k: &mut Kit, g: &Ground, lo: Vec2, side: f32, full: &Boxes) {
    const E: f32 = 0.62;
    // (only the works)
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
            let track = out < 0.0 && off.abs() > 0.5 && off.abs() < 1.5;
            let foot = v3(p.x, g.at(p.x, p.y), p.y);
            let grass = o.kind == GRASS;
            let patch = 0.5 + 0.4 * noise2(p.x / 2.9, p.y / 2.9, 71.0) + 0.3 * noise2(p.x / 9.0, p.y / 9.0, 72.0);
            let wall = d(63) < 0.8 && !free(full, foot, 0.75, 0.4);
            let many = if wall { 0.55 } else if track { 0.02 } else if grass { 0.20 } else { 0.05 + 0.42 * smooth(0.45, 0.95, patch) };
            if d(64) > many {
                // crumbs
                if !grass && d(65) < 0.20 * patch && free(full, foot, 0.04, 0.2) {
                    let col = [[0.24, 0.22, 0.22], [0.40, 0.27, 0.21], [0.36, 0.34, 0.32]][(d(66) * 2.99) as usize];
                    parts::stone(k, foot, 0.05 + 0.20 * d(67).powi(4), s, col);
                }
                continue;
            }
            if !free(full, foot, 0.10, 0.4) {
                continue;
            }
            let dry = d(68);
            let t = 0.78 + 0.35 * d(69);
            let tint = [mix(0.50, 0.86, dry) * t, mix(0.50, 0.56, dry) * t, mix(0.55, 0.88, dry) * t];
            let z = (0.55 + 0.75 * d(70)) * if wall { 1.35 } else { 1.0 };
            let slope = g.slope(p.x, p.y);
            if wall && d(71) < 0.42 {
                // brambles
                parts::herb(k, foot, (1.5 * z, 1.0 * z), 6, s, slope, [0.42 * t, 0.48 * t, 0.46 * t]);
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
    [(-28.0f32, 4.0f32, 106.0f32, 4.2f32), (-72.0, 2.0, 94.0, 4.0), (5.0, -54.0, -8.0, 4.0), (23.7, 4.0, 56.0, 4.0), (30.0, 44.0, 110.0, 4.6), (-78.0, -132.0, 10.0, 3.8), (-60.0, -132.0, 10.0, 3.8)]
        .iter().any(|(w, a, b, r)| (q.y - w).abs() < *r && q.x > *a && q.x < *b)
}

/// Birches and willows that seeded themselves in the yard, in the halls below
/// holes in the roof, on the slag.
fn pioneers(k: &mut Kit, g: &Ground) {
    k.end();
    let full = boxes(k);
    k.thing("trees of the yard", Kind::Grows, &[]);
    let mut done: Vec<Vec2> = Vec::new();
    for i in 0..5200 {
        let d = |c: i32| dice(i, 300 + c);
        let q = vec2(mix(-150.0, 140.0, d(1)), mix(-104.0, 78.0, d(2)));
        let p = at(q.x, q.y);
        let grove = 0.5 + 0.5 * noise2(p.x / 17.0, p.y / 17.0, 61.0) + 0.25 * noise2(p.x / 6.0, p.y / 6.0, 62.0);
        let heap = (q - vec2(HEAP.0, HEAP.1)).length() < 42.0;
        // lanes for flying, the pad, the rails
        let lane = lane(q) || (q.y - RAILS).abs() < 3.2 || (q.y + 25.0).abs() < 7.0 && q.x < 4.0 || (q.x + 3.0).abs() < 6.0 && q.y < 0.0 || (q.y - 58.0).abs() < 5.0 || (q.x - POND.0).abs() < 15.0 && (q.y - POND.1).abs() < 9.0;
        if lane || d(3) > smooth(0.40, 0.80, grove) * if heap { 0.55 } else { 0.8 } {
            continue;
        }
        let h = 0.9 + 8.0 * d(4).powi(2) * smooth(0.45, 0.95, grove);
        let foot = v3(p.x, g.at(p.x, p.y), p.y);
        if done.iter().any(|o| o.distance(p) < 1.2 + 0.28 * h) || g.slope(p.x, p.y).y < 0.72 || !free(&full, foot, 0.35 + h * 0.16, h) {
            continue;
        }
        done.push(p);
        tree(k, foot, h, 9000 + i, false);
    }
    // bushes crowd along walls and scrap
    for i in 0..9000 {
        let d = |c: i32| dice(i, 400 + c);
        let q = vec2(mix(-118.0, 134.0, d(1)), mix(-100.0, 76.0, d(2)));
        let p = at(q.x, q.y);
        let foot = v3(p.x, g.at(p.x, p.y), p.y);
        let h = 0.8 + 1.5 * d(3).powi(2);
        let near = !free(&full, foot, 1.9, 0.6) && free(&full, foot, 0.25 + 0.30 * h, h);
        let lane = (q.y - RAILS).abs() < 2.6 || lane(q) || SHED.0 - 27.0 < q.x && q.x < SHED.0 + 27.0 && (q.y - SHED.1).abs() < 20.0 && (q.y - SHED.1).abs() > 14.0 && (q.x / 9.0).sin() > 0.6;
        if !near || lane || road(q).0 < 0.8 || d(4) > 0.25 + 0.7 * noise2(p.x / 7.0, p.y / 7.0, 63.0) || g.slope(p.x, p.y).y < 0.8 || done.iter().any(|o| o.distance(p) < 0.9 + 0.3 * h) {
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
    // along a nave of the mill to the south-east
    let mill = |i: usize| { let w = [-78.0f32, -60.0][i]; [p(-114.0, w, 4.0), p(-101.0, w, 2.8), p(-78.0, w, 3.2), p(-55.0, w, 3.2), p(-32.0, w, 3.2), p(-9.0, w, 2.8), p(4.0, w, 4.0)] };
    // across the casting hall, the engines, through the shed, below the bins
    let cast = [p(13.0, -28.0, 3.4), p(20.0, -28.0, 2.6), p(30.0, -28.0, 3.4), p(40.0, -28.0, 2.6), p(50.0, -28.0, 3.6)];
    let engines = [p(70.0, -27.0, 3.4), p(78.0, -27.0, 2.6), p(86.0, -27.0, 3.4), p(94.0, -27.0, 2.6), p(102.0, -27.0, 3.8)];
    let shed = [p(12.0, -72.0, 3.6), p(23.0, -72.0, 2.5), p(50.0, -72.0, 2.8), p(77.0, -72.0, 2.5), p(88.0, -72.0, 4.0)];
    let bins = [p(48.0, 30.0, 3.6), p(60.0, 30.0, 2.7), p(78.0, 30.0, 2.7), p(96.0, 30.0, 2.7), p(106.0, 32.0, 4.0)];
    let vault = [p(-48.0, 5.0, 3.6), p(-36.5, 5.0, 2.6), p(-23.5, 5.0, 2.6), p(-12.0, 4.0, 3.8)];
    let hoist = [p(14.0, 23.7, 4.0), p(30.0, 23.7, 3.4), p(46.0, 24.0, 4.0)];
    // around the chimney of the mill, and the high one
    let ring = |c: (f32, f32), r: f32, from: f32, n: usize, y0: f32, y1: f32| (0..=n).map(|i| { let a = from + PI * 0.5 * i as f32; let q = at(c.0 + r * a.cos(), c.1 + r * a.sin()); v3(q.x, LOW + mix(y0, y1, i as f32 / n as f32), q.y) }).collect::<Vec<_>>();
    let heap = [p(-60.0, 24.0, 5.0), p(-80.0, 34.0, 5.0), p(-98.0, 42.0, 4.5), p(-122.0, 40.0, 5.0)];
    let yard = [p(-60.0, -22.0, 3.4), p(-96.0, -26.0, 3.6)];
    let far = [p(-122.0, -34.0, 5.0), p(-140.0, -56.0, 5.0), p(-132.0, -77.0, 4.5)];
    let west = [p(-126.0, -40.0, 5.0), p(-128.0, -62.0, 5.0)];
    let east = [p(112.0, -50.0, 5.0), p(110.0, -76.0, 4.0), p(92.0, -96.0, 5.0), p(60.0, -96.0, 5.0), p(24.0, -95.0, 5.0)];
    let list: Vec<(&str, Vec<Vec3>)> = vec![
        ("RollingThunder", run(&[&yard, &far, &mill(0), &shed, &[p(112.0, -58.0, 5.0), p(108.0, -40.0, 6.0)], &back(&engines)[1..], &back(&cast), &[p(-4.0, -24.0, 4.0)]])),
        ("CinderMile", run(&[&[p(-52.0, -14.0, 3.6)], &vault, &[p(-8.0, -22.0, 4.0)], &cast, &engines, &east, &[p(6.0, -88.0, 4.5)], &back(&mill(1)), &[p(-124.0, -40.0, 5.0), p(-100.0, -20.0, 4.0), p(-60.0, -20.0, 4.0), p(-30.0, -24.0, 4.0)]])),
        ("SlagAndSparks", run(&[&[p(-50.0, -10.0, 4.0)], &heap[1..], &[p(-130.0, -50.0, 5.0)], &mill(1), &[p(20.0, -51.5, 15.0), p(56.0, -51.5, 15.0), p(92.0, -51.5, 15.0), p(114.0, -44.0, 9.0), p(122.0, -8.0, 6.0), p(125.0, 18.0, 5.6), p(117.0, 30.0, 4.6)], &back(&bins), &back(&hoist)])),
        ("HoistAndHammer", run(&[&[p(-50.0, -12.0, 4.6), p(-57.0, 8.0, 6.0), p(-46.0, 26.0, 5.0), p(-20.0, 27.0, 5.0)], &hoist, &bins, &[p(116.0, 24.0, 5.0), p(119.0, -8.0, 6.0)], &back(&engines), &back(&cast), &[p(4.0, -48.0, 4.0), p(4.0, -66.0, 3.6)], &shed[1..]])),
        ("TerraceTwist", run(&[&[p(-58.0, -10.0, 4.0)], &vault, &[p(-4.0, -6.0, 5.0), p(-6.0, -40.0, 5.0), p(-2.0, -60.0, 4.0)], &back(&mill(1))[1..], &[p(-122.0, -34.0, 5.0), p(-100.0, 0.0, 6.0)], &back(&heap)[1..], &[p(-46.0, 28.0, 5.0), p(0.0, 26.0, 5.0)], &hoist, &bins])),
        ("BlastRound", run(&[&yard, &west, &mill(1), &[p(12.0, -50.0, 5.0)], &[p(6.0, -30.0, 5.0)], &cast[1..], &[p(60.0, -28.0, 4.0)], &engines, &[p(118.0, -8.0, 6.0), p(116.0, 24.0, 5.0)], &back(&bins)])),
        ("NaveRun", run(&[&yard, &far, &mill(0), &[p(12.0, -69.0, 4.4)], &back(&mill(1))])),
        ("VaultDash", run(&[&[p(-52.0, -12.0, 3.6)], &vault, &[p(-2.0, -10.0, 4.0), p(-6.0, -34.0, 3.6), p(-30.0, -34.0, 3.6)]])),
        ("StraightThrough", run(&[&[p(-34.0, -14.0, 4.0), p(-10.0, -10.0, 5.0), p(2.0, -28.0, 4.0)], &cast, &engines])),
        ("UnderTheBins", run(&[&[p(-56.0, 0.0, 6.0), p(-46.0, 26.0, 5.0), p(-10.0, 27.0, 5.0)], &hoist, &bins, &[p(116.0, 44.0, 6.0), p(96.0, 52.0, 5.0), p(50.0, 52.0, 5.0)]])),
        ("SawtoothSprint", run(&[&[p(-34.0, -40.0, 4.0), p(-8.0, -48.0, 4.0), p(2.0, -68.0, 4.0)], &shed, &[p(112.0, -90.0, 6.0), p(80.0, -98.0, 6.0), p(30.0, -97.0, 6.0)]])),
        ("ChimneyScrew", run(&[&[p(-52.0, -24.0, 6.0)], &ring((-58.0, -40.5), 8.5, 0.5, 9, 14.0, 34.0), &[p(-90.0, -20.0, 16.0)]])),
        ("CrownOfTheFurnace", run(&[&[p(-48.0, -22.0, 7.0), p(-62.0, -8.0, 11.0), p(-48.0, 8.0, 17.0), p(-16.0, -4.0, 26.0), p(8.0, -24.0, 38.0)], &ring((30.0, -1.0), 14.0, -PI * 0.5, 5, 41.0, 43.0), &[p(40.0, -40.0, 34.0), p(4.0, -36.0, 24.0)]])),
        ("SlagPeak", run(&[&[p(-50.0, -10.0, 4.0)], &heap, &[p(-136.0, 10.0, 6.0), p(-110.0, 4.0, 5.0), p(-94.0, 26.0, 6.0), p(-92.0, 52.0, 6.0), p(-66.0, 62.0, 5.0)]])),
        ("PondSkimmer", run(&[&[p(-30.0, -40.0, 4.0), p(2.0, -47.0, 4.0), p(50.0, -46.5, 5.0), p(90.0, -56.0, 5.0), p(106.0, -66.0, 3.6), v(106.0, -76.0, LOW + 2.4), p(104.0, -92.0, 4.0), p(80.0, -96.0, 5.0)]])),
        ("GasMainWeave", run(&[&[p(-20.0, -42.0, 5.0), p(8.0, -42.0, 5.0), p(25.0, -51.5, 5.0), p(41.0, -47.0, 5.0), p(57.0, -52.0, 5.0), p(73.0, -53.0, 5.0), p(90.0, -52.0, 5.0), p(108.0, -44.0, 6.0)]])),
        ("FirstShift", run(&[&yard, &[p(-116.0, -10.0, 5.0), p(-96.0, 0.0, 5.0), p(-60.0, -6.0, 4.0), p(-34.0, -18.0, 4.0), p(-6.0, -30.0, 4.0)]])),
        ("NightWatch", run(&[&[p(-60.0, 0.0, 6.0), p(-50.0, 24.0, 5.0), p(-40.0, 56.0, 5.0), p(-14.0, 58.0, 4.0), p(30.0, 58.0, 4.0), p(80.0, 58.0, 4.0), p(108.0, 46.0, 6.0), p(110.0, 26.0, 5.0), p(100.0, 20.0, 5.0)]])),
    ];
    (list, 12.0, None, "src/places/forge_courses.in")
}

#[test]
#[ignore]
fn bake_forge() {
    crate::look::shade::bake(&make().1, &std::env::var("LIGHT").expect("LIGHT: where to write"));
}

/// Nothing clips, floats or flickers.
#[test]
fn built_well() {
    let (_, s) = make();
    let f = crate::look::check::faults(&s.kit, |x, z| s.ground.at(x, z));
    assert!(f.is_empty(), "{} faults:\n{}", f.len(), f.join("\n"));
}

#[cfg(test)]
pub fn probes() -> (Vec<(Vec3, Vec3)>, Vec<Vec3>) {
    let open = vec![
        // along the mill, across the casting hall, through the old furnace, below the bins
        (v(-104.0, -78.0, LOW + 2.8), v(-6.0, -78.0, LOW + 2.8)),
        (v(16.0, -28.0, LOW + 2.6), v(44.0, -28.0, LOW + 2.6)),
        (v(-40.0, 5.0, LOW + 2.6), v(-20.0, 5.0, LOW + 2.6)),
        (v(56.0, 30.0, HIGH + 2.7), v(100.0, 30.0, HIGH + 2.7)),
    ];
    // the terrace, and in the slag
    (open, vec![v(30.0, 50.0, 4.0), v(HEAP.0, HEAP.1, 5.0)])
}
