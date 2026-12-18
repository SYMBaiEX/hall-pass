// The same mesh and eight scene vectors used by orbit/guide-gl.js.
// Wisp's local origin is the center of the upper-left pixel. Every pass
// stays in that space, including texture coordinates and the final resolve.
struct Params {
    scene: array<vec4f, 8>,
    pairs: array<vec4f, 8>,
    rays: array<vec4f, 8>,
    side: f32,
    quality: f32,
    primary: vec4f,
    accent: vec4f,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var surface: texture_2d<f32>;
@group(0) @binding(2) var heights: texture_depth_2d;
@group(0) @binding(3) var lighting: texture_2d<f32>;

struct Varyings {
    @builtin(position) clip: vec4f,
    @location(0) ink: vec3f,
    @location(1) grid: vec2f,
    @location(2) @interpolate(flat) tag: vec2u,
}

struct Layer {
    @location(0) color: vec4f,
    @builtin(frag_depth) depth: f32,
}

const ivory = vec3f(255, 249, 240);

fn sq(x: f32) -> f32 {
    return x * x;
}

fn quantize(rgb: vec3f) -> vec3f {
    return floor(clamp(rgb, vec3f(0), vec3f(255))) / 255.;
}

fn band(x: f32, center: f32, width: f32) -> f32 {
    return saturate(1. - sq((x - center) / width));
}

@vertex
fn vertex(@builtin(vertex_index) i: u32, @location(0) packed: vec4u) -> Varyings {
    let position = point(i);
    let color = illuminate(i, position, packed);
    let info = vec4u(packed.xy, packed.z & 255u, packed.z >> 8u);
    // Flipping clip Y also reverses winding. Mesh frontFace must be 'cw'.
    let p = (position.xy + .5) * 2. / params.side - 1.;
    let z = .5 + position.z / (2. * params.side);
    return Varyings(vec4f(p.x, -p.y, z, 1.), color, vec2f(info.xy), info.zw);
}

@vertex
fn screen(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(select(-1., 3., i == 1u), select(-1., 3., i == 2u), 0., 1.);
}

@fragment
fn mesh(v: Varyings, @builtin(front_facing) front: bool) -> @location(0) vec4f {
    let footprint = fwidth(v.grid);
    if (v.tag.y != 0u && !front) { discard; }
    var ink = v.ink;
    if (v.tag.x == 2u) {
        var uv = fract(v.grid);
        if (uv.x + uv.y > 1.) { uv = 1. - uv; }
        let weave = (u32(uv.x * 26.) * 0x9e3779b9u) ^ (u32(uv.y * 36.) * 0x315eb397u);
        // Attenuate fibers once a sample spans multiple threads.
        let texture = .84 + f32(weave >> 24u) * .00121;
        let amount = .10 + .40 * smoothstep(160., 445., params.side) *
            (1. - smoothstep(.14, .94, max(footprint.x, footprint.y)));
        ink *= mix(texture, 1. + (texture - .994)*amount, params.quality);
    }
    return vec4f(quantize(ink), 1.);
}

fn expression(n: vec3f) -> vec3f {
    let gaze = params.scene[6].xyz;
    let a = dot(n, params.scene[2].xyz);
    let d = dot(n, params.scene[3].xyz);
    let f = dot(n, params.scene[4].xyz);
    let b = d * cos(.26 * gaze.y) - f * sin(.26 * gaze.y);
    var ink = vec3f(158, 151, 170)
        + vec3f(61, 65, 63) * saturate(dot(n, vec3f(-.58, -.5, .64)))
        + vec3f(89, 59, 37) * saturate(dot(n, vec3f(.95, -.2, .25)))
        + vec3f(53, 54, 70) * sq(1. - n.z) + vec3f(28, 19, 10) * saturate(n.y)
        + vec3f(92, 114, 132) * pow(max(0., dot(n, vec3f(-.57, -.49, .659))), 96.);
    ink *= 1. - saturate((d - .29) * 1.55) * (1. - params.scene[5].w) * .35;
    if (f <= .22) { return ink; }

    let joy = params.scene[6].w;
    let dx = abs(a) - .397;
    let dy = b + .025 + .022 * joy;
    let blush = saturate(1. - sq((dx - .098) * 3.1) - sq((dy - .269) * 5.5));
    ink = mix(ink, vec3f(255, 142, 96), blush * blush * (.66 + .29 * joy));
    let q = vec2f(dx, dy);
    if (distance(q, vec2f(.087, .251)) < .0205 || distance(q, vec2f(.17, .278)) < .0205 ||
        distance(q, vec2f(.211, .236)) < .0205) { ink = ivory; }

    let held = params.scene[4].w;
    let openness = (1. - params.scene[3].w) * (1. - .36 * joy);
    let jaw = params.scene[7].x;
    let pinch = params.scene[7].y;
    let attention = params.scene[7].z;
    let width = .102 + .05 * joy - .035 * pinch - .025 * held;
    let u = clamp(a / width, -1., 1.);
    let curve = sqrt(max(0., 1. - u * u));
    let top = .181 + (.03 + .012 * joy - .042 * pinch) * curve;
    let height = .022 + .078 * joy + .131 * jaw + .07 * held;
    let lower = top + curve * height;
    let smile = length(vec2f(a - width * u, b - clamp(b, top, lower)));
    let tongue = saturate((b - lower + height * (.42 - .82 * u * u)) * 72.);
    ink = mix(ink, mix(vec3f(53, 25, 36), vec3f(246, 112, 115), tongue), saturate((.025 - smile) * 65.));

    let arch = dy + .312 + .046 * attention - 2.8 * dx * dx;
    ink = mix(ink, vec3f(98, 62, 62), saturate(1. - abs(arch) * 42.) * saturate(1. - sq(dx * 9.6)) * .68);
    let x = dx / (.212 - .013 * held);
    let y = (dy - dx * (.036 - .13 * joy - .06 * held) - (.012 + .042 * joy) * (x * x - .5)) / (.231 + .035 * held);
    let eye = x * x + sq(y / max(openness, .07));
    ink = mix(ink, vec3f(113, 69, 55), clamp(1.72 - eye, 0., .72) * .45);
    if (eye > 1.) { return ink; }
    let white = vec3f(240, 218, 208) - vec3f(58, 73, 67) * (max(-y, 0.) * .65 + eye * .36);
    let px = x - sign(a) * gaze.x * .36 + .086;
    let py = y - gaze.y * .34 + .063;
    let iris = (px * px * 1.12 + py * py * .81) * (1. - .23 * held);
    let hx = px + .22 * sign(a);
    let hy = py + .27;
    var pupil = vec3f(25, 18, 25) + vec3f(109, 69, 41) * max(py, 0.) * saturate(iris * 2.)
        + ivory * (saturate(1. - (hx * hx + hy * hy) * 19.) * 1.8
                 + saturate(1. - (sq(hx - .46 * sign(a)) + sq(hy - .63)) * 62.) * .65);
    if (params.quality > 0.) {
        pupil += params.quality*irisLight(vec2f(px*sign(a), py), iris, gaze.xy);
    }
    return mix(vec3f(54, 31, 31), mix(white, pupil, saturate((.84 - iris) * 11.)),
               saturate((.9 - eye + y * .095) * 7.) * saturate(openness * 2.));
}

@fragment
fn pearl(@builtin(position) pos: vec4f) -> Layer {
    let sphere = params.scene[1];
    let uv = (pos.xy - .5 - sphere.xy) / sphere.w;
    let d = 1. - dot(uv, uv);
    if (d < 0.) { discard; }
    let z = sqrt(d);
    let depth = .5 + (sphere.z + sphere.w * z) / (2. * params.side);
    return Layer(vec4f(quantize(expression(vec3f(uv, z))), 1.), depth);
}

@fragment
fn visor(@builtin(position) pos: vec4f) -> Layer {
    let p = vec2i(pos.xy);
    let sphere = params.scene[0];
    let uv = (pos.xy - .5 - sphere.xy) / sphere.w;
    let d = 1. - dot(uv, uv);
    let old = textureLoad(heights, p, 0);
    let base = textureLoad(surface, p, 0);
    if (d < 0.) { return Layer(base, old); }
    let z = sqrt(d);
    let u = uv.x;
    let v = uv.y;
    let center = .5 + sphere.z / (2. * params.side);
    let offset = sphere.w * z / (2. * params.side);
    if (old > center + offset) { return Layer(base, old); }
    let rim = pow(1. - z, 3.);
    var ink = base.rgb * 255.;
    var alpha = base.a;
    if (old < center - offset) {
        ink = floor(vec3f(56, 68, 92) + vec3f(86, 98, 128) * (rim + .37 - .13 * v)
                    + vec3f(118, 91, 64) * max(u + v * .54, 0.));
        alpha = floor(min(252., 183. + 72. * rim)) / 255.;
    }
    let cool = vec3f(153, 209, 255);
    let amber = mix(vec3f(255, 187, 128), params.scene[5].xyz, .18);
    let orb = params.scene[5].w;
    let sky = max(0., -v * .68 - u * .43);
    let edge = band(z, .21, .083) * .53 + band(z, .364, .031) * .45 + rim * .55;
    let left = band(z, .61, .115) * band(u, -.648, .245) * max(0., -v);
    let right = band(z, .475, .076) * band(u, .551, .256) * max(0., -v);
    let flare = band(z, .47, .055) * band(u, .65, .1) * max(0., -v);
    ink = mix(ink, cool, rim * .43 + sky * .055) + cool * (left * 2.98 + sky * sky * .12) + ivory * (right * 1.47 + flare);
    ink += ivory * (edge * (.46 - v * .31) + orb * .04) + amber * ((.55 * band(z, .275, .22) + .13) * pow(max(0., u), 3.));
    ink += params.scene[5].xyz * (orb * band(z, .51, .38) * .28);
    ink += cool * (band(z, .505, .092) * band(u, -.59, .3) * max(-v, 0.) * (.46 + .25 * sin(49. * z + 4. * v)))
         + ivory * (band(z, .18, .039) * saturate(.46 - v)) + amber * (band(z, .49, .18) * saturate(u * .72 + v) * .39);
    if (params.quality > 0.) {
        ink = mix(ink, glassLight(vec3f(uv, z), ink), params.quality);
    }
    return Layer(vec4f(quantize(ink), alpha), center + offset);
}

@fragment
fn contact(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let p = vec2i(pos.xy);
    let code = round(255. * textureLoad(surface, p, 0).a);
    if (code == 0.) { return vec4f(0); }
    let z = textureLoad(heights, p, 0);
    var shade = 0.;
    for (var i = 0; i < 8; i++) {
        let pair = params.pairs[i];
        let dp = vec2i(pair.xy);
        let a = (textureLoad(heights, p + dp, 0) - z) * 2.;
        let b = (textureLoad(heights, p - dp, 0) - z) * 2.;
        let h = clamp(a * pair.z, -1., 1.) + clamp(b * pair.z, -1., 1.);
        shade += saturate(h) * saturate(1.25 - max(a, b) * 5.);
        let ray = params.rays[i];
        let diff = (textureLoad(heights, p + vec2i(ray.xy), 0) - z) * 2.;
        shade += .46 * saturate((diff * ray.z - .78) * 2.) * saturate(1.42 - diff * 4.);
    }
    let field = saturate(shade * .125) * 255.;
    // Wisp has no emissive mesh IDs. Reuse B for coverage in the same blur.
    return vec4f(floor(field) / 255., fract(field), 1., 0.);
}

fn row(p: vec2i, h: vec2i) -> vec4f {
    return textureLoad(lighting, p - h, 0) + 2. * textureLoad(lighting, p, 0) + textureLoad(lighting, p + h, 0);
}

@fragment
fn finish(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let p = vec2i(pos.xy);
    let base = textureLoad(surface, p, 0);
    if (base.a == 0.) { return vec4f(0); }
    let r = max(1, i32(round(params.side * .006)));
    let a = vec2i(r, 0);
    let b = vec2i(0, r);
    let field = (row(p - b, a) + 2. * row(p, a) + row(p + b, a)) / 16.;
    let shade = 8. * (field.r + field.g / 255.);
    let color = base.rgb * (1. - shade * vec3f(.061, .07, .079));
    let coverage = mix(1., clamp(.48 + .84*field.b, .72, 1.), params.quality);
    let alpha = select(base.a, 1., base.a >= 253. / 255.);
    return vec4f(color * alpha, alpha) * coverage;
}
