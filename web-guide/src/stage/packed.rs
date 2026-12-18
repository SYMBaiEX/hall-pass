//! Wisp positions move every frame. The vertex shader reconstructs normals
//! from neighboring positions and shades the four materials on the GPU.
use super::{V, render::WebMesh};

const _: () = assert!(size_of::<V>() == 12);

#[derive(Default)]
pub(super) struct PackedTopology {
    layout: Vec<[u16; 4]>,
    tags: Vec<[u16; 4]>,
    indices: Vec<u16>,
    revision: usize,
}

impl PackedTopology {
    pub(super) fn buffers(&mut self, mesh: &mut WebMesh) -> [usize; 7] {
        let layout = mesh.layout.as_slice();
        mesh.params[..32].copy_from_slice(mesh.scene.as_flattened());
        if layout != self.layout {
            self.layout.clear();
            self.layout.extend_from_slice(layout);
            self.tags.clear();
            self.indices.clear();
            assert!(mesh.positions.len() <= 65536);
            self.tags.reserve_exact(mesh.positions.len());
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
            assert_eq!(self.tags.len(), mesh.positions.len());
            assert_eq!(mesh.params.len(), 40 + usize::from(color_index) * 3);
            self.revision = self.revision.wrapping_add(1);
        }
        [
            mesh.positions.as_ptr() as usize,
            mesh.positions.len(),
            self.indices.as_ptr() as usize,
            self.indices.len(),
            self.tags.as_ptr() as usize,
            mesh.params.as_ptr() as usize,
            self.revision,
        ]
    }
}
