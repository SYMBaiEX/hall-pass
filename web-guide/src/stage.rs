use std::cell::RefCell;

// The desktop crate owns formatting and test-only submodules of this shared renderer.
#[allow(dead_code)]
#[path = "../../src/ui/wisp/crew.rs"]
mod crew;
#[rustfmt::skip]
#[allow(dead_code)]
#[path = "../../src/ui/wisp/render.rs"]
mod render;
mod packed;
#[allow(dead_code)]
#[path = "../../src/ui/wisp/rig.rs"]
mod rig;
#[path = "../../src/ui/wisp/speech.rs"]
mod speech;
mod speech_abi;
mod topology;
#[path = "../../src/ui/wisp/voice.rs"]
mod voice;
use crew::{Character, Crew};
use rig::{Emotion, Rig, V};

#[derive(Default)]
struct Stage {
    packed: bool,
    packed_topology: packed::PackedTopology,
    webgl: bool,
    rig: Rig,
    speech: speech_abi::Utterance,
    renderer: render::Renderer,
    pixels: Vec<u8>,
    topology: topology::Topology,
    buffers: [usize; 7],
}
thread_local! {
    static STAGE: RefCell<Stage> = RefCell::default();
}

#[unsafe(no_mangle)]
pub extern "C" fn set_webgl(enabled: bool) {
    STAGE.with_borrow_mut(|stage| stage.webgl = enabled);
}

#[unsafe(no_mangle)]
pub extern "C" fn set_packed(enabled: bool) {
    STAGE.with_borrow_mut(|stage| stage.packed = enabled);
}

// Both accelerators return a seven-word descriptor valid until the next draw.
// Packed is Wisp-only. For the rest of the crew, set_webgl selects the original
// WebGL descriptor or straight RGBA software pixels.
#[unsafe(no_mangle)]
pub extern "C" fn draw(
    id: usize,
    side: usize,
    dt: f32,
    cue: u32,
    age: f32,
    gaze_x: f32,
    gaze_y: f32,
    vx: f32,
    vy: f32,
    held: bool,
    tint: u32,
) -> *const u8 {
    STAGE.with_borrow_mut(|stage| {
        let actor = Character::ALL[id];
        let packed = stage.packed && actor == Character::Wisp;
        stage.renderer.web.packed = packed;
        stage.renderer.web.enabled = packed || stage.webgl;
        if stage.renderer.crew.selected != actor {
            stage.renderer.crew = Crew::default().pick(actor);
            stage.rig = Rig::default();
            stage.rig.simulate_cape = actor == Character::Wisp;
        }
        // Zero is the original material. Offset by one to support pure black.
        stage.renderer.crew = stage.renderer.crew.dyed(tint.checked_sub(1));
        let emotion = match cue {
            1 if age < 1.5 => Emotion::Curious,
            0 if age < 1.5 => Emotion::Greeting,
            3 if age < 1.9 => Emotion::Celebrating,
            6 if age < 0.3 => Emotion::Curious,
            7 if age < 1.5 => Emotion::Thinking,
            8 if age < 1.5 => Emotion::Listening,
            9 if age < 1.5 => Emotion::Encouraging,
            _ => Emotion::Idle,
        };
        stage.rig.cue = (emotion, age);
        stage.rig.articulation = stage.speech.articulation(id);
        let fold = cue == 6 && (0.3..1.65).contains(&age) && !held;
        stage
            .rig
            .advance(dt, V(vx, vy, 0.), V(gaze_x, gaze_y, 0.), held, fold);
        // The worker has copied the last frame to its canvas. Release it before
        // draw allocates the next frame so the allocator can reuse the same
        // range and the worker can keep its ImageData view for steady poses.
        stage.pixels = Vec::new();
        stage.pixels = stage.renderer.draw(&stage.rig, side, 0xb8cff1);
        if packed {
            stage.buffers = stage.packed_topology.buffers(&mut stage.renderer.web);
            return stage.buffers.as_ptr().cast();
        }
        if stage.renderer.web.enabled {
            stage.buffers = stage.topology.buffers(
                stage.renderer.vertices(),
                &stage.renderer.web.layout,
                &stage.renderer.web.scene,
            );
            return stage.buffers.as_ptr().cast();
        }
        for pixel in stage.pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        stage.pixels.as_ptr()
    })
}
