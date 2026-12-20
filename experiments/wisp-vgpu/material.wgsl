// Positions are tightly packed Rust [f32; 3]. A storage array of vec3f
// would stride 16 bytes and require a CPU repack of every pose.
@group(0) @binding(4) var<storage, read> xyz: array<f32>;
@group(0) @binding(5) var<storage, read> embroidery: array<f32>;

fn point(i: u32) -> vec3f {
    let k = i * 3u;
    return vec3f(xyz[k], xyz[k+1u], xyz[k+2u]);
}

// Match the finite differences, grid-edge occlusion and four Wisp
// materials in Renderer::mesh and light() in src/ui/wisp/render.rs.
// Shade vertices before interpolation, exactly as in the WebGL path.
fn illuminate(i: u32, p: vec3f, info: vec4u) -> vec3f {
    let mat = info.z & 255u;
    if (mat == 0u) {
        let k = info.w * 3u;
        return vec3f(embroidery[k], embroidery[k+1u], embroidery[k+2u]);
    }
    let cols = info.w & 255u;
    let rows = info.w >> 8u;
    let x = info.x;
    let y = info.y;
    var l = p;
    var r = p;
    var up = p;
    var down = p;
    if (x > 0u) { l = point(i - 1u); }
    if (x+1u < cols) { r = point(i + 1u); }
    if (y > 0u) { up = point(i - cols); }
    if (y+1u < rows) { down = point(i + cols); }
    let normal = cross(r - l, down - up);
    let n = normal * (select(1., -1., normal.z < 0.) / max(length(normal), 1e-6));
    let ink = shade(mat, n, x, y, cols, rows);
    if (params.quality > 0.) {
        return mix(ink, studioSurface(mat, n, ink), params.quality);
    }
    return ink;
}

fn shade(mat: u32, n: vec3f, x: u32, y: u32, cols: u32, rows: u32) -> vec3f {
    let key = max(dot(n, vec3f(-.56,-.71,.43)), 0.);
    let warm = max(dot(n, vec3f(.91,-.32,-.23)), 0.);
    let rim = max(1. - n.z, 0.);
    let shine = pow(max(dot(n, vec3f(-.41,-.46,.787)), 0.), 30.);
    let bounce = max(n.y, 0.);
    if (mat == 1u) {
        let ink = vec3f(128,122,152) + vec3f(102,106,94)*key + vec3f(104,79,57)*warm
            + vec3f(101,76,53)*bounce + ivory*(rim*rim*.26 + shine*.23);
        return ink * select(1., .69 + .31*saturate(f32(y)*2.4/f32(rows)), cols==89u);
    }
    if (mat == 2u) {
        var ink = params.primary.rgb*(.33+.71*key) + vec3f(3,0,2) + vec3f(72,42,34)*warm
            + vec3f(63,74,102)*(rim*rim) + vec3f(18,19,27)*shine + vec3f(22,10,5)*bounce
            + params.accent.rgb*(.045*(1.-n.z));
        if (cols == 65u) {
            if (y+1u == rows || x == 0u || x+1u == cols) {
                ink = mix(ink, params.accent.rgb, .19);
            }
            ink *= .66 + .34*saturate(f32(y)*3./f32(rows));
        }
        return ink;
    }
    if (mat == 3u) {
        return vec3f(111,59,19) + vec3f(141,128,70)*key + vec3f(255,184,76)*(warm*.8+.45*rim)
            + ivory*(shine + .47*pow(max(cos(n.y*5.),0.),5.));
    }
    return vec3f(31,34,55) + vec3f(54,53,61)*key + vec3f(63,42,36)*warm + ivory*(shine*.12);
}
