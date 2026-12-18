// A curved orbital horizon reflected in the glass, using a dielectric
// Fresnel term. The reflected ray moves with the head. Keep the center
// optically clear so Wisp's gaze and expressions stay easy to read.
fn glassLight(n: vec3f, base: vec3f) -> vec3f {
    let r = reflect(vec3f(0., 0., -1.), n);
    let axis = params.scene[4].xy;
    let h = r.y + .21*r.x + .16*sq(r.x) - .32 + .18*axis.x - .12*axis.y;
    let rim = 1. - n.z;
    let fresnel = .04 + .96*sq(sq(rim))*rim;
    let pane = smoothstep(.275, .5, rim);
    let horizon = exp2(-22.*abs(h));
    let water = mix(vec3f(8,14,34), vec3f(42,99,160), smoothstep(-.042, .06, h));
    let sky = water + vec3f(85,153,206)*horizon + ivory*sq(band(h, 0., .023));
    let key = r.x + r.y*.26 - .11*axis.x;
    let strip = sq(band(key, -.765, .115)) * smoothstep(.06, .46, -r.y);
    let fill = band(key, .567, .032) * smoothstep(.2, .7, -r.y);
    let sun = exp2(-34.*(sq(r.x-.69) + sq(h*1.7))) * smoothstep(-.1, .3, r.z);
    let glint = vec3f(207,234,255)*strip + ivory*fill + vec3f(255,186,112)*sun;
    return mix(base, sky, pane*(.25 + .35*fresnel)) + glint*(.025 + .535*pane);
}

// A soft secondary light below the key gives the velvet a directional
// sheen and the brass trim a dark reflection between highlights.
fn studioSurface(mat: u32, n: vec3f, ink: vec3f) -> vec3f {
    let grazing = sq(1. - n.z);
    let r = reflect(vec3f(0., 0., -1.), n);
    let bounce = max(0., dot(n, vec3f(-.77,.62,.14)));
    if (mat == 2u) {
        let nap = .28 * grazing * (.42 + .58*max(-n.x, 0.));
        return ink * vec3f(.91,.93,1.) + params.accent.rgb*nap + vec3f(5,13,25)*sq(bounce);
    }
    if (mat == 3u) {
        let key = sq(band(r.y + r.x*.27, -.46, .26));
        let dark = band(r.y + r.x*.27, -.12, .22);
        return ink*(.97-.35*dark) + ivory*key*.75 + vec3f(68,32,10)*bounce;
    }
    return ink + vec3f(19,34,54)*bounce + vec3f(15,8,2)*grazing;
}

fn irisLight(p: vec2f, radius: f32, gaze: vec2f) -> vec3f {
    let ring = band(radius, .48, .32) * smoothstep(-.25, .68, p.y);
    let catchlight = sq(band(length(p + vec2f(.31,.35) + .15*gaze), 0., .34));
    return vec3f(81,43,15)*ring + vec3f(49,66,91)*catchlight + vec3f(4,6,12)*saturate(-p.y);
}
