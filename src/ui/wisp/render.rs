//! Shared orthographic geometry. Metal and the portable rasterizer both output straight BGRA.
#[cfg_attr(target_family = "wasm", path = "render/models.rs")]
mod models;
use super::{Character, Crew, rig::*};
use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

const C: V = V(0., -0.301, 0.);
const WHITE: V = V(255., 249., 240.);
const GOLD: V = V(255., 184., 76.);
#[derive(Clone, Copy)]
#[repr(C)]
pub(super) struct Vertex {
    p: V,
    c: V,
}
pub(super) enum Frame {
    Pixels(Vec<u8>, usize),
    #[cfg(target_os = "macos")]
    Surface(super::metal::Surface),
}

// Keep mesh and depth storage across draws. GPUI owns only the finished pixels.
#[derive(Default)]
pub(super) struct Renderer {
    mesh_buffer: Vec<Vertex>,
    #[cfg(target_family = "wasm")]
    pub(super) web: WebMesh,
    #[cfg(target_os = "macos")]
    metal: Option<super::metal::Metal>,
    #[cfg(target_os = "macos")]
    copy_output: bool,
    attempted: bool,
    pub stream: bool,
    pub crew: Crew,
    primary: V,
    vertices: Vec<Vertex>,
    #[cfg(target_os = "macos")]
    layout: Vec<(u32, u32)>,
    visor: [f32; 4],
    head: [f32; 4],
    side: usize,
    depth: Vec<f32>,
    lighting: Vec<[f32; 3]>,
    pixels: Vec<u8>,
    right: V,
    down: V,
    forward: V,
    scale: f32,
    origin: V,
    accent: V,
}
#[cfg(target_family = "wasm")]
#[derive(Default)]
pub(super) struct WebMesh {
    // WebGPU Wisp positions are unlit. Grid neighbors supply the normals.
    pub(super) packed: bool,
    pub(super) positions: Vec<V>,
    pub(super) params: Vec<f32>,
    pub(super) enabled: bool,
    // Grid dimensions, material code, backface culling flag.
    pub(super) layout: Vec<[u16; 4]>,
    pub(super) scene: [[f32; 4]; 8],
}

#[derive(Clone, Copy)]
#[repr(u8)]
enum Mat {
    Silk = 1,
    Velvet,
    Gold,
    Dark,
    Primary,
    Visor,
    Mint,
    Cream,
    Amber,
    Mouth,
    Tongue,
    Corona,
    Sun,
    Sea,
    Wing,
    Lamp,
    Cheek,
    Screen,
    Enamel,
    Canvas,
    Scarf,
    Quilt,
    Webbing,
    Ceramic,
    Trim,
    Iris,
    Orbit,
}
// These three material tags drive the weave and glow passes in guide-gl.js.
#[cfg(target_family = "wasm")]
const _: () = assert!(Mat::Velvet as u8 == 2 && Mat::Mint as u8 == 7 && Mat::Lamp as u8 == 16);

fn light(n: V, m: Mat, primary: V, v: f32) -> V {
    let key = n.dot(V(-0.56, -0.71, 0.43)).max(0.);
    let warm = n.dot(V(0.91, -0.32, -0.23)).max(0.);
    let rim = (1. - n.2.abs()).max(0.);
    let shine = n.dot(V(-0.41, -0.46, 0.787)).max(0.);
    let shine = shine.powi(30);
    let bounce = n.1.max(0.);
    let reflection = || {
        let V(x, y, _) = n + V(0.46, 0.52, 0.);
        let spot = |u: f32, v: f32, k: f32| (k - u * u - v * v).clamp(0., 1.);
        V(140., 194., 255.)
            * spot(
                (x * 0.8 + y * 0.6) / 0.082,
                (y * 0.8 - x * 0.6) / 0.205,
                1.35,
            )
            + V(255., 212., 189.) * spot((n.0 - 0.55) / 0.063, (n.1 + 0.5) / 0.136, 1.2)
            + V(61., 71., 117.) * rim.powi(2)
    };
    let studio = || {
        let strip = |d: f32, w: f32| {
            let x = (1. - d.abs() / w).max(0.);
            x * x * (3. - 2. * x)
        };
        let horizon = 2. * n.2 * (n.1 + 0.19 * n.0);
        V(36., 48., 82.) * (strip(horizon + 0.67, 0.24) * (-2. * n.0 * n.2).max(0.))
            + V(48., 27., 22.) * strip(horizon - 0.77, 0.11)
            + V(31., 38., 66.) * strip(n.2 - 0.43, 0.13)
    };
    match m {
        Mat::Silk => {
            V(128., 122., 152.)
                + V(102., 106., 94.) * key
                + V(104., 79., 57.) * warm
                + V(101., 76., 53.) * bounce
                + WHITE * (rim * rim * 0.26 + shine * 0.23)
        }
        Mat::Velvet => {
            primary * (0.33 + 0.71 * key)
                + V(3., 0., 2.)
                + V(72., 42., 34.) * warm
                + V(63., 74., 102.) * (rim * rim)
                + V(18., 19., 27.) * shine
                + V(22., 10., 5.) * bounce
        }
        Mat::Gold => {
            V(111., 59., 19.)
                + V(141., 128., 70.) * key
                + GOLD * (warm * 0.8 + 0.45 * rim)
                + WHITE * (shine + 0.47 * (n.1 * 5.).cos().max(0.).powi(5))
        }

        Mat::Primary => {
            primary * (0.64 + 0.43 * key + 0.3 * warm + 0.14 * bounce)
                + V(24., 19., 32.) * rim
                + WHITE * (shine * 0.19)
                + V(34., 18., 8.) * warm
        }
        Mat::Visor => {
            V(8., 8., 17.)
                + V(33., 48., 88.) * key.powi(4)
                + V(72., 42., 29.) * warm
                + V(54., 59., 74.) * rim.powi(3)
                + V(35., 21., 9.) * bounce.powi(4)
                + WHITE * shine.powi(3) * 0.24
                + reflection()
                + studio()
        }
        Mat::Mint => V(103., 247., 198.) + WHITE * (key * 0.22),
        Mat::Cream => {
            V(159., 126., 105.)
                + V(111., 112., 107.) * key
                + V(91., 68., 41.) * warm
                + V(58., 44., 30.) * bounce
                + WHITE * (0.16 * rim + 0.25 * shine)
        }
        Mat::Amber => V(255., 176., 43.) + WHITE * (key * 0.35),
        Mat::Dark => {
            V(31., 34., 55.)
                + V(54., 53., 61.) * key
                + V(63., 42., 36.) * warm
                + WHITE * (shine * 0.12)
        }
        Mat::Mouth => V(45., 13., 15.) + V(69., 21., 8.) * bounce + V(49., 24., 13.) * v,
        Mat::Tongue => V(211., 54., 59.) + V(48., 76., 67.) * key + V(41., 36., 28.) * v,
        Mat::Corona => {
            primary * (0.92 + 0.1 * key)
                + V(35., -41., -20.) * (1. - rim)
                + WHITE * (0.28 * rim + 0.08 * shine)
                + V(34., 49., 17.) * v.powi(5)
        }
        Mat::Sun => {
            primary * (0.91 + 0.08 * key)
                + V(23., 15., -21.)
                + V(46., 47., 22.) * key
                + V(43., 71., 102.) * rim
                + WHITE * (0.49 * rim.powi(3) + 0.08 * shine)
        }
        Mat::Sea => {
            (primary * (0.26 + 0.36 * key) + V(5., 11., 26.) + WHITE * (0.31 * rim + 0.19 * shine))
                .mix(
                    V(205., 165., 159.) + V(44., 59., 85.) * key + V(48., 44., 35.) * bounce,
                    ((v - 0.345) * 3.65).clamp(0., 1.),
                )
        }
        Mat::Wing => {
            (primary * 0.36 + V(14., 20., 31.) + V(48., 52., 69.) * key)
                .mix(V(255., 165., 73.), v.sqrt())
                + WHITE * (0.27 * rim + 0.15 * shine)
                + V(30., 26., 41.) * v.powi(4)
        }
        Mat::Lamp => V(255., 203., 91.) + WHITE * (0.37 * key),
        Mat::Cheek => V(252., 137., 105.) + V(6., 25., 21.) * key,
        Mat::Screen => {
            V(8., 19., 26.)
                + V(46., 47., 54.) * key.powi(3)
                + V(95., 65., 45.) * warm
                + reflection() * 0.24
                + studio() * 0.3
        }
        Mat::Canvas => {
            V(139., 112., 98.)
                + V(105., 105., 99.) * key
                + V(91., 69., 42.) * warm
                + V(49., 39., 30.) * bounce
                + WHITE * (0.19 * rim * rim + 0.081 * shine)
        }
        Mat::Scarf => {
            primary * (0.49 + 0.52 * key + 0.19 * bounce + 0.23 * warm)
                + V(35., 18., 8.) * warm
                + WHITE * (0.16 * rim * rim + 0.087 * shine)
        }
        Mat::Quilt => {
            primary * (0.57 + 0.49 * key + 0.12 * bounce + 0.28 * warm)
                + V(48., 19., 0.) * warm
                + WHITE * (0.15 * rim * rim + 0.13 * shine)
        }
        Mat::Webbing => {
            V(145., 111., 85.)
                + V(99., 98., 96.) * key
                + V(96., 78., 51.) * warm
                + V(39., 32., 29.) * bounce
                + WHITE * (0.19 * rim + 0.1 * shine)
        }
        Mat::Ceramic => {
            V(149., 134., 129.)
                + V(98., 98., 94.) * key
                + V(92., 69., 44.) * warm
                + V(61., 49., 39.) * bounce
                + WHITE * (0.16 * rim * rim + 0.24 * shine)
        }
        Mat::Trim => {
            V(90., 61., 43.)
                + V(119., 109., 87.) * key
                + V(105., 83., 61.) * warm
                + WHITE * (0.12 * rim + 0.71 * shine)
        }
        Mat::Iris => {
            V(9., 10., 22.)
                + V(69., 99., 139.) * key.powi(3)
                + V(129., 76., 31.) * bounce * rim
                + WHITE * (0.14 * rim + 0.63 * shine)
        }
        Mat::Orbit => {
            V(24., 25., 48.)
                + V(42., 54., 78.) * key
                + V(67., 48., 41.) * warm
                + V(34., 31., 59.) * rim
                + WHITE * (0.19 * shine)
        }
        Mat::Enamel => {
            V(138., 21., 20.) + V(119., 46., 32.) * key + WHITE * (shine * 0.9 + rim * 0.3)
        }
    }
}
impl Renderer {
    #[cfg(test)]
    fn software(crew: Crew) -> Self {
        Self {
            attempted: true,
            crew,
            ..Self::default()
        }
    }
    #[cfg(target_family = "wasm")]
    pub(super) fn vertices(&self) -> &[Vertex] {
        &self.vertices
    }
    pub(super) fn prepare(&mut self) {
        if !self.attempted {
            self.attempted = true;
            #[cfg(target_os = "macos")]
            {
                #[cfg(feature = "visual-tests")]
                let force_cpu = std::env::var_os("HALL_PASS_SOFTWARE_GUIDE").is_some();
                #[cfg(not(feature = "visual-tests"))]
                let force_cpu = false;
                if !force_cpu {
                    self.metal = super::metal::Metal::new();
                }
            }
        }
    }
    pub fn accelerated(&self) -> bool {
        #[cfg(target_family = "wasm")]
        {
            self.web.enabled
        }
        #[cfg(target_os = "macos")]
        {
            self.metal.is_some()
        }
        #[cfg(not(any(target_os = "macos", target_family = "wasm")))]
        {
            false
        }
    }
    fn world(&self, p: V) -> V {
        self.origin + (self.right * p.0 + self.down * p.1 + self.forward * p.2) * self.scale
    }
    // Same eight pairs as the Metal resolve. Use the existing depth buffer
    // at native resolution on the portable path.
    fn contacts(&mut self) {
        let n = self.side;
        let pairs = [
            (0.009, 0.),
            (0., 0.009),
            (0.015, 0.015),
            (-0.015, 0.015),
            (0.038, 0.014),
            (-0.014, 0.038),
            (0.032, 0.061),
            (-0.061, 0.032),
        ]
        .map(|(x, y): (f32, f32)| {
            let r = n as f32;
            (
                (x * r).round() as isize,
                (y * r).round() as isize,
                1. / (0.45 * x.hypot(y) * r),
            )
        });
        let rays: [_; 8] = std::array::from_fn(|i| {
            let h = (i + 1) as f32 * 0.011 * n as f32;
            (
                ((-0.46 + 0.23 * (i as f32 * 2.4).cos()) * h).round() as isize,
                (-0.8 * h).round() as isize,
                1. / h,
            )
        });
        let sample = |i: usize, alpha: u8| {
            if alpha == 0 {
                return [0.; 3];
            }
            let x = (i % n) as isize;
            let y = (i / n) as isize;
            let z = self.depth[i];
            let mut shade = 0.;
            for (dx, dy, bias) in pairs {
                let read = |x: isize, y: isize| {
                    if (x as usize) < n && (y as usize) < n {
                        self.depth[y as usize * n + x as usize] - z
                    } else {
                        -10000.
                    }
                };
                let a = read(x + dx, y + dy);
                let b = read(x - dx, y - dy);
                let h = (a * bias).clamp(-1., 1.) + (b * bias).clamp(-1., 1.);
                shade += h.clamp(0., 1.) * (1.25 - a.max(b) * 5. / n as f32).clamp(0., 1.);
            }
            for (dx, dy, inv) in rays {
                let (sx, sy) = ((x + dx) as usize, (y + dy) as usize);
                if sx < n && sy < n {
                    let delta = self.depth[sy * n + sx] - z;
                    shade += 0.46
                        * ((delta * inv - 0.78) * 2.).clamp(0., 1.)
                        * (1.42 - delta * 4. / n as f32).clamp(0., 1.);
                }
            }
            [
                shade.min(8.),
                (alpha == 254) as u8 as f32,
                (alpha == 253) as u8 as f32,
            ]
        };
        // Software startup would otherwise grow Wasm linear memory by a full
        // RGB float texture before the GPU is ready. A tent filter only needs
        // the previous, current and next r rows. Cache before changing alpha.
        let r = (n as f32 * 0.006).round().max(1.) as usize;
        let rolling = cfg!(target_family = "wasm");
        let ring = if rolling { (2 * r + 1) * n } else { n * n };
        self.lighting.resize(ring, [0.; 3]);
        let pixels = self.pixels.as_chunks_mut::<4>().0;
        if !rolling {
            for (i, p) in pixels.iter().enumerate() {
                self.lighting[i] = sample(i, p[3]);
            }
        }
        let mut next = 0;
        for i in 0..pixels.len() {
            if rolling && i % n == 0 {
                while next < (i + (r + 1) * n).min(pixels.len()) {
                    self.lighting[next % ring] = sample(next, pixels[next][3]);
                    next += 1;
                }
            }
            let p = &mut pixels[i];
            if p[3] == 0 {
                continue;
            }
            let mut field = [0.; 3];
            if i % n >= r && i % n + r < n && i >= r * n && i + r * n < n * n {
                for (j, w) in [(i - n * r, 0.0625), (i, 0.125), (i + n * r, 0.0625)] {
                    let row = if rolling { j % ring } else { j };
                    let [a, b, c] = [row - r, row, row + r].map(|idx| self.lighting[idx]);
                    for k in 0..3 {
                        field[k] += (a[k] + 2. * b[k] + c[k]) * w;
                    }
                }
            }
            let [shade, amber, mint] = field;
            if p[3] >= 253 {
                p[3] = 255;
            }
            for (c, (k, a, b)) in
                p[..3]
                    .iter_mut()
                    .zip([(0.079, 0.07, 0.62), (0.07, 0.43, 1.), (0.061, 1., 0.09)])
            {
                let value = *c as f32 * (1. - shade * k);
                *c = (value + (255. - value) * 0.65 * (amber * a + mint * b) + 0.5) as u8;
            }
        }
    }
    fn put(&mut self, i: usize, z: f32, c: V) {
        if z < self.depth[i] {
            return;
        }
        self.depth[i] = z;
        self.pixels[i * 4..][..4].copy_from_slice(&[c.2 as u8, c.1 as u8, c.0 as u8, 255]);
    }
    fn tri(&mut self, a: Vertex, b: Vertex, c: Vertex, material: Mat, closed: bool) {
        if self.accelerated() {
            #[cfg(target_family = "wasm")]
            {
                self.web.layout.push([3, 1, 0, 0]);
                if self.web.packed {
                    for v in [a, b, c] {
                        self.web.positions.push(v.p);
                        self.web.params.extend([v.c.0, v.c.1, v.c.2]);
                    }
                    return;
                }
            }
            #[cfg(target_os = "macos")]
            self.layout.push((3, 1));
            self.vertices.extend([a, b, c]);
            return;
        }
        let p = a.p;
        let s = b.p - p;
        let t = c.p - p;
        let det = s.0 * t.1 - t.0 * s.1;
        if det.abs() < 0.001 || (closed && det < 0.) {
            return;
        }
        let inv = det.recip();
        let min_x = p.0.min(b.p.0).min(c.p.0).ceil() as usize;
        let max_x = (p.0.max(b.p.0).max(c.p.0) as usize).min(self.side - 1);
        let min_y = p.1.min(b.p.1).min(c.p.1).ceil() as usize;
        let max_y = (p.1.max(b.p.1).max(c.p.1) as usize).min(self.side - 1);
        for y in min_y..=max_y {
            let f = y as f32 - p.1;
            for x in min_x..=max_x {
                let e = x as f32 - p.0;
                let u = (e * t.1 - f * t.0) * inv;
                let v = (f * s.0 - e * s.1) * inv;
                if u >= -0.0001 && v >= -0.0001 && u + v <= 1.0001 {
                    let i = y * self.side + x;
                    let z = p.2 + s.2 * u + t.2 * v;
                    if z < self.depth[i] {
                        continue;
                    }
                    let mut color = a.c + (b.c - a.c) * u + (c.c - a.c) * v;
                    if matches!(material, Mat::Velvet) {
                        // Weave coordinates stay on the triangle as the cloth moves.
                        let thread = ((u * 26.) as u32).wrapping_mul(0x9e3779b9)
                            ^ ((v * 36.) as u32).wrapping_mul(0x315eb397);
                        color = color * (0.84 + (thread >> 24) as f32 * 0.00121);
                    }
                    self.put(i, z, color);
                    match material {
                        Mat::Lamp => self.pixels[i * 4 + 3] = 254,
                        Mat::Mint => self.pixels[i * 4 + 3] = 253,
                        _ => {}
                    }
                }
            }
        }
    }
    fn mesh(
        &mut self,
        cols: usize,
        rows: usize,
        m: Mat,
        closed: bool,
        f: impl Fn(usize, usize) -> V,
    ) {
        debug_assert!((2..1024).contains(&cols) && (2..1024).contains(&rows));
        let cloth = matches!(m, Mat::Velvet);
        let gpu = self.accelerated();
        #[cfg(target_family = "wasm")]
        if self.web.packed {
            self.web
                .layout
                .push([cols as u16, rows as u16, m as u16, closed as u16]);
            for y in 0..rows {
                for x in 0..cols {
                    let p = self.world(f(x, y));
                    self.web.positions.push(p);
                }
            }
            return;
        }
        if gpu && !cfg!(target_family = "wasm") {
            // Negative red tags a grid vertex. Pack its coordinates and extents in
            // exact integers so the vertex shader can take adjacent differences.
            #[cfg(target_os = "macos")]
            self.layout.push((cols as u32, rows as u32));
            let tag = -(m as u8 as f32);
            for y in 0..rows {
                for x in 0..cols {
                    let c = V(tag, (x * 1024 + cols) as f32, (y * 1024 + rows) as f32);
                    self.vertices.push(Vertex {
                        p: self.world(f(x, y)),
                        c,
                    });
                }
            }
            return;
        }
        // Reuse the largest grid for every mesh in this frame.
        let mut data = std::mem::take(&mut self.mesh_buffer);
        data.clear();
        for y in 0..rows {
            for x in 0..cols {
                data.push(Vertex {
                    p: self.world(f(x, y)),
                    c: WHITE,
                });
            }
        }
        for y in 0..rows {
            for x in 0..cols {
                let i = y * cols + x;
                let dx = data[if x + 1 < cols { i + 1 } else { i }].p
                    - data[if x > 0 { i - 1 } else { i }].p;
                let dy = data[if y + 1 < rows { i + cols } else { i }].p
                    - data[if y > 0 { i - cols } else { i }].p;
                let mut n = dx.cross(dy).unit();
                if n.2 < 0. {
                    n = n * (-1.)
                }
                let occlusion = match m {
                    Mat::Silk if cols == 89 => 0.69 + 0.31 * (y as f32 * 2.4 / rows as f32).min(1.),
                    Mat::Velvet if cols == COLS => {
                        0.66 + 0.34 * (y as f32 * 3. / rows as f32).min(1.)
                    }
                    _ => 1.,
                };
                let mut ink = light(n, m, self.primary, y as f32 / (rows - 1) as f32);
                if cloth {
                    // A little light from the workspace catches the velvet and its bound edge.
                    ink = ink + self.accent * (0.045 * (1. - n.2));
                    if cols == COLS && (y == rows - 1 || x == 0 || x == cols - 1) {
                        ink = ink.mix(self.accent, 0.19);
                    }
                }
                data[i].c = ink * occlusion;
                if !gpu && x > 0 && y > 0 {
                    self.tri(data[i - cols - 1], data[i - cols], data[i - 1], m, closed);
                    self.tri(data[i], data[i - 1], data[i - cols], m, closed);
                }
            }
        }
        #[cfg(target_family = "wasm")]
        if gpu {
            self.web
                .layout
                .push([cols as u16, rows as u16, m as u16, closed as u16]);
            self.vertices.extend_from_slice(&data);
        }
        self.mesh_buffer = data;
    }
    fn oval(&mut self, pos: V, r: V, m: Mat) {
        fn sphere(k: usize) -> Vec<V> {
            (0..(k + 1) * (k / 2 + 1))
                .map(|index| {
                    let (i, j) = (index % (k + 1), index / (k + 1));
                    let a = i as f32 * TAU / k as f32 + PI;
                    let b = (j as f32 * 2. / k as f32 - 0.5) * PI;
                    V(a.sin() * b.cos(), b.sin(), a.cos() * b.cos())
                })
                .collect()
        }
        static LARGE: LazyLock<Vec<V>> = LazyLock::new(|| sphere(22));
        static SMALL: LazyLock<Vec<V>> = LazyLock::new(|| sphere(12));
        static HERO: LazyLock<Vec<V>> = LazyLock::new(|| sphere(48));
        static PORTRAIT: LazyLock<Vec<V>> = LazyLock::new(|| sphere(80));
        // Only large, exposed curves need extra rings on the full Guide.
        let (k, points) =
            if cfg!(target_os = "macos") && self.side >= 640 && (r.1 > 0.27 || r.0 > 0.36) {
                (80, &*PORTRAIT)
            } else if r.1 > 0.18 || r.0 > 0.26 {
                (48, &*HERO)
            } else if r.1 > 0.08 {
                (22, &*LARGE)
            } else {
                (12, &*SMALL)
            };
        self.mesh(k + 1, k / 2 + 1, m, true, |i, j| {
            let n = points[j * (k + 1) + i];
            pos + V(n.0 * r.0, n.1 * r.1, n.2 * r.2)
        });
    }
    // Intersect the pearl sphere analytically. Local coordinates keep the eyelids
    // and cheek pigment on the surface as the head pivots inside the visor.
    fn face(&mut self, rig: &Pose) {
        let center = self.world(C + V(0., 0.057 * (1. - rig.orb), 0.044));
        let rad = self.scale * 0.35;
        if self.accelerated() {
            self.head = [center.0, center.1, center.2, rad];
            return;
        }
        let gaze = rig.focus;
        let joy = rig.delight;
        let tilt = 0.26 * gaze.1;
        let (s, c) = tilt.sin_cos();
        let open = (1. - rig.blink) * (1. - 0.36 * joy);
        let surprise = rig.held;
        for y in (center.1 - rad).ceil() as usize..self.side.min((center.1 + rad + 1.) as usize) {
            for x in (center.0 - rad).ceil() as usize..self.side.min((center.0 + rad + 1.) as usize)
            {
                let u = (x as f32 - center.0) / rad;
                let v = (y as f32 - center.1) / rad;
                let d = 1. - u * u - v * v;
                if d < 0. {
                    continue;
                }
                let n = V(u, v, d.sqrt());
                let i = y * self.side + x;
                let z = center.2 + rad * n.2;
                if z < self.depth[i] {
                    continue;
                }
                let a = n.dot(self.right);
                let b = n.dot(self.down) * c - n.dot(self.forward) * s;
                let mut ink = V(158., 151., 170.)
                    + V(61., 65., 63.) * n.dot(V(-0.58, -0.5, 0.64)).max(0.)
                    + V(89., 59., 37.) * n.dot(V(0.95, -0.2, 0.25)).max(0.)
                    + V(53., 54., 70.) * (1. - n.2).powi(2)
                    + V(28., 19., 10.) * v.max(0.);
                ink = ink + V(92., 114., 132.) * n.dot(V(-0.57, -0.49, 0.659)).max(0.).powi(96);
                let shadow = ((n.dot(self.down) - 0.29) * 1.55).clamp(0., 1.) * (1. - rig.orb);
                ink = ink * (1. - shadow * 0.35);
                if n.dot(self.forward) > 0.22 {
                    let dx = a.abs() - 0.397;
                    let dy = b + 0.025 + 0.022 * joy;
                    let blush =
                        (1. - ((dx - 0.098) * 3.1).powi(2) - ((dy - 0.269) * 5.5).powi(2)).max(0.);
                    ink = ink.mix(V(255., 142., 96.), blush * blush * (0.66 + 0.29 * joy));
                    if (dx - 0.133).abs() < 0.12 && (dy - 0.262).abs() < 0.04 {
                        for (px, py) in [(0.087, 0.251), (0.17, 0.278), (0.211, 0.236)] {
                            if (dx - px).powi(2) + (dy - py).powi(2) < 0.00042 {
                                ink = WHITE
                            }
                        }
                    }
                    let V(jaw, round, attention) = rig.speech;
                    let width = 0.102 + 0.05 * joy + 0.052 * jaw - 0.052 * round - 0.025 * surprise;
                    if a.abs() < width + 0.04 {
                        let u = (a / width).clamp(-1., 1.);
                        let curve = (1. - u * u).sqrt();
                        let top =
                            0.181 + (0.03 + 0.012 * joy - 0.053 * round - 0.022 * jaw) * curve;
                        let height = 0.022 + 0.078 * joy + 0.225 * jaw + 0.07 * surprise;
                        let lower = top + curve * height;
                        let d =
                            ((a - u * width).powi(2) + (b - b.clamp(top, lower)).powi(2)).sqrt();
                        let tongue =
                            ((b - lower + height * (0.42 - 0.82 * u * u)) * 72.).clamp(0., 1.);
                        let lip = V(53., 25., 36.).mix(V(246., 112., 115.), tongue);
                        ink = ink.mix(lip, ((0.025 - d) * 65.).clamp(0., 1.));
                    }
                    let arch = dy + 0.312 + 0.046 * attention - 2.8 * dx * dx;
                    if dx.abs() < 0.104 {
                        ink = ink.mix(
                            V(98., 62., 62.),
                            (1. - arch.abs() * 42.).max(0.) * (1. - (dx * 9.6).powi(2)) * 0.68,
                        );
                    }
                    let x = dx / (0.212 - 0.013 * surprise);
                    let y = (dy
                        - dx * (0.036 - 0.13 * joy - 0.06 * surprise)
                        - (0.012 + 0.042 * joy) * (x * x - 0.5))
                        / (0.231 + 0.035 * surprise);
                    let eye = x * x + (y / open.max(0.07)).powi(2);
                    if eye < 1.72 {
                        let shade = (1.72 - eye).min(0.72);
                        ink = ink.mix(V(113., 69., 55.), shade * 0.45);
                        if eye <= 1. {
                            let rim = V(54., 31., 31.);
                            let sclera = V(240., 218., 208.)
                                - V(58., 73., 67.) * ((-y).max(0.) * 0.65 + eye * 0.36);
                            let px = x - a.signum() * gaze.0 * 0.36 + 0.086;
                            let py = y - gaze.1 * 0.34 + 0.063;
                            let iris = (px * px * 1.12 + py * py * 0.81) * (1. - 0.23 * surprise);
                            let mut pupil = V(25., 18., 25.)
                                + V(109., 69., 41.) * (py.max(0.) * (iris * 2.).min(1.));
                            let hx = px + 0.22 * a.signum();
                            let hy = py + 0.27;
                            pupil = pupil
                                + WHITE
                                    * ((1. - (hx * hx + hy * hy) * 19.).max(0.) * 1.8
                                        + (1.
                                            - ((hx - 0.46 * a.signum()).powi(2)
                                                + (hy - 0.63).powi(2))
                                                * 62.)
                                            .max(0.)
                                            * 0.65);
                            // The upper lid shades a dark pupil. A band of
                            // amber catches the light just inside the iris.
                            let band =
                                |at: f32, width: f32| (1. - ((iris - at) / width).powi(2)).max(0.);
                            pupil = pupil
                                + V(81., 45., 13.) * (band(0.56, 0.25) * (py + 0.27).clamp(0., 1.));
                            let sclera = sclera * (1. - 0.17 * (-y * 1.8).clamp(0., 1.));
                            let inner = sclera.mix(pupil, ((0.84 - iris) * 11.).clamp(0., 1.));
                            ink = rim.mix(
                                inner,
                                ((0.9 - eye + y * 0.095) * 7.).clamp(0., 1.) * open.min(0.5) * 2.,
                            );
                        }
                    }
                }
                self.put(i, z, ink)
            }
        }
    }
    // Glass is shaded analytically in view space so reflections stay fixed to
    // the light while the eyes, brass trim and helmet roll underneath.
    fn glass(&mut self, center: V, r: f32, orb: f32) {
        let c = self.world(center);
        let rad = self.scale * r;
        if self.accelerated() {
            self.visor = [c.0, c.1, c.2, rad];
            return;
        }
        for y in ((c.1 - rad).ceil() as usize)..self.side.min((c.1 + rad + 1.) as usize) {
            for x in ((c.0 - rad).ceil() as usize)..self.side.min((c.0 + rad + 1.) as usize) {
                let u = (x as f32 - c.0) / rad;
                let v = (y as f32 - c.1) / rad;
                let d = 1. - u * u - v * v;
                if d < 0. {
                    continue;
                }
                let nz = d.sqrt();
                let i = y * self.side + x;
                let z = c.2 + rad * nz;
                if z < self.depth[i] {
                    continue;
                }
                let rim = (1. - nz).powi(3);
                // Resolve both walls in one pass, after all opaque geometry.
                // The distant wall only contributes where the visor is clear.
                if self.depth[i] < c.2 - rad * nz {
                    let shade = V(56., 68., 92.)
                        + V(86., 98., 128.) * (rim + 0.37 - 0.13 * v)
                        + V(118., 91., 64.) * (u + v * 0.54).max(0.);
                    self.put(i, c.2 - rad * nz, shade);
                    self.pixels[i * 4 + 3] = (183. + 72. * rim).min(252.) as u8;
                }
                let base = &self.pixels[i * 4..];
                let mut ink = V(base[2] as f32, base[1] as f32, base[0] as f32);
                // Two reflected studio windows, a narrow double wall and a warm horizon.
                let band = |z: f32, w: f32| (1. - ((nz - z) / w).powi(2)).max(0.);
                let arc = |x: f32, w: f32| (1. - ((u - x) / w).powi(2)).max(0.) * (-v).max(0.);
                let cool = V(153., 209., 255.);
                let amber = V(255., 187., 128.).mix(self.accent, 0.18);
                let sky = (-v * 0.68 - u * 0.43).max(0.);
                let edging = band(0.21, 0.083) * 0.53 + band(0.364, 0.031) * 0.45 + rim * 0.55;
                let left = band(0.61, 0.115) * arc(-0.648, 0.245);
                let right = band(0.475, 0.076) * arc(0.551, 0.256);
                let flare = band(0.47, 0.055) * arc(0.65, 0.1);
                ink = ink.mix(cool, rim * 0.43 + sky * 0.055)
                    + cool * (left * 2.98 + sky * sky * 0.12)
                    + WHITE * (right * 1.47 + flare);
                ink = ink
                    + WHITE * (edging * (0.46 - v * 0.31) + orb * 0.04)
                    + amber * ((0.55 * band(0.275, 0.22) + 0.13) * u.max(0.).powi(3));
                ink = ink + self.accent * (orb * band(0.51, 0.38) * 0.28);
                ink = ink
                    + cool
                        * (band(0.505, 0.092)
                            * arc(-0.59, 0.3)
                            * (0.46 + 0.25 * (49. * nz + 4. * v).sin()))
                    + WHITE * (band(0.18, 0.039) * (0.46 - v).clamp(0., 1.))
                    + amber * (band(0.49, 0.18) * (u * 0.72 + v).clamp(0., 1.) * 0.39);
                let alpha = base[3];
                self.put(i, z, ink);
                self.pixels[i * 4 + 3] = alpha;
            }
        }
    }
}
fn clasp(f: &mut Renderer, emerge: f32) {
    let p = C + (V(0., 0.026, 0.491) - C) * emerge;
    // A raised bezel and alternating facets keep the star readable
    // against both dark velvet and a learner's light custom dye.
    #[cfg(target_os = "macos")]
    f.oval(
        p - V(0., 0., 0.018) * emerge,
        V(0.079, 0.079, 0.022) * emerge,
        Mat::Gold,
    );
    let tip = Vertex {
        p: f.world(p + V(0., 0., 0.062) * emerge),
        c: WHITE,
    };
    for i in 0..10 {
        let edge = |i: i32| {
            let a = PI * i as f32 / 5.;
            let r = if i % 2 == 0 { 0.098 } else { 0.055 };
            Vertex {
                p: f.world(p + V(r * a.sin(), -r * a.cos(), 0.) * emerge),
                c: GOLD * (0.72 + 0.38 * a.cos()),
            }
        };

        let a = edge(i);
        let b = edge(i + 1);
        let facet = if i % 2 == 0 {
            V(255., 225., 141.)
        } else {
            V(224., 139., 44.)
        };
        let scale = |v: Vertex| Vertex {
            p: v.p.mix(tip.p, 0.165),
            c: facet + WHITE * ((i as f32 * 2.5).cos() * 0.11),
        };
        let (a1, b1) = (scale(a), scale(b));
        f.tri(a, b, a1, Mat::Gold, false);
        f.tri(b, a1, b1, Mat::Gold, false);
        f.tri(a1, b1, tip, Mat::Gold, false)
    }
}
impl Renderer {
    pub fn draw(&mut self, body: &Rig, side: usize, tint: u32) -> Vec<u8> {
        match self.frame(body, side, tint, false) {
            Frame::Pixels(pixels, width) => {
                debug_assert_eq!(width, side);
                pixels
            }
            #[cfg(target_os = "macos")]
            Frame::Surface(_) => unreachable!("still artwork needs pixels"),
        }
    }

    pub(super) fn frame(&mut self, body: &Rig, side: usize, tint: u32, live: bool) -> Frame {
        self.prepare();
        // A failed Metal submission can switch the current draw to software.
        // Apply the same budget on that first retry as on later stage draws.
        let side = if live && !self.accelerated() {
            side.min(576)
        } else {
            side
        };
        let rig = body.pose();
        let accent = V(
            (tint >> 16) as f32,
            ((tint >> 8) & 255) as f32,
            (tint & 255) as f32,
        );
        let t = rig.phase;
        let o = rig.orb;
        // Stage each silhouette in three-quarter view even with a stationary pointer.
        let (turn, lean, pitch) = match self.crew.selected {
            Character::Kip => (-0.37, 0.207, -0.042),
            Character::Puff => (-0.33, 0.105, -0.08),
            Character::Wisp => (0.221, -0.217, 0.),
            Character::Luma => (0.045, -0.18, -0.04),
            Character::Byte => (0.37, -0.156, 0.14),
            Character::Sol => (0.03, -0.16, 0.),
        };
        let yaw = rig.gaze.0 * 0.32 + turn * (1. - o);
        let rhythm = match self.crew.selected {
            Character::Sol => 0.063 * (t * 1.3).sin(),
            Character::Luma => 0.083 * (t * 2.87 - 1.1).sin(),
            Character::Puff => 0.05 * (t * 2.28).sin(),
            Character::Byte => 0.063 * (t * 3.42).sin(),
            Character::Kip => 0.04 * (t * 2.86).cos(),
            Character::Wisp => 0.054 * (t * 1.24).sin(),
        };
        let roll = rig.roll + (lean + rhythm) * (1. - rig.held * 0.72);
        let nod = if self.crew.selected == Character::Wisp {
            0.
        } else {
            pitch - rig.gaze.1 * 0.16 + 0.043 * (t * 2.3).sin()
        };
        let (s, c) = roll.sin_cos();
        let (u, v) = yaw.sin_cos();
        let down = V(-s, c, 0.);
        let right = V(c * v, s * v, -u);
        let forward = V(c * u, s * u, v);
        let (d, e) = nod.sin_cos();
        let (down, forward) = (down * e + forward * d, forward * e - down * d);
        let span = side as f32 * 0.5;
        let scale = span * (0.896 - o * 0.244);
        let f = self;
        f.side = side;
        f.accent = accent;
        let dye = f.crew.color();
        f.primary = V(
            (dye >> 16) as f32,
            ((dye >> 8) & 255) as f32,
            (dye & 255) as f32,
        );
        if !f.accelerated() {
            f.depth.resize(side * side, 0.);
            f.depth.fill(-10000.);
        }
        #[cfg(target_os = "macos")]
        f.layout.clear();
        f.vertices.clear();
        f.visor = [0.; 4];
        f.head = [0.; 4];
        #[cfg(target_family = "wasm")]
        f.web.layout.clear();
        #[cfg(target_family = "wasm")]
        if f.web.packed {
            // Reuse software startup allocations for GPU mesh storage.
            if !f.depth.is_empty() {
                f.depth = Vec::new();
                f.lighting = Vec::new();
                f.mesh_buffer = Vec::new();
            }
            // Reserve the unfolded mesh up front, avoiding growth and copies
            // as each part is appended. The palette follows eight scene vectors.
            f.web.positions.clear();
            f.web.positions.reserve_exact(11_073);
            f.web.params.clear();
            f.web.params.reserve_exact(40 + 108 * 3);
            f.web.params.resize(32, 0.);
            for v in [f.primary, f.accent] {
                f.web.params.extend([v.0, v.1, v.2, 0.]);
            }
        }
        #[cfg(target_os = "macos")]
        let share = live && !f.copy_output && f.accelerated();
        #[cfg(not(target_os = "macos"))]
        let share = cfg!(target_family = "wasm") && f.accelerated();
        if !share {
            f.pixels = vec![0; side * side * 4];
        }
        f.right = right;
        f.down = down;
        f.forward = forward;
        f.scale = scale;
        if f.crew.selected == Character::Wisp {
            f.origin = V(span, span * (1. - 0.275 * (1. - o)), 0.) + down * (0.301 * scale);
            let emerge = 1. - o;
            if emerge > 0.025 {
                let fold = |p: V| C + (p - C) * emerge;
                // The bell flares into a scalloped hem that follows the pendulum.
                let slices: [_; 89] = std::array::from_fn(|x| {
                    let a = x as f32 * TAU / 88. + PI;
                    (a.sin(), a.cos(), a * 7., (a * 3. + t * 3.).sin())
                });
                // The 89 vertices in a row share the same height and curl.
                // Only the angular ripple varies around the circumference.
                let skirt: [_; 26] = std::array::from_fn(|y| {
                    let curl = (y as f32 - 20.).max(0.) * PI / 5.;
                    let h = (y as f32 / 20.).min(1.);
                    (h, 0.92 * (2. * t - h * 1.35).sin(), curl.sin(), curl.cos())
                });
                f.mesh(89, 26, Mat::Silk, false, |x, y| {
                    let (sin, cos, angle, ripple) = slices[x];
                    let (h, offset, lift, bend) = skirt[y];
                    let wave = (angle + offset).cos();
                    let r = 0.219 + 0.171 * h * h + 0.064 * h * wave
                        - 0.034 * rig.held
                        - 0.027 * (1. - bend);
                    fold(
                        V(
                            sin * r,
                            -0.11 + h * (0.643 + 0.025 * wave + 0.054 * ripple) + 0.031 * lift,
                            cos * r * 0.95,
                        ) + rig.swing * h.powi(2),
                    )
                });
                let longitude: [_; 23] =
                    std::array::from_fn(|x| (x as f32 * TAU / 22. + PI).sin_cos());
                let latitude: [_; 14] = std::array::from_fn(|y| {
                    let (sin, cos) = ((y as f32 / 13. - 0.5) * PI).sin_cos();
                    let h = sin * 0.5 + 0.5;
                    (sin, h, 0.119 * cos * (1.17 - 0.48 * h))
                });
                for sign in [-1., 1.] {
                    let kick = (t * 2.35 + 0.42).cos() * sign;
                    f.mesh(23, 14, Mat::Silk, true, |x, y| {
                        let (sin, cos) = longitude[x];
                        let (lift, h, r) = latitude[y];
                        fold(
                            V(
                                sign * (0.113 - 0.038 * h) + sin * r,
                                0.485 + 0.241 * lift + kick * 0.079 * h,
                                0.055 + cos * r - 0.158 * h * h + kick * 0.086 * h,
                            ) + rig.swing * (0.87 + h * 0.26),
                        )
                    });
                }
                f.mesh(COLS, ROWS, Mat::Velvet, false, |x, y| {
                    fold(body.cloth(y * COLS + x))
                });
                // The rolled hem and piping follow the simulated panels,
                // including the inner edges that curl up when pulled.
                f.tube(Mat::Velvet, COLS - 1, V(0., 1., 0.), |u| {
                    let at = (u * (COLS - 1) as f32).round() as usize;
                    (fold(body.cloth((ROWS - 1) * COLS + at)), 0.012 * emerge)
                });
                // Inset gilt cord. Follow the draped panels (including a
                // turned-up hem) instead of projecting a line over the cloth.
                #[cfg(target_os = "macos")]
                f.tube(Mat::Gold, COLS - 1, V(0., 1., 0.), |u| {
                    let x = (u * (COLS - 1) as f32).round() as usize;
                    let at = (ROWS - 2) * COLS + x;
                    let tangent = body.cloth(at + usize::from(x + 1 < COLS))
                        - body.cloth(at - usize::from(x > 0));
                    let drop = body.cloth(at + COLS) - body.cloth(at - COLS);
                    let surface = body.cloth(at).mix(body.cloth(at + COLS), 0.17);
                    (
                        fold(surface + tangent.cross(drop).unit() * 0.004),
                        0.0055 * emerge,
                    )
                });
                for edge in [0, COLS - 1] {
                    f.tube(Mat::Velvet, ROWS - 1, V(0., 0., 1.), |u| {
                        let j = (u * (ROWS - 1) as f32).round() as usize;
                        (fold(body.cloth(j * COLS + edge)), 0.012 * emerge)
                    });
                }
                {
                    // Embroidered stars stay attached to the simulated cloth.
                    let mut last = None;
                    for (x, y) in [(60, 4), (59, 6), (57, 7), (58, 9)] {
                        let p = fold(body.cloth(y * COLS + x) + V(-0.009, 0., 0.012));
                        if let Some(prev) = last {
                            let a = f.world(prev);
                            let b = f.world(p);
                            if f.accelerated() {
                                let width = (f.scale * 0.0045 * emerge).max(0.52);
                                let n = V(-(a.1 - b.1), a.0 - b.0, 0.).unit() * width;
                                let point = |p: V| Vertex {
                                    p: p + V(0., 0., 1.),
                                    c: GOLD,
                                };
                                f.tri(point(a - n), point(a + n), point(b + n), Mat::Gold, false);
                                f.tri(point(a - n), point(b + n), point(b - n), Mat::Gold, false);
                            } else {
                                let steps = (a - b).len().ceil() as usize;
                                for i in 0..steps {
                                    let q = a.mix(b, i as f32 / steps as f32);
                                    let (x, y) = (q.0 as usize, q.1 as usize);
                                    if x < side && y < side {
                                        f.put(y * side + x, q.2 + 1., GOLD)
                                    }
                                }
                            }
                        }
                        last = Some(p);
                        f.oval(p, V(0.021, 0.021, 0.021) * emerge, Mat::Gold);
                        f.oval(
                            p + V(0., 0., 0.017) * emerge,
                            V(0.012, 0.012, 0.009) * emerge,
                            Mat::Silk,
                        );
                    }
                }
            }
            // Pearl face and brass pressure seals.
            f.face(&rig);
            if emerge > 0.025 {
                for sign in [-1., 1.] {
                    for (d, h, mat) in [
                        (0.424, 0.107, Mat::Dark),
                        (0.448, 0.104, Mat::Gold),
                        (0.471, 0.094, Mat::Dark),
                        (0.486, 0.085, Mat::Gold),
                        (0.506, 0.065, Mat::Dark),
                        (0.515, 0.051, Mat::Gold),
                    ] {
                        f.oval(
                            C + V(sign * d * emerge, 0.056, 0.),
                            V(0.019, h, h) * emerge,
                            mat,
                        )
                    }
                }

                // Rolled double collar with a shallow opening beneath the star.
                static COLLAR: LazyLock<[Vec<V>; 2]> = LazyLock::new(|| {
                    [0., 1.].map(|layer| {
                        (0..73 * 19)
                            .map(|i| {
                                let (x, y) = (i % 73, i / 73);
                                let a = x as f32 * TAU / 72. + PI;
                                let b = y as f32 * TAU / 18.;
                                let pinch = (1. - a.cos()).min(0.21) / 0.21;
                                let rad =
                                    0.36 + 0.083 * b.cos() + 0.024 * (1. - pinch) + layer * 0.016;
                                let drop = 0.012
                                    + 0.063 * layer
                                    + 0.027 * (a * 3. + layer * 1.4).sin()
                                    + 0.016 * (a * 4.).cos()
                                    - 0.081 * a.sin().abs();
                                V(
                                    rad * a.sin(),
                                    drop + 0.082 * b.sin() * (0.56 + 0.44 * pinch),
                                    rad * a.cos(),
                                ) - C
                            })
                            .collect()
                    })
                });
                for layer in COLLAR.iter() {
                    f.mesh(73, 19, Mat::Velvet, true, |x, y| {
                        C + layer[y * 73 + x] * emerge
                    });
                }
                clasp(f, emerge);
            }
            f.glass(C, 0.46, o);
        } else {
            f.origin = V(span, span, 0.);
            f.scale = scale * (1. - 0.52 * o);
            f.model(rig);
            if o > 0.01 {
                f.scale = scale;
                f.glass(V::default(), 0.46 * o, o);
            }
        }
        #[cfg(target_family = "wasm")]
        if f.web.enabled {
            let pack = |v: V, w| [v.0, v.1, v.2, w];
            f.web.scene = [
                f.visor,
                f.head,
                pack(right, side as f32),
                pack(down, rig.blink),
                pack(forward, rig.held),
                pack(accent, o),
                pack(rig.focus, rig.delight),
                pack(rig.speech, 0.),
            ];
        }
        #[cfg(target_os = "macos")]
        if let Some(metal) = &mut f.metal {
            let pack = |v: V, w| [v.0, v.1, v.2, w];
            let scene = [
                f.visor,
                f.head,
                pack(right, side as f32),
                pack(down, rig.blink),
                pack(forward, rig.held),
                pack(accent, o),
                pack(rig.focus, rig.delight),
                pack(f.primary, rig.phase),
                pack(rig.speech, 0.),
            ];
            match metal.draw(
                side,
                &scene,
                &f.vertices,
                &f.layout,
                (!share).then_some(f.pixels.as_mut_slice()),
                f.stream,
            ) {
                Ok(Some(surface)) => return Frame::Surface(surface),
                Ok(None) => {}
                Err(()) => {
                    // Preserve full-quality Metal if only CoreVideo is unavailable.
                    if share {
                        f.copy_output = true;
                    } else {
                        f.metal = None;
                    }
                    return f.frame(body, side, tint, live);
                }
            }
        }
        if !f.accelerated() {
            f.contacts();
        }
        Frame::Pixels(std::mem::take(&mut f.pixels), side)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(target_os = "macos")]
    fn shared_surfaces_match_readback_and_preserve_in_flight_frames() {
        use objc2_core_video::*;
        fn matches(surface: &CVPixelBuffer, side: usize, reference: &[u8]) {
            assert_eq!(CVPixelBufferGetWidth(surface), side);
            assert_eq!(CVPixelBufferGetHeight(surface), side);
            assert_eq!(
                CVPixelBufferGetPixelFormatType(surface),
                kCVPixelFormatType_32BGRA
            );
            let flags = CVPixelBufferLockFlags::ReadOnly;
            // SAFETY: Read only completed buffers. Each row has at least
            // side*4 bytes and remains locked for the whole comparison.
            let equal = unsafe {
                assert_eq!(
                    CVPixelBufferLockBaseAddress(surface, flags),
                    kCVReturnSuccess
                );
                let stride = CVPixelBufferGetBytesPerRow(surface);
                let base = CVPixelBufferGetBaseAddress(surface).cast::<u8>();
                let equal = !base.is_null()
                    && stride >= side * 4
                    && reference.len() == side * side * 4
                    && reference
                        .chunks_exact(side * 4)
                        .enumerate()
                        .all(|(y, row)| {
                            std::slice::from_raw_parts(base.add(y * stride), row.len()) == row
                        });
                assert_eq!(
                    CVPixelBufferUnlockBaseAddress(surface, flags),
                    kCVReturnSuccess
                );
                equal
            };
            assert!(
                equal,
                "shared surface differs from the original BGRA output"
            );
        }
        let mut live = Renderer::default();
        let mut copied = Renderer::default();
        let mut rig = Rig::default();
        for &id in Character::ALL {
            live.crew = live.crew.pick(id);
            copied.crew = live.crew;
            let mut held = None;
            for (side, stream) in [
                (1152, false),
                (1152, true),
                (1152, true),
                (1152, true),
                (317, true),
                (317, false),
            ] {
                live.stream = stream;
                copied.stream = stream;
                rig.advance(1. / 60., V(500., 300., 0.), V(-0.6, 0.3, 0.), stream, false);
                let Frame::Surface(surface) = live.frame(&rig, side, 0xffbb66, true) else {
                    panic!("no shared surface for {id:?}");
                };
                let reference = copied.draw(&rig, side, 0xffbb66);
                assert!(copied.accelerated());
                matches(&surface, side, &reference);
                held.get_or_insert((surface, reference));
            }
            let (surface, reference) = held.unwrap();
            matches(&surface, 1152, &reference);
        }
    }

    #[test]
    fn live_software_retry_keeps_its_pixel_budget() {
        let mut renderer = Renderer::software(Crew::default());
        match renderer.frame(&Rig::default(), 1152, 0xffbb66, true) {
            Frame::Pixels(pixels, width) => {
                assert_eq!(width, 576);
                assert_eq!(pixels.len(), 576 * 576 * 4);
            }
            #[cfg(target_os = "macos")]
            Frame::Surface(_) => panic!("software renderer returned a Metal surface"),
        }
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn metal_matches_software() {
        let mut cpu = Renderer::software(Crew::default());
        let mut gpu = Renderer::default();
        let mut rig = Rig::default();
        for i in 0..4 {
            for _ in 0..20 {
                rig.advance(
                    1. / 120.,
                    V(420., 110., 0.),
                    V(-0.8, 0.1, 0.),
                    i == 1,
                    i > 1,
                );
            }
            let a = cpu.draw(&rig, 304, 0xffbb66);
            let b = gpu.draw(&rig, 304, 0xffbb66);
            assert!(gpu.accelerated());
            let delta = a
                .iter()
                .zip(&b)
                .map(|(x, y)| x.abs_diff(*y) as usize)
                .sum::<usize>() as f32
                / a.len() as f32;
            assert!(delta < 2., "mean channel error {delta}");
        }
    }
    #[test]
    #[cfg(target_os = "macos")]
    fn metal_stream_flushes_on_pause_or_resize() {
        let mut renderer = Renderer {
            stream: true,
            ..Default::default()
        };
        let mut rig = Rig::default();
        let first = renderer.draw(&rig, 168, 0x9988ff);
        rig.pause(false, V(0.85, -0.25, 0.));
        let delayed = renderer.draw(&rig, 168, 0x9988ff);
        assert_eq!(delayed, first);
        let current = renderer.draw(&rig, 168, 0x9988ff);
        assert_ne!(first, current);
        renderer.stream = false;
        rig.pause(true, V::default());
        let still = renderer.draw(&rig, 168, 0x9988ff);
        assert_ne!(current, still);
        assert_eq!(renderer.draw(&rig, 168, 0x9988ff), still);
        renderer.stream = true;
        renderer.draw(&rig, 168, 0x9988ff);
        let resized = renderer.draw(&rig, 212, 0x9988ff);
        assert_eq!(resized.len(), 212 * 212 * 4);
        assert_eq!(resized, renderer.draw(&rig, 212, 0x9988ff));
    }
    #[test]
    fn visor_is_transparent_and_fast_tugs_stay_inside_frame() {
        const SIDE: usize = 144;
        let mut rig = Rig::default();
        let mut renderer = Renderer::default();
        for i in 0..90 {
            let sign = if i / 10 % 2 == 0 { 1. } else { -1. };
            rig.advance(
                1. / 60.,
                V(sign * 1200., -1200., 0.),
                V(-sign, 0., 0.),
                true,
                i > 60,
            );
            if i % 3 == 0 {
                let frame = renderer.draw(&rig, SIDE, 0xffcc88);
                assert!(
                    frame
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .any(|p| p[3] > 0 && p[3] < 255)
                );
                for (j, p) in frame.as_chunks::<4>().0.iter().enumerate() {
                    if j % SIDE == 0
                        || j % SIDE == SIDE - 1
                        || j / SIDE == 0
                        || j / SIDE == SIDE - 1
                    {
                        assert_eq!(p[3], 0, "clipped at frame {i}, pixel {j}");
                    }
                }
            }
        }
        assert!(rig.pose().orb > 0.99);
        assert_ne!(
            renderer.draw(&rig, SIDE, 0x9988ff),
            renderer.draw(&rig, SIDE, 0xff8855)
        );
    }
}

#[cfg(test)]
mod gallery {
    use super::*;
    #[test]
    fn all_six_faces_articulate_and_pause() {
        let mut body = Rig::default();
        let mut open = Rig::default();
        let mut rounded = Rig::default();
        open.articulation = V(0.65, 0., 0.);
        rounded.articulation = V(0.65, 1., 0.);
        for _ in 0..42 {
            for rig in [&mut body, &mut open, &mut rounded] {
                rig.advance(1. / 120., V::default(), V::default(), false, false);
            }
        }
        for &id in Character::ALL {
            let mut renderer = Renderer::software(Crew::default().pick(id));
            // Hold jaw and head motion fixed so only the mouth can change.
            let mut check_rounding = |side| {
                let wide = renderer.draw(&open, side, 0xb8cff1);
                let pursed = renderer.draw(&rounded, side, 0xb8cff1);
                let changed = wide
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(pursed.as_chunks::<4>().0)
                    .filter(|(a, b)| a.iter().zip(*b).any(|(x, y)| x.abs_diff(*y) > 30))
                    .count();
                assert!(
                    changed >= 2 * (side / 100).pow(2),
                    "{id:?} at {side}px changed {changed} pixels"
                );
            };
            check_rounding(100);
            check_rounding(200);
            let closed = renderer.draw(&body, 240, 0xb8cff1);
            let speaking = renderer.draw(&open, 240, 0xb8cff1);
            assert!(
                closed
                    .iter()
                    .zip(speaking)
                    .filter(|(a, b)| a.abs_diff(*b) > 30)
                    .count()
                    > 40,
                "{id:?}"
            );
        }
        open.pause(false, V::default());
        assert_eq!(open.pose().speech, V::default());
    }

    // Rebuild the public illustration directly from the current character rig.
    #[test]
    #[ignore = "explicit website art export"]
    fn export_web_guide() {
        const SIDE: usize = 900;
        let mut body = Rig::default();
        for frame in 0..64 {
            body.cue = (super::super::rig::Emotion::Celebrating, frame as f32 / 120.);
            body.advance(
                1. / 120.,
                V(-0.26, 0.08, 0.),
                V(-0.68, 0.14, 0.),
                false,
                false,
            );
        }
        let mut pixels = Renderer::default().draw(&body, SIDE, 0xb8cff1);
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        let file = std::fs::File::create("website/orbit/wisp.png").unwrap();
        let mut encoder = png::Encoder::new(file, SIDE as u32, SIDE as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&pixels)
            .unwrap();
    }

    #[test]
    fn contact_sheet() {
        const SIDE: usize = 300;
        let mut app = Renderer::default();
        let mut cpu = Renderer::software(Crew::default());
        let width = SIDE * 3;
        let height = SIDE * Character::ALL.len().div_ceil(3);
        let mut sheet = vec![0; width * height * 4];
        let mut body = Rig::default();
        for _ in 0..42 {
            body.advance(1. / 120., V::default(), V(0.31, -0.21, 0.), false, false);
        }
        for (i, &id) in Character::ALL.iter().enumerate() {
            app.crew = Crew::default().pick(id);
            cpu.crew = app.crew;
            let frame = app.draw(&body, SIDE, 0xb8cff1);
            let fallback = cpu.draw(&body, SIDE, 0xb8cff1);
            let delta = frame
                .iter()
                .zip(&fallback)
                .map(|(x, y)| x.abs_diff(*y) as usize)
                .sum::<usize>() as f32
                / frame.len() as f32;
            assert!(delta < 2., "{id:?} mean channel error {delta}");
            let original = app.crew;
            app.crew = original.dyed(Some(0xc437ac));
            let changed = app.draw(&body, SIDE, 0xb8cff1);
            assert!(
                changed
                    .iter()
                    .zip(&frame)
                    .filter(|(x, y)| x.abs_diff(**y) > 15)
                    .count()
                    > SIDE * 2,
                "{id:?} primary"
            );
            for (j, p) in frame.as_chunks::<4>().0.iter().enumerate() {
                let x = j % SIDE + i % 3 * SIDE;
                let y = j / SIDE + i / 3 * SIDE;
                let dst = (y * width + x) * 4;
                sheet[dst..dst + 4].copy_from_slice(&[p[2], p[1], p[0], p[3]]);
            }
        }
        if let Some(path) = std::env::var_os("HALL_PASS_SHEET") {
            let mut enc = png::Encoder::new(
                std::fs::File::create(path).unwrap(),
                width as u32,
                height as u32,
            );
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header()
                .unwrap()
                .write_image_data(&sheet)
                .unwrap();
        }
    }

    // Sweep beyond the short drag test. A long scarf can cross the frame
    // only when its wave, body swing and look direction coincide.
    #[test]
    #[ignore = "full 2400-pose sweep for companion model changes"]
    fn movement_envelope() {
        const N: usize = 156;
        let mut renderer = Renderer::default();
        for &id in Character::ALL {
            renderer.crew = renderer.crew.pick(id);
            let mut body = Rig::default();
            for step in 0..400 {
                let t = step as f32 * 0.08;
                let direction = V((2.5 * t).sin().signum(), (1.68 * t).sin().signum(), 0.);
                body.advance(
                    0.08,
                    direction * 1250.,
                    V((t * 0.47).cos(), (t * 1.2).sin(), 0.),
                    (3. * t).cos() > 0.,
                    false,
                );
                let frame = renderer.draw(&body, N, 0xb8cff1);
                let pixels = frame.as_chunks::<4>().0;
                for i in 0..N {
                    for edge in [i, N * (N - 1) + i, i * N, i * N + N - 1] {
                        assert_eq!(
                            pixels[edge][3], 0,
                            "{id:?} clipped in pose {step} at {edge}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn guides_keep_transparent_margins() {
        let mut r = Renderer::default();
        for &id in Character::ALL {
            r.crew = r.crew.pick(id);
            let mut body = Rig::default();
            for i in 0..120 {
                let dir = if i / 28 % 2 == 0 { 1. } else { -1. };
                body.advance(
                    1. / 60.,
                    V(1200. * dir, 1000. * dir, 0.),
                    V(dir, 0., 0.),
                    i < 80,
                    i > 90,
                );
                if i % 7 != 0 {
                    continue;
                }
                const N: usize = 140;
                let frame = r.draw(&body, N, 0xffcc88);
                assert!(frame.as_chunks::<4>().0.iter().any(|p| p[3] > 0));
                for (j, p) in frame.as_chunks::<4>().0.iter().enumerate() {
                    if j % N == 0 || j % N == N - 1 || j / N == 0 || j / N == N - 1 {
                        assert_eq!(p[3], 0, "{id:?} clipped {i} at {j}");
                    }
                }
            }
        }
    }
}

#[cfg(all(test, not(target_family = "wasm")))]
#[path = "render/web.rs"]
mod web;
