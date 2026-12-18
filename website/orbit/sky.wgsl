// Orbital camera and film lighting from planet.frag and earthrise.sksl.
// The two fragment pipelines use separate layouts. Only the active scene
// needs texture bindings. Binding 4 is either daytime Earth or the Moon.
struct Camera {
    resolution: vec2f,
    look: vec2f,
    seconds: f32,
    travel: f32,
    compact: f32,
    windowed: f32,
}

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var grain: texture_2d<f32>;
@group(0) @binding(2) var repeatNoise: sampler;
@group(0) @binding(3) var globe: sampler;
@group(0) @binding(4) var plate: texture_2d<f32>;
@group(0) @binding(5) var lights: texture_2d<f32>;
@group(0) @binding(6) var clouds: texture_2d<f32>;

struct Screen {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
}

@vertex
fn screen(@builtin(vertex_index) id: u32) -> Screen {
    let uv = vec2f(select(0., 2., id == 1u), select(0., 2., id == 2u));
    return Screen(vec4f(uv * 2. - 1., 0., 1.), vec2f(uv.x, 1. - uv.y));
}

// A bilinear sample centered on four pixels of the preceding mip.
@fragment
fn downsample(input: Screen) -> @location(0) vec4f {
    return textureSampleLevel(plate, globe, input.uv, 0.);
}

fn noise(uv: vec2f) -> f32 {
    return textureSampleLevel(grain, repeatNoise, uv / 256., 0.).r;
}

fn stars(p: vec2f, threshold: f32) -> f32 {
    let seed = textureSampleLevel(grain, repeatNoise, (floor(p) + .5) / 256., 0.).rgb;
    if (seed.r <= threshold) { return 0.; }
    let d = fract(p) - .12 - seed.gb * .76;
    return smoothstep(threshold, 1., seed.r) * exp(-dot(d,d)*320.) *
        (.81 + .19 * sin(50. * seed.b + camera.seconds));
}

fn space(point: vec2f) -> vec3f {
    let p = point + (vec2f(camera.seconds * .0015, 0.) + camera.look * .008);
    var density = 0.;
    var weight = .5;
    var q = p * vec2f(6., 9.);
    for (var i = 0; i < 5; i++) {
        density += weight * noise(q);
        q = mat2x2f(1.7, 1.3, -1.3, 1.7) * q;
        weight *= .58;
    }
    let band = p.y - .50 * p.x + .10 * density;
    let dust = exp(-6. * band*band) * density*density;
    var sky = vec3f(.003, .008, .022) + dust * vec3f(.063, .114, .182);
    let points = stars(p * 118., .87) * .50 + stars(p * 63., .94) * .89;
    if (points > 0.) {
        sky += points * mix(vec3f(.8, .86, 1.), vec3f(1., .91, .82), noise(p*178.)) * (.72 + dust);
    }
    return mix(vec3f(dot(sky, vec3f(.213,.715,.072))), sky, .18);
}

// Compute camera gradients before branching on the limb. The source map
// projection is the same for all taps, including shifted cloud shadows.
fn terrain(geo: vec2f, dx: vec2f, dy: vec2f, n: vec3f, sun: vec3f, flight: f32) -> vec3f {
    let tile = camera.windowed > 0.;
    let window = select(vec2f(1.), vec2f(.44, .36), tile);
    let origin = select(vec2f(0.), vec2f(.29, .08), tile);
    let uv = (geo - origin) / window;
    let gx = dx / window;
    let gy = dy / window;
    let ground = textureSampleGrad(plate, globe, uv, gx, gy).rgb;
    let weather = uv + vec2f(.96*flight-.8*n.x, -1.4*n.z) / (vec2f(3072.,1536.)*window);
    let cloud = textureSampleGrad(clouds, globe, weather, gx, gy).r;
    let shade = textureSampleGrad(clouds, globe, weather + vec2f(2.9,-1.4)/(vec2f(3072.,1536.)*window), gx, gy).r;
    let vapor = saturate(1.03*cloud+.54*(cloud-shade));
    let facing = dot(n,sun);
    let day = smoothstep(-.078,.136,facing);
    let ocean = smoothstep(.006,.048,ground.b-ground.r);
    let water = vec3f(.009,.185,.407)+vec3f(.062,.30,.38)*ground.b;
    let reflectedSky = ocean*pow(1.-n.z,1.55)*smoothstep(-.25,.24,facing);
    let albedo = mix(ground*vec3f(1.08,1.04,.93),water,ocean);
    let glint = pow(max(0.,dot(n,normalize(sun+vec3f(0.,0.,1.)))),92.);
    var surface = albedo*(1.-.64*shade)+vec3f(.89,.80,.66)*glint*ocean;
    surface = mix(surface,vec3f(.95,.973,1.),vapor);
    let exposure = 1.29*sqrt(max(.01,facing))+.14;
    let sunset = exp(-abs(facing)*7.5);
    surface *= exposure*mix(vec3f(1.),vec3f(1.46,.82,.53),sunset);

    var night = vec3f(0.);
    if (day < 1.) {
        // The detailed night tile stores red and blue in its R and G channels.
        let extent = select(vec2f(1.), vec2f(.352,.28), tile);
        let city = (geo - select(vec2f(0.), vec2f(.29,.16), tile)) / extent;
        let cx = dx / extent;
        let cy = dy / extent;
        let light = textureSampleGrad(lights, globe, city, cx, cy);
        let a = vec2f(1.7,.7) / (vec2f(4096.,2048.)*extent);
        let b = vec2f(.7,-1.7) / (vec2f(4096.,2048.)*extent);
        let halo = .25*(textureSampleGrad(lights, globe, city+a, cx, cy).r +
                        textureSampleGrad(lights, globe, city-a, cx, cy).r +
                        textureSampleGrad(lights, globe, city+b, cx, cy).r +
                        textureSampleGrad(lights, globe, city-b, cx, cy).r);
        let power = max(0.,light.r-.72*select(light.b,light.g,tile)-.024)+.82*max(0.,halo-.082);
        let cities = (vec3f(2.38,1.33,.46)+power*vec3f(.44,.85,1.1))*power;
        night = vec3f(.008,.018,.045)+ground*vec3f(.08,.13,.21);
        night += cities*(1.-.61*cloud)+vapor*vec3f(.13,.19,.3);
    }
    let haze = vec3f(.072,.35,.73)*(.092+.908*day)*pow(1.-n.z,2.6);
    let globeColor = mix(night,surface,day)+vec3f(.042,.33,.55)*reflectedSky*(1.-vapor);
    return haze+globeColor*smoothstep(.012,.16,n.z);
}

@fragment
fn earth(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let coord = vec2f(pixel.x, camera.resolution.y - pixel.y);
    let uv = coord / camera.resolution;
    let anchor = mix(vec2f(.55,.40),vec2f(.50,.35),camera.compact);
    let film = (uv-anchor)*vec2f(1.,-1.)*camera.resolution/(camera.resolution.x/1920.)+vec2f(960.,0.);
    let p = film + (camera.look*vec2f(-9.,6.)+camera.travel*vec2f(38.,140.));
    let flight = 1.8 + 2.1*sin(camera.seconds*.075) + camera.travel*1.1;
    let v = (p-vec2f(960.,1470.))*vec2f(1.,-1.)/1470.;
    let edge = (length(v)-1.)*1470.;
    let bearing = .585-.015*flight;
    let ray = vec2f(sin(bearing),cos(bearing));
    let delta = (v-ray*1.003)*1470.;
    let distanceToSun = length(delta);

    var sky = vec3f(0.);
    if (edge >= -1.) {
        sky = space((uv-.5)*vec2f(camera.resolution.x/camera.resolution.y,1.));
    }
    let n = normalize(vec3f(v,sqrt(max(0.,1.-dot(v,v)))));
    let pitch = .302+.009*flight;
    let geo = vec2f(.523-.0031*flight+.159155*atan2(n.x,sin(pitch)*n.y+cos(pitch)*n.z),
                    .5-.31831*asin(clamp(cos(pitch)*n.y-sin(pitch)*n.z,-1.,1.)));
    let dx = dpdx(geo);
    let dy = dpdy(geo);
    if (edge < 1.) {
        let sun = normalize(vec3f(ray.x,ray.y*.53,-.61));
        sky = mix(terrain(geo,dx,dy,n,sun,flight),sky,smoothstep(-.78,.78,edge));
    }
    let proximity = exp(-distanceToSun*.0015);
    let lit = .15+.85*smoothstep(-.67,.40,v.x);
    let h = abs(edge);
    let density = exp(-h*.061)+.27*exp(-h*.016);
    sky += vec3f(.105,.465,1.)*density*(.64*lit+.44*proximity);
    sky += vec3f(.70,.9,1.)*exp(-h*.28)*(.18*lit+1.11*proximity);
    sky += vec3f(1.,.62,.32)*(.46*exp(-distanceToSun*.009)+1.05*exp(-distanceToSun*.037));
    sky += vec3f(1.,.91,.83)*3.1*exp(-distanceToSun*.118);
    sky += vec3f(.85,.58,.3)*.67*exp(-abs(dot(delta,ray))*.62-distanceToSun*.014);
    let y = uv.y;
    let fade = min(1., (1.-y)/.16)
        - saturate((.22-y)/.05)/15.
        - saturate((.17-y)/.08)*8./15.
        - saturate((.09-y)/.06)*5./15.
        - saturate((.03-y)/.03)/15.;
    let shot = saturate(sky/(1.+.12*sky) + (noise(coord)-.5)*.017);
    return vec4f(mix(vec3f(10./255.),shot,fade),1.);
}

@fragment
fn moon(@builtin(position) pixel: vec4f) -> @location(0) vec4f {
    let uv = vec2f(pixel.x, camera.resolution.y - pixel.y) / camera.resolution;
    let aspect = camera.resolution.x / camera.resolution.y;
    let crop = min(vec2f(1.),vec2f(aspect*9./16.,16./(9.*aspect)));
    let film = (uv-vec2f(.5,0.))*crop*vec2f(1920.,1080.);
    let scroll = clamp(camera.travel,-.5,.5);
    let zoom = 1.15+.026*scroll+.007*sin(camera.seconds*.17);
    let rise = 13.*scroll+4.*camera.look.y+4.*sin(camera.seconds*.27);
    let q = vec2f(film.x,film.y-250.-rise)/zoom+vec2f(0.,2390.);
    let edge = length(q)-2390.;
    var source = q;
    if (edge < 118.) {
        let roll = .008*sin(camera.seconds*.34)+.0035*camera.look.x+.006*scroll;
        let yaw = .098*sin(camera.seconds*.154)+.015*camera.look.x+.034*scroll;
        let z = sqrt(max(0.,2390.*2390.-dot(q,q)));
        let angle = -roll*(1.-smoothstep(4.,118.,edge));
        source = mat2x2f(cos(angle), sin(angle), -sin(angle), cos(angle)) * q;
        let tilt = -yaw*z/1080.;
        source.x = cos(tilt)*source.x - sin(tilt)*z;
    }
    let st = (vec2f(960.,3220.)+source*vec2f(1.,-1.))/vec2f(1920.,1080.);
    var shot = textureSample(plate,globe,st).rgb;
    if (edge > 4.) {
        let sky = (uv-.5)*vec2f(aspect,1.)+.014*camera.look+vec2f(.002*camera.seconds,.14*scroll);
        shot += vec3f(.85,.88,1.)*stars(sky*63.,.94)*.68*smoothstep(4.,32.,edge);
    }
    let beam = abs(q.x-65.-365.*sin(camera.seconds*.18)-80.*scroll);
    let glint = exp(-abs(edge)*.32-beam*.012);
    shot *= 1.+vec3f(.16,.12,.095)*exp(-beam*.005)*smoothstep(0.,18.,-edge);
    return vec4f(shot+vec3f(.46,.35,.31)*glint,1.);
}
