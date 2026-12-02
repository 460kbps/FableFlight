//! The boats' and ships' models, built here from their dimensions: a lofted
//! hull (antifouling below the boot-top, the instance's paint above, a deck
//! on top) and the boxes, cylinders and sails of what stands on it. Each type
//! has a near model and a light far one (a dozen hull stations instead of
//! some forty, no small fittings). Materials are inst.wgsl's `boat_surface`
//! codes (`mat`); the paint colours given here are the fixed ones (decks,
//! deckhouses, antifouling), the hull's and the funnel's come per instance.
//!
//! Body frame as everywhere in the game: x to starboard, y up from the
//! waterline, z aft; the origin amidships on the waterline (for the sails,
//! at their pivot).
//!
//! Dimensions are those of common types, rounded: a Panamax-size container
//! ship (about 200 x 32 m, 11 m draught, four tiers on deck), a product
//! tanker (about 183 x 32 m, the "MR" size), a Supramax bulk carrier (about
//! 190 x 32 m, four deck cranes), a ro-pax ferry (about 175 x 28 m), a
//! double-ended car ferry (about 60 x 15 m, scaled per route), an 11 m
//! cruising sloop (mast some 15 m above the water), a 10 m motor cruiser and
//! a 6 m open runabout. They are generic, after no particular ship.

use crate::render::MeshVertex;
use glam::Vec3;

/// inst.wgsl `boat_surface` materials (vertex colour alpha).
pub mod mat {
    pub const HULL: f32 = 2.50;
    pub const BOTTOM: f32 = 2.55;
    pub const PAINT: f32 = 2.60;
    pub const WINDOWS: f32 = 2.62;
    pub const GLAZING: f32 = 2.63;
    pub const DECK: f32 = 2.65;
    pub const TEAK: f32 = 2.67;
    pub const GLASS: f32 = 2.70;
    pub const BOXES: f32 = 2.75;
    pub const SAIL: f32 = 2.80;
    pub const METAL: f32 = 2.85;
    pub const BLACK: f32 = 2.90;
    pub const FUNNEL: f32 = 2.95;
}

pub type MeshData = (Vec<MeshVertex>, Vec<u32>);

/// Linear colours.
const WHITE: [f32; 3] = [0.62, 0.62, 0.6];
const ANTIFOUL: [f32; 3] = [0.22, 0.03, 0.02];
const BOOT: [f32; 3] = [0.02, 0.02, 0.02];
const GREEN_DECK: [f32; 3] = [0.05, 0.12, 0.06];
const RED_DECK: [f32; 3] = [0.16, 0.035, 0.025];
const GREY_DECK: [f32; 3] = [0.12, 0.12, 0.11];
const ORANGE: [f32; 3] = [0.75, 0.2, 0.02];
const YELLOW: [f32; 3] = [0.6, 0.42, 0.03];
const TEAK: [f32; 3] = [0.32, 0.17, 0.07];
const METAL: [f32; 3] = [0.6, 0.6, 0.62];

fn c(rgb: [f32; 3], m: f32) -> [f32; 4] {
    [rgb[0], rgb[1], rgb[2], m]
}

#[derive(Default)]
pub struct Mb {
    pub v: Vec<MeshVertex>,
    pub i: Vec<u32>,
}

impl Mb {
    fn vert(&mut self, p: Vec3, n: Vec3, col: [f32; 4]) -> u32 {
        self.v.push(MeshVertex { pos: p.into(), nrm: n.into(), col });
        self.v.len() as u32 - 1
    }

    /// A flat polygon (convex, in order).
    pub fn poly(&mut self, p: &[Vec3], col: [f32; 4]) {
        let mut n = Vec3::ZERO;
        for k in 1..p.len() - 1 {
            n += (p[k] - p[0]).cross(p[k + 1] - p[0]);
        }
        let n = n.normalize_or_zero();
        let b = self.v.len() as u32;
        for q in p {
            self.vert(*q, n, col);
        }
        for k in 1..p.len() as u32 - 1 {
            self.i.extend([b, b + k, b + k + 1]);
        }
    }

    /// An axis-aligned box.
    pub fn cuboid(&mut self, lo: Vec3, hi: Vec3, col: [f32; 4]) {
        self.block(lo, hi, 0.0, 0.0, col);
    }

    /// A box whose top is `inset_x`, `inset_z` smaller on each side (a
    /// tapered funnel, a deckhouse with sloping fronts). No bottom face.
    pub fn block(&mut self, lo: Vec3, hi: Vec3, inset_x: f32, inset_z: f32, col: [f32; 4]) {
        let b = |x: bool, z: bool| Vec3::new(if x { hi.x } else { lo.x }, lo.y, if z { hi.z } else { lo.z });
        let t = |x: bool, z: bool| Vec3::new(if x { hi.x - inset_x } else { lo.x + inset_x }, hi.y, if z { hi.z - inset_z } else { lo.z + inset_z });
        self.poly(&[b(false, true), b(true, true), t(true, true), t(false, true)], col);
        self.poly(&[b(true, false), b(false, false), t(false, false), t(true, false)], col);
        self.poly(&[b(true, true), b(true, false), t(true, false), t(true, true)], col);
        self.poly(&[b(false, false), b(false, true), t(false, true), t(false, false)], col);
        self.poly(&[t(false, true), t(true, true), t(true, false), t(false, false)], col);
    }

    /// A box from `a` to `b` (its middle line), `w` wide and `h` high (a
    /// boom, a crane's jib, a stay).
    pub fn beam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, col: [f32; 4]) {
        let d = (b - a).normalize_or_zero();
        let s = if d.y.abs() > 0.95 { Vec3::X } else { d.cross(Vec3::Y).normalize() };
        let u = s.cross(d).normalize();
        let (s, u) = (s * 0.5 * w, u * 0.5 * h);
        let q = [a - s - u, a + s - u, a + s + u, a - s + u];
        let r = [b - s - u, b + s - u, b + s + u, b - s + u];
        for k in 0..4 {
            let k1 = (k + 1) % 4;
            self.poly(&[q[k], q[k1], r[k1], r[k]], col);
        }
        self.poly(&[q[3], q[2], q[1], q[0]], col);
        self.poly(&[r[0], r[1], r[2], r[3]], col);
    }

    /// An upright cylinder (a mast, a funnel, a crane's post), `n` sides.
    pub fn cylinder(&mut self, base: Vec3, r0: f32, r1: f32, h: f32, n: usize, col: [f32; 4]) {
        let ring = |k: usize, r: f32, y: f32| {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            base + Vec3::new(a.cos() * r, y, a.sin() * r)
        };
        let b = self.v.len() as u32;
        for k in 0..=n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            let nrm = Vec3::new(a.cos(), (r0 - r1) / h.max(1e-3), a.sin()).normalize();
            self.vert(ring(k, r0, 0.0), nrm, col);
            self.vert(ring(k, r1, h), nrm, col);
        }
        for k in 0..n as u32 {
            let (p, q) = (b + 2 * k, b + 2 * k + 2);
            self.i.extend([p, q, q + 1, p, q + 1, p + 1]);
        }
        let top: Vec<Vec3> = (0..n).map(|k| ring(n - 1 - k, r1, h)).collect();
        self.poly(&top, col);
    }

    /// A smooth surface over a grid of points (rows of equal length), its
    /// normals averaged over the grid; `bands` colours the rows (j) between
    /// two indices, the rows on a boundary kept twice so the colours (and
    /// materials) do not blend.
    pub fn grid(&mut self, rows: &[Vec<Vec3>], bands: &[(usize, usize, [f32; 4])], flip: bool) {
        let (ni, nj) = (rows.len(), rows[0].len());
        let mut nrm = vec![Vec3::ZERO; ni * nj];
        for i in 0..ni - 1 {
            for j in 0..nj - 1 {
                let (a, b, cc, d) = (rows[i][j], rows[i + 1][j], rows[i + 1][j + 1], rows[i][j + 1]);
                let mut n = (b - a).cross(d - a) + (d - cc).cross(b - cc);
                if flip {
                    n = -n;
                }
                for (ii, jj) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)] {
                    nrm[ii * nj + jj] += n;
                }
            }
        }
        for &(j0, j1, col) in bands {
            let b = self.v.len() as u32;
            let w = (j1 - j0 + 1) as u32;
            for row in rows.iter().enumerate() {
                for j in j0..=j1 {
                    self.vert(row.1[j], nrm[row.0 * nj + j].normalize_or_zero(), col);
                }
            }
            for i in 0..ni as u32 - 1 {
                for j in 0..w - 1 {
                    let (a, bb) = (b + i * w + j, b + (i + 1) * w + j);
                    if flip {
                        self.i.extend([a, a + 1, bb + 1, a, bb + 1, bb]);
                    } else {
                        self.i.extend([a, bb, bb + 1, a, bb + 1, a + 1]);
                    }
                }
            }
        }
    }

    /// A triangular sail from `tack` (luff foot), `head` and `clew`, bellied
    /// `camber` (share of the chord) to +x; double-sided by the shader.
    pub fn sail(&mut self, tack: Vec3, head: Vec3, clew: Vec3, camber: f32, n: usize, col: [f32; 4]) {
        let mut rows = Vec::new();
        for i in 0..=n {
            let v = i as f32 / n as f32;
            // Luff and leech points at this height, the chord between.
            let luff = tack.lerp(head, v);
            let leech = clew.lerp(head, v);
            let chord = (leech - luff).length();
            let row: Vec<Vec3> = (0..=4)
                .map(|j| {
                    let u = j as f32 / 4.0;
                    let p = luff.lerp(leech, u);
                    p + Vec3::X * (camber * chord * (std::f32::consts::PI * u).sin() * (1.0 - 0.4 * u))
                })
                .collect();
            rows.push(row);
        }
        self.grid(&rows, &[(0, 4, col)], false);
    }

    pub fn finish(self) -> MeshData {
        (self.v, self.i)
    }
}

/// A hull's shape, along its length (u 0 at the bow, 1 at the stern).
pub struct Hull {
    pub len: f32,
    pub beam: f32,
    pub draft: f32,
    /// freeboard amidships, and the sheer: extra height at the bow and stern
    pub free: f32,
    pub sheer: (f32, f32),
    /// how far aft the bow's taper runs, and from where the stern's starts
    pub bow: f32,
    pub stern: f32,
    /// the transom's half breadth, a share of the beam's
    pub transom: f32,
    /// deadrise: the bottom's rise to the bilge, a share of the draught (0 flat, ~0.6 a V hull)
    pub vee: f32,
    /// flare: the deck edge beyond the waterline at the bow (share of half beam)
    pub flare: f32,
    /// a bow at both ends (double-ended ferry)
    pub double: bool,
    pub deck: [f32; 4],
    pub bottom: [f32; 3],
}

impl Hull {
    fn half(&self, u: f32) -> f32 {
        let hb = 0.5 * self.beam;
        if u < self.bow {
            let t = u / self.bow;
            hb * (1.0 - (1.0 - t).powf(2.2)).max(0.015)
        } else if u > self.stern {
            let t = (u - self.stern) / (1.0 - self.stern);
            if self.double {
                hb * (1.0 - t.powf(2.2)).max(0.015)
            } else {
                hb * (1.0 - (1.0 - self.transom) * t * t)
            }
        } else {
            hb
        }
    }
    fn height(&self, u: f32) -> f32 {
        let f = self.free;
        let a = (1.0 - u / 0.35).max(0.0);
        let b = ((u - 0.7) / 0.3).max(0.0);
        f + self.sheer.0 * a * a + self.sheer.1 * b * b
    }
    fn z(&self, u: f32) -> f32 {
        (u - 0.5) * self.len
    }
    /// The deck's edge at u (starboard).
    pub fn edge(&self, u: f32) -> Vec3 {
        Vec3::new(self.half(u), self.height(u), self.z(u))
    }
    /// The deck height at a length along (from the bow, m).
    pub fn deck_at(&self, z: f32) -> f32 {
        self.height((z / self.len + 0.5).clamp(0.0, 1.0))
    }

    /// The hull's starboard side: a section per station, keel to deck edge.
    fn section(&self, u: f32) -> Vec<Vec3> {
        let hb = self.half(u);
        let end = if self.double { u.min(1.0 - u) } else { u };
        // The waterline is finer than the deck at the ends (flare).
        let fl = self.flare * (1.0 - (end / self.bow.max(0.01)).min(1.0));
        let hw = hb * (1.0 - fl);
        // The stem and the stern rise from the keel.
        let t = self.draft * (end / 0.06).min(1.0).powf(0.5) * if !self.double && u > 0.92 { 1.0 - (u - 0.92) / 0.08 * 0.75 } else { 1.0 };
        let t = t.max(0.05);
        let z = self.z(u);
        let top = self.height(u);
        vec![
            Vec3::new(0.0, -t, z),
            Vec3::new(hw * 0.55, -t + t * self.vee * 0.55, z),
            Vec3::new(hw * 0.97, -t * (0.42 - 0.25 * self.vee).max(0.12), z),
            Vec3::new(hw, -0.02, z),
            Vec3::new(hw + (hb - hw) * 0.12, (0.06 * self.free).clamp(0.12, 0.6), z),
            Vec3::new(hw + (hb - hw) * 0.12, (0.06 * self.free).clamp(0.12, 0.6), z),
            Vec3::new(hb, top, z),
        ]
    }

    /// Lofts the hull: both sides, the transom, the deck.
    pub fn build(&self, m: &mut Mb, stations: usize, hull_col: [f32; 4]) {
        let us: Vec<f32> = (0..=stations)
            .map(|i| {
                let t = i as f32 / stations as f32;
                // (More stations at the ends, where the shape changes.)
                0.5 - 0.5 * (std::f32::consts::PI * t).cos()
            })
            .collect();
        let rows: Vec<Vec<Vec3>> = us.iter().map(|&u| self.section(u)).collect();
        let bands = [(0usize, 3usize, c(self.bottom, mat::BOTTOM)), (3, 4, c(BOOT, mat::BOTTOM)), (5, 6, hull_col)];
        // (Rows run aft, points up the section: flipped, the normals face out.)
        m.grid(&rows, &bands, true);
        let mirror: Vec<Vec<Vec3>> = rows.iter().map(|r| r.iter().map(|p| Vec3::new(-p.x, p.y, p.z)).collect()).collect();
        m.grid(&mirror, &bands, false);
        // Deck: between the two deck edges.
        let deck: Vec<Vec<Vec3>> = us.iter().map(|&u| {
            let e = self.edge(u);
            vec![Vec3::new(-e.x, e.y, e.z), Vec3::new(0.0, e.y + 0.004 * self.beam, e.z), e]
        }).collect();
        m.grid(&deck, &[(0, 2, self.deck)], false);
        if !self.double {
            // The transom.
            let s = rows.last().unwrap();
            let mut ring: Vec<Vec3> = s.iter().rev().copied().collect();
            ring.extend(s.iter().skip(1).map(|p| Vec3::new(-p.x, p.y, p.z)));
            let z = s[0].z;
            // (Fanned from the middle at the boot-top: the outline is not convex.)
            let ctr = Vec3::new(0.0, 0.3 * self.free, z);
            let b = m.v.len() as u32;
            m.vert(ctr, Vec3::Z, hull_col);
            for p in &ring {
                m.vert(*p, Vec3::Z, hull_col);
            }
            let n = ring.len() as u32;
            for k in 0..n {
                m.i.extend([b, b + 1 + (k + 1) % n, b + 1 + k]);
            }
        }
    }
}

/// A deckhouse: stacked tiers, each `deck` high, set back `step` on every
/// side, `win` its walls' material (windows or glazing), a flat roof.
#[allow(clippy::too_many_arguments)]
fn deckhouse(m: &mut Mb, x: f32, z0: f32, z1: f32, y0: f32, tiers: usize, deck: f32, step: f32, col: [f32; 3], win: f32) {
    for k in 0..tiers {
        let s = step * k as f32;
        let (lo, hi) = (Vec3::new(-x + s, y0 + deck * k as f32, z0 + s), Vec3::new(x - s, y0 + deck * (k + 1) as f32, z1 - s * 0.3));
        m.cuboid(lo, hi, c(col, win));
    }
}

/// Lifeboats in their davits along a deck, `n` a side.
fn lifeboats(m: &mut Mb, x: f32, y: f32, z0: f32, z1: f32, n: usize, len: f32) {
    for k in 0..n {
        let z = z0 + (z1 - z0) * (k as f32 + 0.5) / n as f32;
        for s in [-1.0f32, 1.0] {
            m.block(Vec3::new(s * x - 1.4, y, z - 0.5 * len), Vec3::new(s * x + 1.4, y + 2.4, z + 0.5 * len), 0.5, 0.8, c(ORANGE, mat::PAINT));
        }
    }
}

/// A funnel: tapered, in the company's colours, sooty at the top.
fn funnel(m: &mut Mb, z: f32, y0: f32, h: f32, w: f32, l: f32) {
    m.block(Vec3::new(-0.5 * w, y0, z - 0.5 * l), Vec3::new(0.5 * w, y0 + h * 0.85, z + 0.5 * l), 0.05 * w, 0.08 * l, c([1.0; 3], mat::FUNNEL));
    m.block(Vec3::new(-0.45 * w, y0 + h * 0.85, z - 0.42 * l), Vec3::new(0.45 * w, y0 + h, z + 0.42 * l), 0.02, 0.02, c([0.02; 3], mat::BLACK));
}

/// A ship's bridge (a deck on the deckhouse, `house` half wide), glazed
/// across the front and out to its wings, and a radar mast on its top.
#[allow(clippy::too_many_arguments)]
fn bridge_top(m: &mut Mb, house: f32, half: f32, z0: f32, z1: f32, y: f32, mast: f32) {
    m.cuboid(Vec3::new(-house, y - 2.8, z0 + 2.9), Vec3::new(house, y - 0.2, z1), c(WHITE, mat::WINDOWS));
    m.cuboid(Vec3::new(-half, y - 2.6, z0), Vec3::new(half, y - 0.2, z0 + 3.0), c(WHITE, mat::GLAZING));
    m.cuboid(Vec3::new(-half, y - 0.2, z0), Vec3::new(half, y, z1), c(WHITE, mat::PAINT));
    let zm = 0.5 * (z0 + z1);
    m.beam(Vec3::new(0.0, y, zm), Vec3::new(0.0, y + mast, zm), 0.5, 0.5, c(WHITE, mat::PAINT));
    m.beam(Vec3::new(-3.0, y + 0.6 * mast, zm), Vec3::new(3.0, y + 0.6 * mast, zm), 0.3, 0.2, c(WHITE, mat::PAINT));
}

// -------------------------------------------------------------- the types

fn container_ship(far: bool) -> MeshData {
    let h = Hull { len: 200.0, beam: 32.2, draft: 11.0, free: 8.0, sheer: (3.5, 1.0), bow: 0.22, stern: 0.86, transom: 0.85, vee: 0.0, flare: 0.25, double: false, deck: c(GREY_DECK, mat::DECK), bottom: ANTIFOUL };
    let mut m = Mb::default();
    h.build(&mut m, if far { 12 } else { 40 }, c([1.0; 3], mat::HULL));
    // Accommodation aft (a fifth of the way from the stern), bridge on top.
    let (za, zb) = (55.0, 68.0);
    let y0 = h.deck_at(za);
    deckhouse(&mut m, 12.0, za, zb, y0, 7, 2.8, 0.0, WHITE, mat::WINDOWS);
    let top = y0 + 7.0 * 2.8;
    bridge_top(&mut m, 12.0, 16.1, za, zb, top + 2.8, 9.0);
    funnel(&mut m, zb + 2.5, y0, 22.0, 6.0, 5.0);
    // Containers: bays of 40-foot boxes, 12 across, ahead of the deckhouse
    // (two bays aft of it), stacked from the hatch covers (the 4th tier up).
    let mut k = -7i32;
    while (k as f32) * 12.5 < za - 13.0 {
        let z0 = k as f32 * 12.5;
        // (Four to six tiers, fewer up the bow where the deck is narrower.)
        let tiers = if k < -5 { 3 } else { 4 + ((k * 7 + 3).rem_euclid(3)) as i32 };
        let rows = if k < -5 { 8 } else { 12 };
        let w = rows as f32 * 2.44 * 0.5;
        let y = 4.0 * 2.59;
        m.cuboid(Vec3::new(-w - 0.3, y - 1.8, z0 - 0.2), Vec3::new(w + 0.3, y, z0 + 12.4), c(GREY_DECK, mat::PAINT));
        m.cuboid(Vec3::new(-w, y, z0), Vec3::new(w, y + tiers as f32 * 2.59, z0 + 12.19), c([1.0; 3], mat::BOXES));
        if !far && k % 2 == 0 {
            // Lashing bridges between the bays.
            m.cuboid(Vec3::new(-w, y, z0 - 0.3), Vec3::new(w, y + 2.0 * 2.59, z0 - 0.1), c(YELLOW, mat::PAINT));
        }
        k += 1;
    }
    for k in 6..8 {
        let z0 = k as f32 * 12.5;
        let y = 4.0 * 2.59;
        m.cuboid(Vec3::new(-14.6, y, z0), Vec3::new(14.6, y + 3.0 * 2.59, z0 + 12.19), c([1.0; 3], mat::BOXES));
    }
    if !far {
        // Forecastle breakwater and the anchors' hawse pipes.
        m.block(Vec3::new(-12.0, h.deck_at(-80.0), -82.0), Vec3::new(12.0, h.deck_at(-80.0) + 2.5, -80.5), 0.0, 0.6, c(WHITE, mat::PAINT));
        for s in [-1.0f32, 1.0] {
            m.cuboid(Vec3::new(s * 6.0 - 0.8, h.deck_at(-90.0) - 4.0, -91.5), Vec3::new(s * 6.0 + 0.8, h.deck_at(-90.0) - 2.2, -89.5), c(BOOT, mat::BLACK));
        }
        lifeboats(&mut m, 13.0, y0 + 2.8, zb - 6.0, zb - 1.0, 1, 8.0);
    }
    m.finish()
}

fn tanker(far: bool) -> MeshData {
    let h = Hull { len: 183.0, beam: 32.2, draft: 11.5, free: 6.5, sheer: (3.0, 0.8), bow: 0.18, stern: 0.88, transom: 0.85, vee: 0.0, flare: 0.2, double: false, deck: c(GREEN_DECK, mat::DECK), bottom: ANTIFOUL };
    let mut m = Mb::default();
    h.build(&mut m, if far { 12 } else { 40 }, c([1.0; 3], mat::HULL));
    let (za, zb) = (64.0, 78.0);
    let y0 = h.deck_at(za);
    deckhouse(&mut m, 12.0, za, zb, y0, 6, 2.8, 0.0, WHITE, mat::WINDOWS);
    bridge_top(&mut m, 12.0, 16.1, za, zb, y0 + 6.0 * 2.8 + 2.8, 8.0);
    funnel(&mut m, zb + 5.0, y0, 19.0, 5.5, 6.0);
    // The catwalk down the middle, the pipes along it, the manifold amidships.
    let yd = h.deck_at(0.0);
    if !far {
        m.cuboid(Vec3::new(-0.8, yd + 2.0, -78.0), Vec3::new(0.8, yd + 2.3, za), c(WHITE, mat::PAINT));
        for x in [-3.0f32, -2.0, 2.0, 3.0] {
            m.beam(Vec3::new(x, yd + 0.6, -80.0), Vec3::new(x, yd + 0.6, za - 2.0), 0.6, 0.6, c(GREEN_DECK, mat::PAINT));
        }
        m.cuboid(Vec3::new(-14.0, yd, -4.0), Vec3::new(14.0, yd + 1.6, 4.0), c(RED_DECK, mat::PAINT));
        m.cylinder(Vec3::new(0.0, yd, -5.0), 0.4, 0.3, 9.0, 8, c(WHITE, mat::PAINT));
        m.beam(Vec3::new(0.0, yd + 8.0, -5.0), Vec3::new(10.0, yd + 4.0, -2.0), 0.5, 0.5, c(WHITE, mat::PAINT));
        m.cylinder(Vec3::new(0.0, h.deck_at(-82.0), -82.0), 0.6, 0.4, 10.0, 8, c(WHITE, mat::PAINT));
        lifeboats(&mut m, 13.0, y0 + 2.8, zb - 6.0, zb - 1.0, 1, 8.0);
        // Hatches and vents in a row each side.
        for k in 0..12 {
            let z = -72.0 + k as f32 * 11.0;
            for s in [-1.0f32, 1.0] {
                m.cuboid(Vec3::new(s * 8.0 - 0.6, yd, z - 0.6), Vec3::new(s * 8.0 + 0.6, yd + 1.0, z + 0.6), c(GREEN_DECK, mat::PAINT));
            }
        }
    } else {
        m.cuboid(Vec3::new(-14.0, yd, -4.0), Vec3::new(14.0, yd + 1.6, 4.0), c(RED_DECK, mat::PAINT));
    }
    m.finish()
}

fn bulker(far: bool) -> MeshData {
    let h = Hull { len: 190.0, beam: 32.2, draft: 12.0, free: 6.5, sheer: (3.5, 0.8), bow: 0.18, stern: 0.88, transom: 0.85, vee: 0.0, flare: 0.2, double: false, deck: c(RED_DECK, mat::DECK), bottom: ANTIFOUL };
    let mut m = Mb::default();
    h.build(&mut m, if far { 12 } else { 40 }, c([1.0; 3], mat::HULL));
    let (za, zb) = (66.0, 80.0);
    let y0 = h.deck_at(za);
    deckhouse(&mut m, 12.0, za, zb, y0, 6, 2.8, 0.0, WHITE, mat::WINDOWS);
    bridge_top(&mut m, 12.0, 16.1, za, zb, y0 + 6.0 * 2.8 + 2.8, 8.0);
    funnel(&mut m, zb + 5.0, y0, 19.0, 5.5, 6.0);
    // Five holds under their hatch covers; four cranes between them.
    let yd = h.deck_at(0.0);
    for k in 0..5 {
        let z = -68.0 + k as f32 * 26.5;
        m.block(Vec3::new(-10.5, yd, z), Vec3::new(10.5, yd + 2.4, z + 19.0), 0.8, 0.0, c(RED_DECK, mat::PAINT));
    }
    for k in 0..4 {
        let z = -68.0 + 19.0 + 3.75 + k as f32 * 26.5;
        let s = if k % 2 == 0 { 1.0f32 } else { -1.0 };
        m.cylinder(Vec3::new(s * 3.0, yd, z), 1.6, 1.4, 10.0, if far { 6 } else { 10 }, c(YELLOW, mat::PAINT));
        m.cuboid(Vec3::new(s * 3.0 - 1.8, yd + 10.0, z - 2.2), Vec3::new(s * 3.0 + 1.8, yd + 13.0, z + 2.2), c(YELLOW, mat::PAINT));
        // (The jib stowed, lying along the deck over the next hatch.)
        m.beam(Vec3::new(s * 3.0, yd + 11.0, z), Vec3::new(s * 2.0, yd + 6.0, z + 25.0), 1.0, 1.4, c(YELLOW, mat::PAINT));
    }
    if !far {
        lifeboats(&mut m, 13.0, y0 + 2.8, zb - 6.0, zb - 1.0, 1, 8.0);
        m.cylinder(Vec3::new(0.0, h.deck_at(-85.0), -85.0), 0.5, 0.35, 9.0, 8, c(WHITE, mat::PAINT));
    }
    m.finish()
}

fn ropax(far: bool) -> MeshData {
    let h = Hull { len: 175.0, beam: 28.0, draft: 6.5, free: 9.5, sheer: (2.5, 0.0), bow: 0.22, stern: 0.9, transom: 0.95, vee: 0.1, flare: 0.25, double: false, deck: c(GREY_DECK, mat::DECK), bottom: ANTIFOUL };
    let mut m = Mb::default();
    h.build(&mut m, if far { 12 } else { 40 }, c([1.0; 3], mat::HULL));
    // Superstructure: the vehicle decks closed in (painted like the hull
    // above, white here), then passenger decks with long window bands and
    // cabins above, the bridge forward, stepped back aft.
    let y0 = h.free;
    let hx = 13.6;
    m.block(Vec3::new(-hx, y0, -60.0), Vec3::new(hx, y0 + 5.6, 82.0), 0.0, 0.0, c(WHITE, mat::WINDOWS));
    m.block(Vec3::new(-hx, y0 + 5.6, -54.0), Vec3::new(hx, y0 + 11.2, 76.0), 0.0, 0.0, c(WHITE, mat::GLAZING));
    m.block(Vec3::new(-hx + 0.6, y0 + 11.2, -50.0), Vec3::new(hx - 0.6, y0 + 16.8, 66.0), 0.0, 0.0, c(WHITE, mat::WINDOWS));
    m.block(Vec3::new(-hx + 1.2, y0 + 16.8, -47.0), Vec3::new(hx - 1.2, y0 + 19.6, 40.0), 0.0, 0.0, c(WHITE, mat::WINDOWS));
    // The bridge with its wings, glazed round the front.
    m.cuboid(Vec3::new(-hx - 0.8, y0 + 19.6, -47.0), Vec3::new(hx + 0.8, y0 + 22.4, -38.0), c(WHITE, mat::GLAZING));
    m.cuboid(Vec3::new(-hx - 0.8, y0 + 22.4, -47.0), Vec3::new(hx + 0.8, y0 + 22.8, -38.0), c(WHITE, mat::PAINT));
    m.beam(Vec3::new(0.0, y0 + 22.8, -42.0), Vec3::new(0.0, y0 + 30.0, -40.0), 0.6, 0.6, c(WHITE, mat::PAINT));
    // Twin funnels aft.
    for s in [-1.0f32, 1.0] {
        m.block(Vec3::new(s * 6.0 - 2.2, y0 + 16.8, 46.0), Vec3::new(s * 6.0 + 2.2, y0 + 26.0, 56.0), 0.3, 1.5, c([1.0; 3], mat::FUNNEL));
        m.cuboid(Vec3::new(s * 6.0 - 1.6, y0 + 26.0, 48.0), Vec3::new(s * 6.0 + 1.6, y0 + 26.8, 54.0), c([0.02; 3], mat::BLACK));
    }
    if !far {
        lifeboats(&mut m, hx + 0.6, y0 + 9.0, -40.0, 50.0, 6, 9.0);
        // The bow visor's line and the stern door, darker.
        m.cuboid(Vec3::new(-9.0, 0.8, 87.0), Vec3::new(9.0, y0 - 0.5, 87.6), c([0.08, 0.08, 0.09], mat::PAINT));
        // Sun deck rails.
        for s in [-1.0f32, 1.0] {
            m.cuboid(Vec3::new(s * (hx - 1.2) - 0.05, y0 + 19.6, -36.0), Vec3::new(s * (hx - 1.2) + 0.05, y0 + 20.6, 40.0), c(WHITE, mat::PAINT));
        }
    }
    m.finish()
}

fn small_ferry(far: bool) -> MeshData {
    // Double-ended: the same at both ends, a wheelhouse amidships on a
    // bridge over the car deck, passenger cabins along both sides.
    let h = Hull { len: 60.0, beam: 15.0, draft: 2.8, free: 2.4, sheer: (0.6, 0.6), bow: 0.2, stern: 0.8, transom: 1.0, vee: 0.1, flare: 0.2, double: true, deck: c(GREY_DECK, mat::DECK), bottom: ANTIFOUL };
    let mut m = Mb::default();
    h.build(&mut m, if far { 10 } else { 30 }, c([1.0; 3], mat::HULL));
    let y0 = h.free;
    for s in [-1.0f32, 1.0] {
        m.cuboid(Vec3::new(s * 7.4 - if s > 0.0 { 2.6 } else { 0.0 }, y0, -18.0), Vec3::new(s * 7.4 + if s < 0.0 { 2.6 } else { 0.0 }, y0 + 5.2, 18.0), c(WHITE, mat::GLAZING));
        // Bulwarks along the car deck ends.
        m.cuboid(Vec3::new(s * 7.0 - 0.15, y0, -27.0), Vec3::new(s * 7.0 + 0.15, y0 + 1.1, -18.0), c(WHITE, mat::PAINT));
        m.cuboid(Vec3::new(s * 7.0 - 0.15, y0, 18.0), Vec3::new(s * 7.0 + 0.15, y0 + 1.1, 27.0), c(WHITE, mat::PAINT));
    }
    // The upper deck across, the wheelhouse on it.
    m.cuboid(Vec3::new(-7.6, y0 + 5.2, -16.0), Vec3::new(7.6, y0 + 5.6, 16.0), c(WHITE, mat::PAINT));
    m.cuboid(Vec3::new(-3.0, y0 + 5.6, -3.5), Vec3::new(3.0, y0 + 8.4, 3.5), c(WHITE, mat::GLAZING));
    m.cuboid(Vec3::new(-3.2, y0 + 8.4, -3.7), Vec3::new(3.2, y0 + 8.7, 3.7), c(WHITE, mat::PAINT));
    m.block(Vec3::new(-0.9, y0 + 8.7, -1.2), Vec3::new(0.9, y0 + 11.5, 1.2), 0.1, 0.2, c([1.0; 3], mat::FUNNEL));
    if !far {
        // Lane markings on the car deck: a few cars and a lorry parked.
        for (x, z, l, w, hh, col) in [(-3.4f32, -14.0f32, 4.6f32, 1.8f32, 1.45f32, [0.3, 0.02, 0.02]), (-3.4, -8.5, 4.4, 1.8, 1.45, [0.5, 0.5, 0.5]), (0.0, -12.0, 10.0, 2.5, 3.4, [0.55, 0.55, 0.52]), (3.4, -14.5, 4.2, 1.8, 1.5, [0.02, 0.05, 0.15]), (3.4, 10.5, 4.6, 1.8, 1.45, [0.04, 0.04, 0.04]), (-3.4, 12.0, 4.4, 1.8, 1.5, [0.6, 0.6, 0.58])] {
            m.block(Vec3::new(x - 0.5 * w, y0, z - 0.5 * l), Vec3::new(x + 0.5 * w, y0 + hh, z + 0.5 * l), 0.1, 0.4, c(col, mat::PAINT));
        }
        // Ramps up at both ends.
        for s in [-1.0f32, 1.0] {
            m.cuboid(Vec3::new(-4.5, y0 + 0.2, s * 29.5 - 0.6), Vec3::new(4.5, y0 + 1.4, s * 29.5 + 0.6), c(YELLOW, mat::PAINT));
        }
    }
    m.finish()
}

/// The sloop's hull, deck, coachroof, mast and boom; the sails apart.
pub const SLOOP_MAST: [f32; 2] = [1.55, -1.3]; // deck height, z of the mast
pub const SLOOP_TACK: [f32; 3] = [0.0, 1.1, -5.2]; // the jib's tack (forestay at the stem head)
fn sloop(far: bool) -> MeshData {
    let h = Hull { len: 11.0, beam: 3.7, draft: 0.55, free: 1.15, sheer: (0.3, 0.1), bow: 0.45, stern: 0.75, transom: 0.8, vee: 0.35, flare: 0.1, double: false, deck: c([0.55, 0.55, 0.52], mat::DECK), bottom: [0.03, 0.04, 0.12] };
    let mut m = Mb::default();
    h.build(&mut m, if far { 8 } else { 24 }, c([1.0; 3], mat::HULL));
    let [yd, zm] = SLOOP_MAST;
    // Coachroof with its windows, the cockpit aft of it.
    m.block(Vec3::new(-1.2, yd - 0.2, -2.4), Vec3::new(1.2, yd + 0.42, 1.2), 0.15, 0.3, c(WHITE, mat::PAINT));
    if !far {
        for s in [-1.0f32, 1.0] {
            m.poly(&[Vec3::new(s * 1.06, yd + 0.12, -1.6), Vec3::new(s * 1.06, yd + 0.12, 0.5), Vec3::new(s * 1.06, yd + 0.3, 0.3), Vec3::new(s * 1.06, yd + 0.3, -1.4)], c([0.02; 3], mat::GLASS));
        }
        m.cuboid(Vec3::new(-1.0, yd - 0.45, 1.2), Vec3::new(1.0, yd - 0.1, 4.6), c(TEAK, mat::TEAK));
        // The keel and the rudder (seen when she heels).
        m.block(Vec3::new(-0.12, -1.9, -0.9), Vec3::new(0.12, -0.3, 0.6), 0.0, 0.0, c([0.03, 0.04, 0.12], mat::BOTTOM));
        m.block(Vec3::new(-0.06, -1.3, 4.2), Vec3::new(0.06, -0.1, 4.8), 0.0, 0.0, c([0.03, 0.04, 0.12], mat::BOTTOM));
        // Pulpit and lifelines.
        for s in [-1.0f32, 1.0] {
            m.beam(Vec3::new(s * 1.55, yd + 0.55, -3.0), Vec3::new(s * 1.6, yd + 0.55, 4.8), 0.025, 0.025, c(METAL, mat::METAL));
        }
        // Stays: forestay and backstay.
        m.beam(Vec3::new(0.0, SLOOP_TACK[1], SLOOP_TACK[2]), Vec3::new(0.0, yd + 13.0, zm), 0.02, 0.02, c(METAL, mat::METAL));
        m.beam(Vec3::new(0.0, yd + 14.0, zm), Vec3::new(0.0, 1.3, 5.4), 0.02, 0.02, c(METAL, mat::METAL));
    }
    m.beam(Vec3::new(0.0, yd, zm), Vec3::new(0.0, yd + 14.0, zm), 0.2, 0.12, c(METAL, mat::METAL));
    m.finish()
}

/// The mainsail (pivot at the mast's foot, on deck) with its boom, and the
/// jib (pivot at the tack), both bellied to starboard: the instance mirrors
/// them on the other tack. `reefed`: furled, only the boom.
fn mainsail(far: bool) -> MeshData {
    let mut m = Mb::default();
    m.sail(Vec3::new(0.0, 0.9, 0.05), Vec3::new(0.0, 13.6, 0.1), Vec3::new(0.0, 1.0, 4.4), 0.08, if far { 3 } else { 8 }, c([0.72, 0.71, 0.68], mat::SAIL));
    m.beam(Vec3::new(0.0, 0.85, 0.0), Vec3::new(0.0, 0.85, 4.6), 0.1, 0.14, c(METAL, mat::METAL));
    m.finish()
}
fn jib(far: bool) -> MeshData {
    let mut m = Mb::default();
    let head = Vec3::new(0.0, SLOOP_MAST[0] + 12.6 - SLOOP_TACK[1], SLOOP_MAST[1] - SLOOP_TACK[2] - 0.4);
    m.sail(Vec3::new(0.0, 0.1, 0.1), head, Vec3::new(0.0, 0.5, 5.4), 0.1, if far { 3 } else { 8 }, c([0.72, 0.71, 0.68], mat::SAIL));
    m.finish()
}

fn cruiser(far: bool) -> MeshData {
    let h = Hull { len: 10.0, beam: 3.4, draft: 0.75, free: 1.3, sheer: (0.35, 0.0), bow: 0.4, stern: 0.85, transom: 0.92, vee: 0.6, flare: 0.15, double: false, deck: c(WHITE, mat::DECK), bottom: [0.03, 0.04, 0.12] };
    let mut m = Mb::default();
    h.build(&mut m, if far { 8 } else { 24 }, c([1.0; 3], mat::HULL));
    let yd = h.free;
    // Cabin with a raked windscreen, a flybridge's rail and the cockpit.
    m.block(Vec3::new(-1.4, yd - 0.1, -2.6), Vec3::new(1.4, yd + 0.9, 1.6), 0.1, 0.0, c(WHITE, mat::PAINT));
    if !far {
        m.poly(&[Vec3::new(-1.35, yd + 0.9, -1.0), Vec3::new(1.35, yd + 0.9, -1.0), Vec3::new(1.3, yd + 1.6, 0.2), Vec3::new(-1.3, yd + 1.6, 0.2)], c([0.02; 3], mat::GLASS));
        for s in [-1.0f32, 1.0] {
            m.poly(&[Vec3::new(s * 1.33, yd + 0.4, -2.3), Vec3::new(s * 1.33, yd + 0.4, 1.2), Vec3::new(s * 1.33, yd + 0.8, 1.2), Vec3::new(s * 1.33, yd + 0.8, -2.0)], c([0.02; 3], mat::GLASS));
        }
        m.cuboid(Vec3::new(-1.3, yd + 0.9, 0.2), Vec3::new(1.3, yd + 1.0, 2.4), c(WHITE, mat::PAINT));
        m.cuboid(Vec3::new(-1.2, yd - 0.35, 1.6), Vec3::new(1.2, yd - 0.1, 4.7), c(TEAK, mat::TEAK));
        m.beam(Vec3::new(0.0, yd + 1.0, 1.0), Vec3::new(0.0, yd + 2.2, 1.3), 0.08, 0.08, c(METAL, mat::METAL));
    } else {
        m.cuboid(Vec3::new(-1.3, yd + 0.9, -1.0), Vec3::new(1.3, yd + 1.5, 0.3), c([0.02; 3], mat::GLASS));
    }
    m.finish()
}

fn runabout(far: bool) -> MeshData {
    let h = Hull { len: 6.0, beam: 2.3, draft: 0.4, free: 0.85, sheer: (0.2, 0.0), bow: 0.45, stern: 0.88, transom: 0.92, vee: 0.6, flare: 0.1, double: false, deck: c([0.55, 0.55, 0.53], mat::DECK), bottom: [0.6, 0.6, 0.6] };
    let mut m = Mb::default();
    h.build(&mut m, if far { 6 } else { 18 }, c([1.0; 3], mat::HULL));
    let yd = h.free;
    // Console and windscreen amidships, an outboard on the transom.
    m.cuboid(Vec3::new(-0.45, yd - 0.4, -0.3), Vec3::new(0.45, yd + 0.45, 0.4), c(WHITE, mat::PAINT));
    m.cuboid(Vec3::new(-0.5, yd + 0.45, -0.35), Vec3::new(0.5, yd + 0.8, -0.25), c([0.02; 3], mat::GLASS));
    m.block(Vec3::new(-0.3, -0.5, 2.95), Vec3::new(0.3, yd + 0.55, 3.5), 0.05, 0.08, c([0.03; 3], mat::BLACK));
    if !far {
        m.cuboid(Vec3::new(-0.5, yd - 0.45, 1.6), Vec3::new(0.5, yd - 0.05, 2.4), c([0.5, 0.48, 0.45], mat::PAINT));
    }
    m.finish()
}

/// A marina's floating pontoon, a metre long and wide (the instance
/// stretches it), its deck 0.45 m out of the water, with cleats near.
fn pontoon(far: bool) -> MeshData {
    let mut m = Mb::default();
    m.cuboid(Vec3::new(-0.5, -0.35, -0.5), Vec3::new(0.5, 0.45, 0.5), c([0.3, 0.28, 0.25], mat::DECK));
    if !far {
        // (Floats under the deck edges, dark.)
        m.cuboid(Vec3::new(-0.52, -0.35, -0.5), Vec3::new(-0.42, 0.25, 0.5), c([0.04, 0.04, 0.04], mat::BLACK));
        m.cuboid(Vec3::new(0.42, -0.35, -0.5), Vec3::new(0.52, 0.25, 0.5), c([0.04, 0.04, 0.04], mat::BLACK));
    }
    m.finish()
}

/// Every model, in the order of `boats::Model`, near then far.
pub fn build() -> Vec<MeshData> {
    let near: [fn(bool) -> MeshData; 11] = [container_ship, tanker, bulker, ropax, small_ferry, sloop, mainsail, jib, cruiser, runabout, pontoon];
    let mut out: Vec<MeshData> = near.iter().map(|f| f(false)).collect();
    out.extend(near.iter().map(|f| f(true)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_are_sound_and_the_far_ones_lighter() {
        let all = build();
        assert_eq!(all.len(), super::super::N_MESHES as usize);
        for (k, (v, i)) in all.iter().enumerate() {
            assert!(!v.is_empty() && i.len() % 3 == 0, "model {k}");
            assert!(i.iter().all(|&j| (j as usize) < v.len()), "model {k}: index out of range");
            for t in i.chunks(3) {
                let ms: Vec<f32> = t.iter().map(|&j| v[j as usize].col[3]).collect();
                assert!(ms.iter().all(|m| (m - ms[0]).abs() < 1e-6), "model {k}: a triangle mixes materials");
            }
            assert!(v.iter().all(|x| x.col[3] > 2.45 && x.col[3] < 3.0), "model {k}: not a boat material");
            assert!(v.iter().all(|x| x.pos.iter().all(|c| c.is_finite()) && x.nrm.iter().all(|c| c.is_finite())), "model {k}");
        }
        let n = all.len() / 2;
        for k in 0..n {
            assert!(all[k + n].1.len() <= all[k].1.len(), "far model {k} heavier than near");
        }
    }

    #[test]
    fn hulls_have_their_dimensions() {
        let (v, _) = container_ship(false);
        let lo = v.iter().fold(Vec3::splat(f32::MAX), |a, x| a.min(Vec3::from(x.pos)));
        let hi = v.iter().fold(Vec3::splat(f32::MIN), |a, x| a.max(Vec3::from(x.pos)));
        assert!(((hi.z - lo.z) - 200.0).abs() < 2.0, "length {}", hi.z - lo.z);
        assert!(((hi.x - lo.x) - 32.2).abs() < 1.0, "beam {}", hi.x - lo.x);
        assert!((lo.y + 11.0).abs() < 0.5, "draught {}", lo.y);
        let (v, _) = sloop(false);
        let top = v.iter().map(|x| x.pos[1]).fold(f32::MIN, f32::max);
        assert!((14.5..16.5).contains(&top), "mast top {top}");
    }
}
