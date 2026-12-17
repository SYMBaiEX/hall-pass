//! A window-local, pipelined Metal render pass. No borrowed pointer escapes hp_draw.
use super::render::Vertex;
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
        stream: bool,
    ) -> bool;
}
pub(super) struct Metal(NonNull<c_void>);
impl Metal {
    pub fn new() -> Option<Self> {
        const SOURCE: &str = include_str!("companion.metal");
        // SAFETY: source is static UTF-8. hp_create returns a retained object or null.
        NonNull::new(unsafe { hp_create(SOURCE.as_ptr(), SOURCE.len()) }).map(Self)
    }
    pub fn draw(
        &mut self,
        side: usize,
        scene: &[[f32; 4]; 9],
        vertices: &[Vertex],
        indices: &[u32],
        pixels: &mut [u8],
        stream: bool,
    ) -> bool {
        const {
            assert!(size_of::<Vertex>() == 24);
        }
        assert_eq!(pixels.len(), side * side * 4);
        debug_assert!(indices.iter().all(|&i| (i as usize) < vertices.len()));
        // SAFETY: repr(C) packed float triplets match the shader. The encoder copies
        // all inputs before returning and writes exactly side*side BGRA pixels.
        unsafe {
            hp_draw(
                self.0.as_ptr(),
                side,
                scene.as_ptr(),
                size_of_val(scene),
                vertices.as_ptr(),
                size_of_val(vertices),
                indices.as_ptr(),
                indices.len(),
                pixels.as_mut_ptr(),
                stream,
            )
        }
    }
}
impl Drop for Metal {
    fn drop(&mut self) {
        // SAFETY: this sole owner balances the retain from hp_create.
        unsafe { hp_destroy(self.0.as_ptr()) }
    }
}
