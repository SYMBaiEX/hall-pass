//! A window-local, pipelined Metal render pass. No borrowed pointer escapes hp_draw.
use super::render::Vertex;
use objc2_core_foundation::CFRetained;
use objc2_core_video::CVPixelBuffer;
pub(super) type Surface = CFRetained<CVPixelBuffer>;
use std::ffi::c_void;
use std::ptr::NonNull;
unsafe extern "C" {
    fn hp_create(source: *const u8, len: usize) -> *mut c_void;
    fn hp_destroy(renderer: *mut c_void);
    fn hp_draw(
        renderer: *mut c_void,
        side: usize,
        scene: *const [f32; 4],
        scene_bytes: usize,
        vertices: *const Vertex,
        vertex_bytes: usize,
        indices: *const u32,
        count: usize,
        out: *mut u8,
        surface: *mut *mut CVPixelBuffer,
        stream: bool,
    ) -> bool;
}
pub(super) struct Metal {
    renderer: NonNull<c_void>,
    layout: Vec<(u32, u32)>,
    indices: Vec<u32>,
}
impl Metal {
    pub fn new() -> Option<Self> {
        const SOURCE: &str = include_str!("companion.metal");
        // SAFETY: source is static UTF-8. hp_create returns a retained object or null.
        NonNull::new(unsafe { hp_create(SOURCE.as_ptr(), SOURCE.len()) }).map(|renderer| Self {
            renderer,
            layout: Vec::new(),
            indices: Vec::new(),
        })
    }
    // Poses change positions every tick, but rarely change connectivity.
    // Compare the entire ordered grid layout (a single triangle is 3 × 1).
    // Matching vertex counts alone would miss a change of silhouette.
    fn update_indices(&mut self, layout: &[(u32, u32)]) -> bool {
        if self.layout == layout {
            return false;
        }
        self.indices.clear();
        let mut base = 0;
        for &(cols, rows) in layout {
            if rows == 1 {
                self.indices.extend([base, base + 1, base + 2]);
            } else {
                for y in 1..rows {
                    for x in 1..cols {
                        let d = base + y * cols + x;
                        let b = d - cols;
                        self.indices.extend([b - 1, b, d - 1, d, d - 1, b]);
                    }
                }
            }
            base += cols * rows;
        }
        self.layout.clear();
        self.layout.extend_from_slice(layout);
        true
    }
    pub fn draw(
        &mut self,
        side: usize,
        scene: &[[f32; 4]; 9],
        vertices: &[Vertex],
        layout: &[(u32, u32)],
        pixels: Option<&mut [u8]>,
        stream: bool,
    ) -> Result<Option<Surface>, ()> {
        const {
            assert!(size_of::<Vertex>() == 24);
        }
        let mut frame = std::ptr::null_mut();
        let (out, surface) = match pixels {
            Some(buf) => {
                assert_eq!(buf.len(), side * side * 4);
                (buf.as_mut_ptr(), std::ptr::null_mut())
            }
            None => (std::ptr::null_mut(), &raw mut frame),
        };
        let upload = self.update_indices(layout);
        let indices = &self.indices;
        debug_assert!(indices.iter().all(|&i| (i as usize) < vertices.len()));
        // SAFETY: repr(C) packed float triplets match the shader. The encoder copies
        // all inputs before returning. It writes either side² BGRA pixels
        // to the sized slice or a retained CVPixelBuffer to the out pointer.
        let ok = unsafe {
            hp_draw(
                self.renderer.as_ptr(),
                side,
                scene.as_ptr(),
                size_of_val(scene),
                vertices.as_ptr(),
                size_of_val(vertices),
                if upload {
                    indices.as_ptr()
                } else {
                    std::ptr::null()
                },
                indices.len(),
                out,
                surface,
                stream,
            )
        };
        if !ok {
            // A retry must upload even if the failed command never got that far.
            self.layout.clear();
            self.indices.clear();
            return Err(());
        }
        if surface.is_null() {
            return Ok(None);
        }
        let frame = NonNull::new(frame).ok_or(())?;
        // SAFETY: hp_draw transfers one +1 reference to this caller.
        Ok(Some(unsafe { CFRetained::from_raw(frame) }))
    }
}
impl Drop for Metal {
    fn drop(&mut self) {
        // SAFETY: this sole owner balances the retain from hp_create.
        unsafe { hp_destroy(self.renderer.as_ptr()) }
    }
}
