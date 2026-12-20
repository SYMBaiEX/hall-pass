#version 300 es
// The Rust position stream is a 128-wide RGB32F texture. Neighboring
// vertices in the same grid provide the two tangents for the normal.
uniform highp sampler2D xyz;
uniform float side;
uniform vec4 dye[2];
uniform vec3 embroidery[108];
layout(location=0) in uvec4 info;
out vec3 ink;
out vec2 grid;
flat out vec2 tag;

vec3 point(int i) {
  return texelFetch(xyz, ivec2(i & 127, i >> 7), 0).xyz;
}

// Keep the four Wisp materials aligned with ../material.wgsl.
vec3 illuminate(int i, vec3 p, int mat) {
  if (mat == 0) return embroidery[info.w];
  int cols = int(info.w & 255u), rows = int(info.w >> 8u);
  int x = int(info.x), y = int(info.y);
  vec3 l = x > 0 ? point(i - 1) : p;
  vec3 r = x + 1 < cols ? point(i + 1) : p;
  vec3 up = y > 0 ? point(i - cols) : p;
  vec3 down = y + 1 < rows ? point(i + cols) : p;
  vec3 n = cross(r - l, down - up);
  n *= (n.z < 0. ? -1. : 1.) / max(length(n), 1e-6);
  float key = max(dot(n, vec3(-.56,-.71,.43)), 0.);
  float warm = max(dot(n, vec3(.91,-.32,-.23)), 0.);
  float rim = max(1. - n.z, 0.);
  float shine = pow(max(dot(n, vec3(-.41,-.46,.787)), 0.), 30.);
  float bounce = max(n.y, 0.);
  vec3 ivory = vec3(255,249,240);
  if (mat == 1) {
    vec3 color = vec3(128,122,152) + vec3(102,106,94)*key + vec3(104,79,57)*warm
        + vec3(101,76,53)*bounce + ivory*(rim*rim*.26 + shine*.23);
    if (cols == 89) color *= .69 + .31*clamp(float(y)*2.4/float(rows), 0., 1.);
    return color;
  }
  if (mat == 2) {
    vec3 color = dye[0].rgb*(.33+.71*key) + vec3(3,0,2) + vec3(72,42,34)*warm
        + vec3(63,74,102)*(rim*rim) + vec3(18,19,27)*shine + vec3(22,10,5)*bounce
        + dye[1].rgb*(.045*(1.-n.z));
    if (cols == 65) {
      if (y+1 == rows || x == 0 || x+1 == cols) color = mix(color, dye[1].rgb, .19);
      color *= .66 + .34*clamp(float(y)*3./float(rows), 0., 1.);
    }
    return color;
  }
  if (mat == 3) {
    return vec3(111,59,19) + vec3(141,128,70)*key + vec3(255,184,76)*(warm*.8+.45*rim)
        + ivory*(shine + .47*pow(max(cos(n.y*5.),0.),5.));
  }
  return vec3(31,34,55) + vec3(54,53,61)*key + vec3(63,42,36)*warm + ivory*(shine*.12);
}

void main() {
  vec3 p = point(gl_VertexID);
  int mat = int(info.z & 255u);
  gl_Position = vec4((p.xy+.5)*2./side-1.,p.z/side,1.);
  ink = illuminate(gl_VertexID, p, mat);
  grid = vec2(info.xy);
  tag = vec2(mat, info.z >> 8u);
}
