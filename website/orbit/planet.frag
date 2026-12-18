#version 300 es
precision highp float;
out vec4 frag;
uniform vec2 resolution;
uniform vec2 look;
uniform float seconds;
uniform float travel;
uniform float compact;
// Optional framing for the three editorial stills (center, radius, sun angle).
uniform vec4 framing;
uniform float received;
uniform int scene;
uniform bool earthWindow;
uniform sampler2D albedo, lights, clouds, lunar, elevation, lunarPlate, noiseMap;

const float PI = 3.14159265;
const vec3 ice = vec3(.28, .58, 1.);
const vec3 gold = vec3(1., .56, .21);

mat2 turn(float a) {
    return mat2(cos(a), sin(a), -sin(a), cos(a));
}

float noise(vec2 uv) { return textureLod(noiseMap, uv / 256., 0.).r; }

float stars(vec2 p, float threshold, float t) {
    vec2 tile = floor(p);
    vec3 seed = textureLod(noiseMap, (tile + .5) / 256., 0.).rgb;
    if (seed.r <= threshold) return 0.;
    vec2 d = fract(p) - .12 - seed.gb * .76;
    float b = smoothstep(threshold, 1., seed.r);
    return b * exp(-dot(d,d) * 320.) * (.81 + .19 * sin(50. * seed.b + t));
}

vec3 space(vec2 p, float t) {
    p += vec2(t * .0015, 0.) + look * .008;
    float density = 0., weight = .5;
    vec2 q = p * vec2(6., 9.);
    for (int i=0; i<5; ++i) {
        density += weight * noise(q);
        q = mat2(1.7, 1.3, -1.3, 1.7) * q;
        weight *= .58;
    }
    float band = p.y - .50 * p.x + .10 * density;
    float dust = exp(-6. * band*band) * density*density;
    vec3 sky = vec3(.003, .008, .022) + dust * vec3(.063, .114, .182);
    float points = stars(p * 118., .87, t) * .50 + stars(p * 63., .94, t) * .89;
    if (points > 0.) sky += points * mix(vec3(.8, .86, 1.), vec3(1., .91, .82), noise(p*178.)) * (.72 + dust);
    return sky;
}

// Rotate a sphere normal into geographic coordinates. Maps are equirectangular,
// north at the first scanline. Explicit LOD avoids a seam at the date line.
vec2 geography(vec3 n, float longitude, float latitude) {
    n.yz = turn(-latitude) * n.yz;
    return vec2(.5 + longitude + atan(n.x, n.z) / (2.*PI), .5 - asin(clamp(n.y,-1.,1.)) / PI);
}

vec3 moon(vec3 n, float lod) {
    n.xy = turn(.24) * n.xy;
    vec2 uv = geography(n, .018 * sin(seconds * .08) - .08 * travel + .15, .12);
    vec2 texel = 1. / vec2(textureSize(elevation,0));
    float h = textureLod(elevation, uv, lod).r;
    vec2 grad = h - vec2(textureLod(elevation, uv+vec2(texel.x,0),lod).r,
                         textureLod(elevation, uv+vec2(0,texel.y),lod).r);
    vec3 normal = normalize(n + vec3(grad.x, -grad.y, 0.) * 2.3);
    vec3 light = normalize(vec3(-.72, .69, .03 + received*.2));
    float sun = max(0.,dot(normal,light));
    vec3 rock = textureLod(lunar,uv,lod).rgb;
    vec3 color = rock * (vec3(.09,.13,.22) + vec3(1.07,1.05,1.03) * pow(sun,.65));
    return color + gold * received * pow(max(0.,-n.x), 5.) * .35;
}

vec3 earth(vec3 n, vec3 sun, float lod, float spin) {
    float incidence = dot(n, sun);
    float limb = 1. - n.z;
    float ray = pow(limb, 3.);
    float reflection = max(0., dot(n,normalize(sun+vec3(0,0,1))));
    n.xy = turn(.32) * n.xy;
    vec2 uv = geography(n, spin, .51);
    vec3 ground = textureLod(albedo,uv,lod).rgb;
    vec3 cities = textureLod(lights,uv,lod).rgb;
    // Ocean absorbs most incoming light, with a broad reflection near the sun.
    float sea = smoothstep(.01,.095,ground.b-ground.r);
    float shine = pow(reflection, 95.) * sea;
    vec3 surface = mix(ground * vec3(.89,.83,.78),vec3(.025,.13,.235),sea);
    vec2 weather = uv + vec2(seconds*.00028,.0);
    float vapor = textureLod(clouds,weather,lod).r;
    float shade = textureLod(clouds,weather + vec2(-.0012,-.0014),lod).r;
    float height = clamp(.9*vapor + .6*(vapor-shade), 0., 1.);
    vec3 day = surface * (1.-shade*.52) + vec3(.98,.87,.65) * shine*.75;
    day = mix(day, vec3(.98,.985,1.),height);
    day *= vec3(1.23,1.22,1.18)*sqrt(max(.0,incidence));
    // Keep faint detail on the shadow side. Suppress blue water and moonlit
    // ground in the night composite, leaving light from cities.
    float energy = max(0.,cities.r - cities.b*.72 - .035);
    energy += .45 * max(0.,textureLod(lights,uv,lod+2.).r-.086);
    vec3 night = vec3(.012,.026,.061) + ground * vec3(.07,.11,.17);
    night += height * vec3(.14,.19,.26) * (.45+limb);
    night += (vec3(1.97,1.07,.38) + vec3(.8,1.,1.2)*energy) *
             energy * (1. - .68*vapor) * (1.-smoothstep(-.24,.09,incidence));
    vec3 planet = mix(night,day,smoothstep(0.,.17,incidence));
    float light = smoothstep(-.25,.4,incidence);
    planet += vec3(.025,.126,.26) * light * (limb+.27);
    planet += vec3(.16,.44,.98) * ray * (.24 + .66*light);
    return planet;
}

// Keep the film's pixel offsets in geographic coordinates. The wide
// camera gets a denser crop of those same sources (scripts/earth-textures.cjs).
// Implicit derivatives select the mip for the curved, moving surface.
vec2 mapUV(vec2 uv) {
    return earthWindow ? (uv - vec2(.29, .08)) / vec2(.44, .36) : uv;
}
vec4 dayAt(vec2 uv)   { return texture(albedo, mapUV(uv / vec2(4096.,2048.))); }
vec4 nightAt(vec2 uv) {
    if (!earthWindow) return texture(lights, uv / vec2(4096.,2048.));
    // Only the red and blue channels drive the film's city lights and bloom.
    // The RG8 tile excludes daylight where the night contribution is zero.
    vec2 tile = (uv / vec2(4096.,2048.) - vec2(.29,.16)) / vec2(.352,.28);
    return texture(lights, tile).rrgg;
}
vec4 cloudAt(vec2 uv) { return texture(clouds, mapUV(uv / vec2(3072.,1536.))); }
vec3 earthrise(vec2 p, vec3 sky, float flight, float lineY);

vec3 flyover(vec2 uv, vec2 skyPoint) {
    // Reframe the film's opening shot above the companion picker. Anchor the
    // arc by width so the globe stays round at any viewport aspect ratio.
    vec2 anchor = mix(vec2(.55, .40), vec2(.50, .35), compact);
    vec2 p = (uv - anchor) * vec2(1., -1.) * resolution;
    float scale = resolution.x / 1920.;
    p = p / scale + vec2(960., 0.);
    p += look * vec2(-9., 6.) + travel * vec2(38., 140.);
    // An unbounded film clock would eventually carry the sun and Europe
    // out of frame. Coast over the Mediterranean instead.
    float flight = 1.8 + 2.1 * sin(seconds * .075) + travel * 1.1;
    // The shared film shader mixes in the sky only within .78 of the limb
    // or above it. Skip the star and dust samples behind opaque ground.
    vec2 d = p - vec2(960., 1470.);
    vec3 sky = vec3(0.);
    if (dot(d,d) >= 1469.*1469.) sky = space(skyPoint, seconds);
    float luma = dot(sky, vec3(.213, .715, .072));
    return earthrise(p, mix(vec3(luma), sky, .18), flight, 0.);
}

// Reproject the film's LROC surface and ray-cast LOLA shadows onto the
// original lunar sphere. All camera offsets below use 1920 x 1080 film pixels.
vec3 descent(vec2 uv, vec2 screen) {
    const float radius = 2390.;
    vec2 crop = min(vec2(1.), vec2(screen.x * 9./16., 16./(9.*screen.x)));
    vec2 film = (uv - vec2(.5,0.)) * crop * vec2(1920.,1080.);
    // Anchor the summit 250px above the bottom as in the still. Overscan
    // keeps even the outermost crater samples inside the source texture.
    float scroll = clamp(travel, -.5, .5);
    float zoom = 1.15 + .026 * scroll + .007 * sin(seconds * .17);
    float rise = 13. * scroll + 4. * look.y + 4. * sin(seconds * .27);
    vec2 q = vec2(film.x, film.y - 250. - rise) / zoom;
    q.y += radius;
    float edge = length(q) - radius;
    vec2 source = q;
    if (edge < 118.) {
        // Roll carries the ridgeline along its arc. Yaw advances nearby
        // craters faster, tapering to zero at the far silhouette.
        float roll = .008 * sin(seconds * .34) + .0035 * look.x + .006 * scroll;
        float yaw = .098 * sin(seconds * .154) + .015 * look.x + .034 * scroll;
        float z = sqrt(max(0., radius * radius - dot(q,q)));
        source = turn(-roll * (1. - smoothstep(4.,118.,edge))) * q;
        source.x = (turn(-yaw * z / 1080.) * vec2(source.x,z)).x;
    }
    vec2 st = (vec2(960., 830.+radius) + source * vec2(1., -1.)) / vec2(1920.,1080.);
    vec3 shot = texture(lunarPlate, st).rgb;
    if (edge > 4.) {
        vec2 sky = (uv - .5) * screen + .014 * look + vec2(.002 * seconds, .14 * scroll);
        float dust = stars(sky * 63., .94, seconds);
        shot += vec3(.85,.88,1.) * dust * .68 * smoothstep(4.,32.,edge);
    }
    float beam = abs(q.x - 65. - 365. * sin(seconds * .18) - 80. * scroll);
    float glint = exp(-abs(edge)*.32 - beam*.012);
    shot *= 1. + vec3(.16,.12,.095) * exp(-beam*.005) * smoothstep(0.,18.,-edge);
    return shot + vec3(.46,.35,.31) * glint;
}

void main() {
    vec2 uv = gl_FragCoord.xy/resolution;
    float aspect = resolution.x/resolution.y;
    float portrait = compact;
    vec2 screen = vec2(aspect,1.);
    vec2 p = (uv-.5)*screen;
    if (scene == 4) {
        frag = vec4(descent(uv,screen),1.);
        return;
    }
    if (scene == 3) {
        vec3 shot = flyover(uv, p);
        // Same linear fade as #sunrise over the site's #0a0a0a background.
        // Blend in this pass instead of compositing a second full-screen mask.
        float y = uv.y;
        float fade = min(1., (1.-y)/.16)
            - clamp((.22-y)/.05, 0., 1.) / 15.
            - clamp((.17-y)/.08, 0., 1.) * 8./15.
            - clamp((.09-y)/.06, 0., 1.) * 5./15.
            - clamp((.03-y)/.03, 0., 1.) / 15.;
        shot = clamp(shot + (noise(gl_FragCoord.xy)-.5)*.017,0.,1.);
        frag = vec4(mix(vec3(10./255.), shot, fade),1.);
        return;
    }
    float r = max(.88,aspect*1.16);
    vec2 center = vec2(.5,mix(.33,.21,portrait)-r);
    float spin = .077 - seconds*.0017 - travel*.065;
    float angle = mix(1.73,1.68,portrait);
    if (scene==0 && framing.z==0.) {
        // Tilt the terminator toward the guide. Scrolling lifts the planet into view.
        center = vec2(.71, mix(.26,.25,portrait)-r);
        angle = mix(1.765,1.47,portrait);
        p += vec2(.03*travel,.14*travel);
    } else if (scene==1) {
        angle = mix(2.15,1.98,portrait);
        r = mix(.41,.42*aspect,portrait);
        center = mix(vec2(1.02,.54),vec2(.78,.188-r),portrait);
    } else if (scene==2) {
        r = max(.73,aspect*1.12);
        center = vec2(.5,.425-r);
        angle = 1.43;
        spin = .77 - seconds*.002 - travel*.05;
    }
    vec3 color = space(p,seconds);
    if (framing.z > 0.) {
        center = framing.xy;
        r = framing.z;
        angle = framing.w;
    }
    center += look * vec2(.007,.011);
    center.y += travel * (scene==2 ? .14 : .08);
    r *= 1.+ travel * (scene==0 ? .24 : .045);
    vec2 v = (uv-center)*screen/r;
    float distanceToRim = length(v)-1.;
    vec2 sunDir = vec2(cos(angle),sin(angle));
    vec3 sun = normalize(vec3(sunDir,scene == 2 ? -1.32 : -.58));
    float pixels = r*resolution.y;
    float z = sqrt(max(0., 1.-dot(v,v)));
    float mapWidth = float(scene==1 ? textureSize(lunar,0).x : textureSize(albedo,0).x);
    float lod = max(0.,log2(mapWidth / (2.*PI*pixels*max(.1,z))));
    if (distanceToRim < 1./pixels) {
        vec3 n = normalize(vec3(v,z));
        vec3 surface;
        if (scene==1) surface = moon(n,lod);
        else surface = earth(n,sun,lod,spin);
        color = mix(surface,color,smoothstep(-.75,.75,distanceToRim*pixels));
    }
    if (scene!=1) {
        // A thin layer of blue scattering, white at the tangent, fading to
        // amber in the forward scattering lobe nearest the light source.
        float depth = abs(distanceToRim);
        float proximity = length(v - sunDir);
        float bright = exp(-2.2*proximity);
        float density = exp(-depth*84.) + .28*exp(-depth*22.);
        color += ice * density * (.09 + .79*bright);
        color += vec3(.67,.85,1.) * exp(-depth*430.) * (.13+1.6*bright);
        vec2 offset = (v-sunDir*1.006)*r;
        float d = length(offset);
        vec2 axis = vec2(dot(offset,sunDir),dot(offset,vec2(-sunDir.y,sunDir.x)));
        color += gold * exp(-d*9.) * .36 + vec3(.96,.74,.5) * exp(-d*34.) * 1.25;
        color += vec3(1.,.91,.78)*exp(-d*135.)*3.;
        color += gold * exp(-abs(axis.x)*480.-abs(axis.y)*12.) * .52;
    }
    // Leave dark space for real text, with fine film grain to break up gradients.
    float left = smoothstep(.13,.6,uv.x);
    float top = 1.-smoothstep(.26,.65,uv.y);
    float exposure = scene==0 ? mix(left,top,portrait) : scene==1 ? mix(smoothstep(.58,.9,uv.x),top,portrait) : top;
    if (framing.z == 0.) color *= mix(.58,1.,exposure);
    color = color/(1.+.17*color);
    color += (noise(gl_FragCoord.xy)-.5)*.019;
    frag = vec4(color,1.);
}

// sync.sh appends the film's Earth shader here.
#define float2 vec2
#define float3 vec3
