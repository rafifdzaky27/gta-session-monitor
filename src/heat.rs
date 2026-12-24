//! Heat view of the PC: recolours the case photo by component temperature, on the CPU.
//!
//! Same maths as the design's shaders, except that the case fans are rainbow instead of blue.
//! Everything that does not depend on temperature is worked out once in `new`, so `render` is a few multiplications per pixel.
//! No dependencies. Boxes are in the 1440x810 space of the design, origin top left.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pc {
    Ai,
    Mb530p,
}

/// Temperatures in °C. Round them before calling `render`, and skip it when nothing changed.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Temps {
    pub cpu: f32,
    pub gpu_hotspot: f32,
    pub gpu_edge: f32,
    pub ram: [f32; 2],
    pub ssd: f32,
    pub lan: f32,
}

/// Which part of the picture shows heat. The rest shows the photo, lit by the case fans.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    /// The photo only.
    Off,
    /// Heat inside the outline of the PC, a normal background.
    Pc,
    /// Heat over the whole picture.
    All,
    /// Only a CPU or GPU at or above this temperature shows heat.
    HotParts(f32),
}

/// Air inside the case. Not measured, only the base colour of the picture.
pub const AIR: f32 = 31.0;

impl Temps {
    /// Everything cold: not running, recorder stopped, no sessions.
    pub const COLD: Self = Self { cpu: AIR, gpu_hotspot: AIR, gpu_edge: AIR, ram: [AIR; 2], ssd: AIR, lan: AIR };

    fn list(&self) -> [f32; 7] {
        [self.cpu, self.gpu_edge, self.gpu_hotspot, self.ram[0], self.ram[1], self.ssd, self.lan]
    }
}

/// Part of the photo to show, in design units. `FULL` is the whole picture.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const FULL: View = View { x: 0.0, y: 0.0, w: 1440.0, h: 810.0 };

type Rect = [f32; 4];

struct Shape {
    cpu: Rect,
    card: Rect,
    hotspot: ([f32; 2], [f32; 2]),
    ram: [Rect; 2],
    ssd: Rect,
    lan: Rect,
}

const AI: Shape = Shape {
    cpu: [486., 116., 738., 398.],
    card: [345., 478., 972., 578.],
    hotspot: ([600., 526.], [230., 62.]),
    ram: [[769., 130., 786., 412.], [812., 130., 829., 412.]],
    ssd: [522., 412., 680., 450.],
    lan: [373., 312., 399., 343.],
};

/// The CPU cooler here is round: centre (623, 245), radius 82.
const MB530P: Shape = Shape {
    cpu: [541., 163., 705., 327.],
    card: [394., 394., 860., 478.],
    hotspot: ([610., 438.], [190., 52.]),
    ram: [[724., 132., 739., 358.], [754., 132., 769., 358.]],
    ssd: [543., 347., 676., 383.],
    lan: [453., 270., 470., 293.],
};

/// How strongly one component heats each pixel, only for the area it reaches.
struct Reach {
    x: usize,
    y: usize,
    w: usize,
    weight: Vec<u16>,
}

pub struct HeatMap {
    width: usize,
    height: usize,
    light: Vec<f32>,
    reach: Vec<Reach>,
    /// Black plastic parts of the MB530P that are lifted when warm: cooler and card masks.
    lift: Vec<[u8; 2]>,
    ramp: Vec<[f32; 3]>,
    heat: Vec<f32>,
    /// The photo as the eye sees it, and with the fans turned down.
    seen: [Vec<[u8; 3]>; 2],
    /// 255 inside the outline of the PC.
    inside: Vec<u8>,
    /// Cooler and card: the part itself, then the light it throws around it.
    part: Vec<[[u8; 2]; 2]>,
    /// Design x of each column, for the heat pane.
    column: Vec<f32>,
}

/// Outline of the MB530P, feet included.
const OUTLINE: [[f32; 2]; 13] = [
    [340.5, 24.], [1115.5, 25.4], [1178.6, 88.5], [1161., 715.], [1115.5, 755.], [1096., 773.], [1086., 789.],
    [1010., 789.], [967., 755.], [473., 755.], [455., 788.], [364., 790.], [345.6, 773.],
];

fn in_case(pc: Pc, x: f32, y: f32) -> f32 {
    if pc == Pc::Ai {
        return smoothstep(1.2, -1.2, to_box(x, y, &[283., -20., 1178., 830.]));
    }
    let (mut d, mut sign) = (f32::MAX, 1.);
    for (i, a) in OUTLINE.iter().enumerate() {
        let b = OUTLINE[(i + 1) % OUTLINE.len()];
        let (vx, vy, wx, wy) = (b[0] - a[0], b[1] - a[1], x - a[0], y - a[1]);
        let k = ((wx * vx + wy * vy) / (vx * vx + vy * vy)).clamp(0., 1.);
        d = d.min((wx - vx * k).hypot(wy - vy * k));
        let c = [y >= a[1], y < b[1], vx * wy > vy * wx];
        if c == [true; 3] || c == [false; 3] {
            sign = -sign;
        }
    }
    smoothstep(1.2, -1.2, sign * d)
}

/// Rainbow colour, `h` in turns: 0 red, 1/3 green, 2/3 blue. Evened out so blue is as visible as yellow.
fn rainbow(h: f32, saturation: f32) -> [f32; 3] {
    let h = h.rem_euclid(1.) * 6.;
    let c = [(h - 3.).abs() - 1., 2. - (h - 2.).abs(), 2. - (h - 4.).abs()].map(|v| v.clamp(0., 1.));
    let even = 0.62 / (0.35 + 0.30 * c[0] + 0.55 * c[1] + 0.15 * c[2]);
    let grey = c.iter().sum::<f32>() * even / 3.;
    c.map(|v| grey + (v * even - grey) * saturation)
}

/// Brightness and saturation of the fans: normal, and turned down while a part is hot. Rainbow has
/// the same red, orange and yellow as heat, so the two must not compete.
const FANS: [(f32, f32); 2] = [(1., 1.), (0.34, 0.8)];

/// The photo with the light of the case fans, for both of `FANS`. `rgb` is 0 to 1.
fn photo(pc: Pc, rgb: [f32; 3], x: f32, y: f32, inside: f32) -> [[f32; 3]; 2] {
    let raw = 0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2];
    let bell = |c: f32, w: f32| (-((x - c) / w).powi(2)).exp();
    let part = |v: f32, a: f32, b: f32| ((v - a) / (b - a)).clamp(0., 1.);
    let (room, top, front, hues, calm, side);
    if pc == Pc::Ai {
        room = smoothstep(6., -6., to_box(x, y, &[318., 38., 1146., 794.]));
        top = (-(y - 30.).max(0.) / 210.).exp() * bell(700., 420.);
        front = (-(1150. - x).max(0.) / 170.).exp();
        hues = [part(x, 380., 1060.), part(y, 38., 760.)];
        calm = 0.;
        side = if (1178.0..=1259.5).contains(&x) { 0.30 } else { 1. };
    } else {
        room = smoothstep(6., -6., to_box(x, y, &[366., 56., 1072., 582.]));
        top = (-(y - 70.).max(0.) / 200.).exp() * (bell(590., 170.) + bell(795., 170.));
        front = (-(1072. - x).max(0.) / 150.).exp();
        hues = [part(x, 480., 960.), part(y, 56., 582.)];
        // Calmer behind the small text.
        calm = smoothstep(16., -10., to_box(x, y, &[505., 106., 782., 160.])).max(smoothstep(16., -8., to_box(x, y, &[660., 480., 965., 585.])));
        side = 1.;
    }
    let bright = raw.powf(0.72);
    FANS.map(|(level, saturation)| {
        // One rainbow: left to right along the top fans, then down the front fans.
        let (a, b) = (rainbow(0.56 * hues[0], saturation), rainbow(0.58 + 0.36 * hues[1], saturation));
        std::array::from_fn(|i| {
            let base = raw + (rgb[i] - raw) * 0.8;
            let lit = base * [0.92, 0.96, 1.04][i] * 0.92 * 0.66 + bright * room * level * (a[i] * 1.15 * top + b[i] * 0.95 * front);
            let (dark, lit) = (base * 0.62, lit * (1. - 0.52 * calm));
            (dark + (lit - dark) * inside) * side
        })
    })
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn to_box(x: f32, y: f32, b: &Rect) -> f32 {
    let (cx, cy, sx, sy) = ((b[0] + b[2]) / 2., (b[1] + b[3]) / 2., (b[2] - b[0]) / 2., (b[3] - b[1]) / 2.);
    let (qx, qy) = ((x - cx).abs() - sx, (y - cy).abs() - sy);
    qx.max(0.).hypot(qy.max(0.)) + qx.max(qy).min(0.)
}

/// Full strength inside the part, then a glow that fades over `reach`.
fn spread(d: f32, reach: f32) -> f32 {
    smoothstep(3., -3., d).max((-d.max(0.) / reach).exp() * 0.30)
}

/// Temperature to colour. Use the same colours for the scale at the bottom right.
pub fn ramp(t: f32) -> [f32; 3] {
    const A: [f32; 3] = [0.020, 0.050, 0.058];
    const B: [f32; 3] = [0.055, 0.200, 0.215];
    const C: [f32; 3] = [0.330, 0.105, 0.075];
    const D: [f32; 3] = [0.900, 0.300, 0.110];
    const E: [f32; 3] = [1.0, 0.720, 0.330];
    const F: [f32; 3] = [1.0, 0.940, 0.780];
    let mul = |c: [f32; 3], k: f32| c.map(|v| v * k);
    let mix = |a: [f32; 3], b: [f32; 3], k: f32| {
        let k = k.clamp(0., 1.);
        [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
    };
    match t {
        t if t < 30. => mix(A, mul(B, 0.55), (t - 20.) / 10.),
        t if t < 50. => mix(mul(B, 0.55), mul(B, 1.35), (t - 30.) / 20.),
        t if t < 66. => mix(mul(B, 1.35), C, (t - 50.) / 16.),
        t if t < 84. => mix(C, D, (t - 66.) / 18.),
        t if t < 97. => mix(D, E, (t - 84.) / 13.),
        t => mix(E, F, (t - 97.) / 10.),
    }
}

const RAMP_STEPS: f32 = 8.0;

impl HeatMap {
    /// `rgb` is the part of the photo given by `view`, already scaled to `width` x `height`,
    /// three bytes per pixel without row padding.
    pub fn new(pc: Pc, view: View, width: usize, height: usize, rgb: &[u8]) -> Self {
        assert_eq!(rgb.len(), width * height * 3, "rgb must be width * height * 3 bytes");
        let s = if pc == Pc::Ai { &AI } else { &MB530P };
        let cooler = |x: f32, y: f32| if pc == Pc::Ai { to_box(x, y, &s.cpu) } else { (x - 623.).hypot(y - 245.) - 82. };
        let light = rgb.as_chunks::<3>().0.iter().map(|p| ((0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32) / 255.).powf(0.62)).collect();
        let at = |i: usize, j: usize| (view.x + (i as f32 + 0.5) / width as f32 * view.w, view.y + (j as f32 + 0.5) / height as f32 * view.h);

        let parts: [&(dyn Fn(f32, f32) -> f32 + Sync); 7] = [
            &|x, y| spread(cooler(x, y), 70.),
            &|x, y| spread(to_box(x, y, &s.card), 46.),
            &|x, y| {
                let ([cx, cy], [rx, ry]) = s.hotspot;
                (-((x - cx) / rx).hypot((y - cy) / ry).powf(2.2)).exp()
            },
            &|x, y| spread(to_box(x, y, &s.ram[0]), 14.),
            &|x, y| spread(to_box(x, y, &s.ram[1]), 14.),
            &|x, y| spread(to_box(x, y, &s.ssd), 14.),
            &|x, y| spread(to_box(x, y, &s.lan), 16.),
        ];
        let one = |f: &(dyn Fn(f32, f32) -> f32 + Sync)| {
            let all: Vec<u16> = (0..width * height).map(|k| { let (x, y) = at(k % width, k / width); (f(x, y) * 65535.) as u16 }).collect();
            // Below 0.3% it is less than a quarter of a degree, so leave it out.
            let warm = |k: &usize| all[*k] > 200;
            let hit: Vec<usize> = (0..all.len()).filter(warm).collect();
            let Some((x0, x1)) = hit.iter().map(|k| k % width).fold(None, |a: Option<(usize, usize)>, x| Some(a.map_or((x, x), |a| (a.0.min(x), a.1.max(x))))) else {
                return Reach { x: 0, y: 0, w: 1, weight: vec![] };
            };
            let (y0, y1, w) = (hit[0] / width, hit[hit.len() - 1] / width, x1 - x0 + 1);
            let weight = (y0..=y1).flat_map(|y| all[y * width + x0..][..w].iter().copied()).collect();
            Reach { x: x0, y: y0, w, weight }
        };
        let place = |k: usize| at(k % width, k / width);
        let lift = || if pc == Pc::Ai { vec![] } else {
            (0..width * height).map(|k| {
                let (x, y) = place(k);
                [cooler(x, y), to_box(x, y, &s.card)].map(|d| (smoothstep(3., -3., d) * 255.) as u8)
            }).collect()
        };
        // Rows are independent, so each thread does a few of them.
        let rows = |first: usize, rgb: &[u8]| {
            let mut inside = Vec::with_capacity(rgb.len() / 3);
            let mut seen = [(); 2].map(|_| Vec::with_capacity(rgb.len() / 3));
            for (k, p) in rgb.as_chunks::<3>().0.iter().enumerate() {
                let (x, y) = place(first * width + k);
                let within = (in_case(pc, x, y) * 255.).round() as u8;
                let both = photo(pc, [p[0], p[1], p[2]].map(|v| v as f32 / 255.), x, y, within as f32 / 255.);
                inside.push(within);
                for (to, c) in seen.iter_mut().zip(both) {
                    to.push(c.map(|v| (v * 255.).clamp(0., 255.) as u8));
                }
            }
            (inside, seen)
        };
        let band = height.div_ceil(4).max(1);
        let (reach, lift, bands) = std::thread::scope(|t| {
            let reach = parts.map(|f| t.spawn(|| one(f)));
            let lift = t.spawn(lift);
            let bands: Vec<_> = rgb.chunks(band * width * 3).enumerate().map(|(i, part)| { let rows = &rows; t.spawn(move || rows(i * band, part)) }).collect();
            let done = "a heat map thread panicked";
            (reach.map(|h| h.join().expect(done)), lift.join().expect(done), bands.into_iter().map(|h| h.join().expect(done)).collect::<Vec<_>>())
        });
        let reach = reach.into_iter().collect();
        let mut inside = Vec::with_capacity(width * height);
        let mut seen = [(); 2].map(|_| Vec::with_capacity(width * height));
        for (part, both) in bands {
            inside.extend(part);
            for (to, from) in seen.iter_mut().zip(both) {
                to.extend(from);
            }
        }
        let part = (0..width * height).map(|k| {
            let (x, y) = place(k);
            let glow = inside[k] as f32;
            [(cooler(x, y), 34., 0.55), (to_box(x, y, &s.card), 26., 0.40)].map(|(d, r, a)| [(smoothstep(1.5, -1.5, d) * 255.) as u8, ((-d.max(0.) / r).exp() * a * glow) as u8])
        }).collect();
        let column = (0..width).map(|i| at(i, 0).0).collect();
        let ramp = (0..=(200. * RAMP_STEPS) as usize).map(|i| ramp(i as f32 / RAMP_STEPS)).collect();
        Self { width, height, light, reach, lift, ramp, heat: vec![0.; width * height], seen, inside, part, column }
    }

    pub fn size(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// Writes opaque pixels as R, G, B, A (`gdk::MemoryFormat::R8g8b8a8`, stride `width * 4`).
    ///
    /// `pull` is where the heat pane ends, in design units: heat to the left, photo to the right.
    /// Use `FULL.w` when there is no pane.
    pub fn render(&mut self, t: &Temps, look: Look, pull: f32, out: &mut Vec<u8>) {
        out.resize(self.width * self.height * 4, 255);
        if look == Look::Off {
            for (px, c) in out.as_chunks_mut::<4>().0.iter_mut().zip(&self.seen[0]) {
                px.copy_from_slice(&[c[0], c[1], c[2], 255]);
            }
            return;
        }
        self.heat.fill(0.);
        for (r, temp) in self.reach.iter().zip(t.list()) {
            let k = (temp - AIR) / 65535.;
            if k <= 0. {
                continue;
            }
            for (j, row) in r.weight.chunks_exact(r.w).enumerate() {
                let line = &mut self.heat[(r.y + j) * self.width + r.x..][..r.w];
                for (h, w) in line.iter_mut().zip(row) {
                    *h = h.max(*w as f32 * k);
                }
            }
        }
        let warm = [smoothstep(50., 85., t.cpu) / 255., smoothstep(50., 85., t.gpu_edge) * 0.55 / 255.];
        let hot = if let Look::HotParts(limit) = look { [t.cpu >= limit, t.gpu_hotspot >= limit] } else { [false; 2] };
        let photo = &self.seen[usize::from(hot != [false; 2])];
        for (k, px) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let show = |i: usize, w: usize| if hot[i] { self.part[k][i][w] } else { 0 };
            let mut mix = match look {
                Look::Off => 0.,
                Look::Pc => self.inside[k] as f32 / 255.,
                Look::All => 1.,
                Look::HotParts(_) => show(0, 0).max(show(1, 0)) as f32 / 255.,
            };
            mix *= smoothstep(1., -1., self.column[k % self.width] - pull);
            let glow = (show(0, 1) as f32 + show(1, 1) as f32) / 255.;
            let seen = photo[k];
            if mix <= 0. && glow <= 0. {
                px.copy_from_slice(&[seen[0], seen[1], seen[2], 255]);
                continue;
            }
            let mut l = self.light[k];
            if let Some(m) = self.lift.get(k) {
                let up = (m[0] as f32 * warm[0]).max(m[1] as f32 * warm[1]);
                l += (0.30 - 0.05 * l) * up;
            }
            let c = self.ramp[((AIR + self.heat[k] - 9. + l * 20.) * RAMP_STEPS) as usize];
            let b = (0.10 + 1.42 * l) * 255.;
            for i in 0..3 {
                let photo = seen[i] as f32 + [1., 0.34, 0.10][i] * l * glow * 255. * (1. - mix);
                px[i] = (photo * (1. - mix) + (c[i] * b).min(255.) * mix) as u8;
            }
            px[3] = 255;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(m: &HeatMap, out: &[u8], x: usize, y: usize) -> [u8; 3] {
        let k = (y * m.width + x) * 4;
        [out[k], out[k + 1], out[k + 2]]
    }

    #[test]
    fn hot_cpu_turns_orange_and_the_corner_stays_cold() {
        for pc in [Pc::Ai, Pc::Mb530p] {
            let mut m = HeatMap::new(pc, FULL, 360, 203, &vec![90; 360 * 203 * 3]);
            let mut out = vec![];
            m.render(&Temps { cpu: 95., ..Temps::COLD }, Look::All, FULL.w, &mut out);
            let (hot, cold) = (at(&m, &out, 155, 61), at(&m, &out, 350, 195));
            assert!(hot[0] > 150 && u16::from(hot[0]) * 5 > u16::from(hot[2]) * 7, "{pc:?} {hot:?}");
            assert!(cold[0] < cold[1], "{pc:?} {cold:?}");
        }
    }

    #[test]
    fn a_crop_matches_the_same_place_in_the_full_picture() {
        let t = Temps { cpu: 95., gpu_hotspot: 97., gpu_edge: 79., ram: [47., 45.], ssd: 40., lan: 52. };
        let (mut a, mut b) = (vec![], vec![]);
        let mut full = HeatMap::new(Pc::Ai, FULL, 1440, 810, &vec![90; 1440 * 810 * 3]);
        let mut crop = HeatMap::new(Pc::Ai, View { x: 480., y: 100., w: 200., h: 100. }, 200, 100, &vec![90; 200 * 100 * 3]);
        full.render(&t, Look::All, FULL.w, &mut a);
        crop.render(&t, Look::All, FULL.w, &mut b);
        for (x, y) in [(10, 10), (100, 50), (190, 90)] {
            let (p, q) = (at(&full, &a, 480 + x, 100 + y), at(&crop, &b, x, y));
            assert!(p.iter().zip(q).all(|(p, q)| p.abs_diff(q) <= 1), "{p:?} {q:?}");
        }
    }

    #[test]
    fn hot_parts_stay_a_photo_until_the_limit() {
        for pc in [Pc::Ai, Pc::Mb530p] {
            let mut m = HeatMap::new(pc, FULL, 360, 203, &vec![90; 360 * 203 * 3]);
            let (mut off, mut calm, mut hot) = (vec![], vec![], vec![]);
            m.render(&Temps::COLD, Look::Off, FULL.w, &mut off);
            m.render(&Temps { cpu: 84., ..Temps::COLD }, Look::HotParts(85.), FULL.w, &mut calm);
            m.render(&Temps { cpu: 95., ..Temps::COLD }, Look::HotParts(85.), FULL.w, &mut hot);
            assert_eq!(off, calm);
            assert_ne!(at(&m, &off, 155, 61), at(&m, &hot, 155, 61));
            assert_eq!(at(&m, &off, 10, 10), at(&m, &hot, 10, 10));
            // The fans are turned down, so a hot part is the most colourful thing in the picture.
            let sum = |v: &[u8]| at(&m, v, 200, 25).iter().map(|c| u32::from(*c)).sum::<u32>();
            assert!(sum(&hot) < sum(&off));
        }
    }

    #[test]
    fn the_fans_go_through_the_whole_rainbow() {
        let strongest = |x: f32, y: f32| {
            let c = photo(Pc::Mb530p, [0.35; 3], x, y, 1.)[0];
            (0..3).max_by(|a, b| c[*a].total_cmp(&c[*b])).unwrap()
        };
        assert_eq!([strongest(500., 70.), strongest(720., 70.), strongest(1060., 200.), strongest(1060., 570.)], [0, 1, 2, 0]);
    }

    #[test]
    fn the_pane_splits_heat_from_photo() {
        let mut m = HeatMap::new(Pc::Mb530p, FULL, 360, 203, &vec![90; 360 * 203 * 3]);
        let t = Temps { cpu: 95., ..Temps::COLD };
        let (mut off, mut pc, mut half) = (vec![], vec![], vec![]);
        m.render(&t, Look::Off, FULL.w, &mut off);
        m.render(&t, Look::Pc, FULL.w, &mut pc);
        m.render(&t, Look::Pc, 790., &mut half);
        assert_eq!(at(&m, &half, 155, 61), at(&m, &pc, 155, 61));
        assert_eq!(at(&m, &half, 230, 61), at(&m, &off, 230, 61));
        assert_eq!(at(&m, &pc, 20, 100), at(&m, &off, 20, 100));
    }
}
