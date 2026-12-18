use super::render::Vertex;

// The WebGL attribute offsets in guide-gl.js expect two tightly packed vec3s.
const _: () = assert!(size_of::<Vertex>() == 24);

// A guide's pose changes every frame, but its grid dimensions and materials
// usually stay fixed. Compare the ordered list of parts, including optional
// props and individual triangles, rather than assuming one layout per actor.
#[derive(Default)]
pub(crate) struct Topology {
    layout: Vec<[u16; 4]>,
    tags: Vec<[u16; 4]>,
    indices: Vec<u32>,
    revision: usize,
}

impl Topology {
    pub(crate) fn buffers(
        &mut self,
        vertices: &[Vertex],
        layout: &[[u16; 4]],
        scene: &[[f32; 4]; 8],
    ) -> [usize; 7] {
        if layout != self.layout {
            self.layout.clear();
            self.layout.extend_from_slice(layout);
            self.indices.clear();
            self.tags.clear();
            for &[columns, rows, material, closed] in layout {
                if rows == 1 {
                    let i = self.tags.len() as u32;
                    self.tags.extend([[0; 4]; 3]);
                    self.indices.extend([i, i + 1, i + 2]);
                    continue;
                }
                for y in 0..rows {
                    for x in 0..columns {
                        let d = self.tags.len() as u32;
                        self.tags.push([x, y, material, closed]);
                        if x != 0 && y != 0 {
                            let b = d - u32::from(columns);
                            self.indices.extend([b - 1, b, d - 1, d, d - 1, b]);
                        }
                    }
                }
            }
            self.revision = self.revision.wrapping_add(1);
        }
        debug_assert_eq!(self.tags.len(), vertices.len());
        [
            vertices.as_ptr() as usize,
            vertices.len(),
            self.indices.as_ptr() as usize,
            self.indices.len(),
            self.tags.as_ptr() as usize,
            scene.as_ptr() as usize,
            self.revision,
        ]
    }
}
