//! Wisp positions move every frame. The vertex shader reconstructs normals
//! from neighboring positions and shades the four materials on the GPU.
use super::V;

const _: () = assert!(size_of::<V>() == 12);
const UNIFORMS: usize = 40;
const RAW_COLORS: usize = 108;

#[derive(Default)]
pub(super) struct Packed {
    pub active: bool,
    pub positions: Vec<V>,
    params: Vec<f32>,
    layout: Vec<[u16; 4]>,
    tags: Vec<[u16; 4]>,
    indices: Vec<u16>,
    revision: usize,
}

impl Packed {
    pub fn begin(&mut self, primary: V, accent: V) {
        self.positions.clear();
        self.positions.reserve_exact(11_073);
        self.params.clear();
        self.params.reserve_exact(UNIFORMS + RAW_COLORS * 3);
        self.params.resize(32, 0.);
        for v in [primary, accent] {
            self.params.extend([v.0, v.1, v.2, 0.]);
        }
    }

    pub fn triangle_vertex(&mut self, position: V, color: V) {
        self.positions.push(position);
        self.params.extend([color.0, color.1, color.2]);
    }

    pub fn buffers(&mut self, layout: &[[u16; 4]], scene: &[[f32; 4]; 8]) -> [usize; 7] {
        self.params[..32].copy_from_slice(scene.as_flattened());
        if layout != self.layout {
            self.layout.clear();
            self.layout.extend_from_slice(layout);
            self.tags.clear();
            self.indices.clear();
            assert!(self.positions.len() <= 65536);
            self.tags.reserve_exact(self.positions.len());
            self.indices.reserve_exact(59_484);
            let mut color_index = 0u16;
            for &[cols, rows, material, closed] in layout {
                if rows == 1 {
                    // The thread and clasp are individual triangles. Their
                    // static RGB triples follow the ten vec4 uniforms.
                    assert_eq!(cols, 3);
                    for _ in 0..3 {
                        self.indices.push(self.tags.len() as u16);
                        self.tags.push([0, 0, 0, color_index]);
                        color_index += 1;
                    }
                    continue;
                }
                assert!(cols <= 255 && rows <= 255 && (1..=4).contains(&material));
                let flags = material | (closed << 8);
                let dims = cols | (rows << 8);
                for y in 0..rows {
                    for x in 0..cols {
                        let d = self.tags.len() as u16;
                        self.tags.push([x, y, flags, dims]);
                        if x > 0 && y > 0 {
                            let b = d - cols;
                            self.indices.extend([b - 1, b, d - 1, d, d - 1, b]);
                        }
                    }
                }
            }
            assert_eq!(self.tags.len(), self.positions.len());
            assert!(usize::from(color_index) <= RAW_COLORS);
            assert_eq!(self.params.len(), UNIFORMS + usize::from(color_index) * 3);
            self.revision = self.revision.wrapping_add(1);
        }
        [
            self.positions.as_ptr() as usize,
            self.positions.len(),
            self.indices.as_ptr() as usize,
            self.indices.len(),
            self.tags.as_ptr() as usize,
            self.params.as_ptr() as usize,
            self.revision,
        ]
    }
}
