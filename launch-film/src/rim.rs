use super::*;
use fframes::ShaderUniformValue;

static RIM: LazyLock<Shader> = LazyLock::new(|| {
    Shader::sksl(concat!(
        include_str!("optics.sksl"),
        include_str!("rim.sksl")
    ))
});

pub(super) fn lit_wisp(
    t: f32,
    x: f32,
    y: f32,
    size: f32,
    angle: f32,
    (cx, cy, radius): (f32, f32, f32),
) -> Svgr<'static> {
    // The actor rig steps at 30 Hz. Keep its silhouette and light on the same frame.
    let index = (t * 30.).round() as usize;
    let frame = Frame::new(index, index, 30);
    let portrait = cast::portrait(0, index as i32, 960);
    let (sin, cos) = angle.to_radians().sin_cos();
    let layer = RIM.draw(
        &frame,
        ShaderUniforms::new()
            .float("side", portrait.width as f32)
            .float3("ring", x - cx, y - cy, radius)
            .float2("spin", cos, sin)
            .set("actor", ShaderUniformValue::Image(portrait)),
    );
    svgr!(<g transform={pose(x,y,1.,angle)}>
        <image href={layer.href()} x={-size/2.} y={-size/2.} width={size} height={size}/>
    </g>)
}
