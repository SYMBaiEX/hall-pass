// The worker receives lit positions, grid coordinates and indices from the
// same Rust meshes as the software renderer. Pixel centers are integers and
// positive Y points down. Flip at the final resolve, keeping all intermediate
// color and depth lookups in the rig's coordinate system.
export async function createGuideGL(gl) {
  const vertex = `#version 300 es
    uniform float side;
    layout(location=0) in vec3 position;
    layout(location=1) in vec3 color;
    layout(location=2) in vec4 info;
    out vec3 ink;
    out vec2 grid;
    flat out vec2 tag;
    void main(){
      gl_Position=vec4((position.xy+.5)*2./side-1.,position.z/side,1.);
      ink=color;
      grid=info.xy;
      tag=info.zw;
    }`
  const screen = `#version 300 es
    void main(){
      gl_Position=vec4(gl_VertexID==1 ? 3. : -1.,gl_VertexID==2 ? 3. : -1.,0.,1.);
    }`
  const common = `#version 300 es
    precision highp float;
    precision highp int;
    uniform vec4 scene[8];
    uniform float side;
    uniform highp sampler2D surface, heights, lighting;
    out vec4 outputColor;
    const vec3 ivory=vec3(255.,249.,240.);
    float sq(float x){ return x*x; }
    float sat(float x){ return clamp(x,0.,1.); }
    vec3 quantize(vec3 rgb){ return floor(clamp(rgb,0.,255.))/255.; }
    float band(float x,float a,float w){ return sat(1.-sq((x-a)/w)); }
    vec2 pixel(){ return gl_FragCoord.xy-.5; }
  `
  const mesh = `
    in vec3 ink;
    in vec2 grid;
    flat in vec2 tag;
    void main(){
      if(tag.y>0. && !gl_FrontFacing) discard;
      vec3 rgb=ink;
      if(tag.x==2.) {
        vec2 uv=fract(grid);
        if(uv.x+uv.y>1.) uv=1.-uv;
        uint weave=(uint(uv.x*26.)*0x9e3779b9u)^(uint(uv.y*36.)*0x315eb397u);
        rgb*=.84+float(weave>>24)*.00121;
      }
      float code=tag.x==16.?254.:tag.x==7.?253.:255.;
      outputColor=vec4(quantize(rgb),code/255.);
    }
  `
  const face = `
vec3 pearl(vec3 n) {
    vec3 gaze=scene[6].xyz;
    float a=dot(n,scene[2].xyz), d=dot(n,scene[3].xyz), f=dot(n,scene[4].xyz);
    float b=d*cos(.26*gaze.y)-f*sin(.26*gaze.y);
    vec3 ink=vec3(158,151,170)
        +vec3(61,65,63)*sat(dot(n,vec3(-.58,-.5,.64)))
        +vec3(89,59,37)*sat(dot(n,vec3(.95,-.2,.25)))
        +vec3(53,54,70)*sq(1.-n.z)+vec3(28,19,10)*sat(n.y)
        +vec3(92,114,132)*pow(max(0.,dot(n,vec3(-.57,-.49,.659))),96.);
    ink*=1.-sat((d-.29)*1.55)*(1.-scene[5].w)*.35;
    if (f<=.22) return ink;
    float joy=scene[6].w;
    float dx=abs(a)-.397,dy=b+.025+.022*joy;
    float blush=sat(1.-sq((dx-.098)*3.1)-sq((dy-.269)*5.5));
    ink=mix(ink,vec3(255,142,96),blush*blush*(.66+.29*joy));
    vec2 q=vec2(dx,dy);
    if (distance(q,vec2(.087,.251))<.0205 || distance(q,vec2(.17,.278))<.0205 ||
        distance(q,vec2(.211,.236))<.0205) ink=ivory;
    float held=scene[4].w, openness=(1.-scene[3].w)*(1.-.36*joy);
    float jaw=scene[7].x, pinch=scene[7].y, attention=scene[7].z;
    float width=.102+.05*joy+.052*jaw-.052*pinch-.025*held;
    float u=clamp(a/width,-1.,1.);
    float curve=sqrt(max(0.,1.-u*u));
    float top=.181+(.03+.012*joy-.053*pinch-.022*jaw)*curve;
    float height=.022+.078*joy+.225*jaw+.07*held;
    float lower=top+curve*height;
    float smile=length(vec2(a-width*u,b-clamp(b,top,lower)));
    float tongue=sat((b-lower+height*(.42-.82*u*u))*72.);
    ink=mix(ink,mix(vec3(53,25,36),vec3(246,112,115),tongue),sat((.025-smile)*65.));
    float arch=dy+.312+.046*attention-2.8*dx*dx;
    ink=mix(ink,vec3(98,62,62),sat(1.-abs(arch)*42.)*sat(1.-sq(dx*9.6))*.68);
    float x=dx/(.212-.013*held);
    float y=(dy-dx*(.036-.13*joy-.06*held)-(.012+.042*joy)*(x*x-.5))/(.231+.035*held);
    float eye=x*x+sq(y/max(openness,.07));
    ink=mix(ink,vec3(113,69,55),clamp(1.72-eye,0.,.72)*.45);
    if (eye>1.) return ink;
    vec3 white=vec3(240,218,208)-vec3(58,73,67)*(max(-y,0.)*.65+eye*.36);
    float px=x-sign(a)*gaze.x*.36+.086, py=y-gaze.y*.34+.063;
    float iris=(px*px*1.12+py*py*.81)*(1.-.23*held);
    float hx=px+.22*sign(a), hy=py+.27;
    vec3 pupil=vec3(25,18,25)+vec3(109,69,41)*max(py,0.)*sat(iris*2.)
        +ivory*(sat(1.-(hx*hx+hy*hy)*19.)*1.8
               +sat(1.-(sq(hx-.46*sign(a))+sq(hy-.63))*62.)*.65);
    return mix(vec3(54,31,31),mix(white,pupil,sat((.84-iris)*11.)),
               sat((.9-eye+y*.095)*7.)*sat(openness*2.));
}
    void main(){
      vec4 sphere=scene[1];
      vec2 uv=(pixel()-sphere.xy)/sphere.w;
      float d=1.-dot(uv,uv);
      if(d<0.) discard;
      float z=sqrt(d);
      gl_FragDepth=.5+(sphere.z+sphere.w*z)/(2.*side);
      outputColor=vec4(quantize(pearl(vec3(uv,z))),1.);
    }
  `
  const glass = `
    void main(){
      ivec2 p=ivec2(gl_FragCoord.xy);
      vec4 sphere=scene[0];
      vec2 uv=(pixel()-sphere.xy)/sphere.w;
      float d=1.-dot(uv,uv);
      float old=texelFetch(heights,p,0).r;
      outputColor=texelFetch(surface,p,0);
      gl_FragDepth=old;
      if(d<0.) return;
      float z=sqrt(d),u=uv.x,v=uv.y;
      float center=.5+sphere.z/(2.*side);
      float offset=sphere.w*z/(2.*side);
      if(old>center+offset) return;
      gl_FragDepth=center+offset;
      float rim=pow(1.-z,3.);
      vec3 ink=outputColor.rgb*255.;
      if(old<center-offset){
        ink=floor(vec3(56,68,92)+vec3(86,98,128)*(rim+.37-.13*v)
                  +vec3(118,91,64)*max(u+v*.54,0.));
        outputColor.a=floor(min(252.,183.+72.*rim))/255.;
      }
      vec3 cool=vec3(153,209,255);
      vec3 amber=mix(vec3(255,187,128),scene[5].xyz,.18);
      float orb=scene[5].w;
      float sky=max(0.,-v*.68-u*.43);
      float edge=band(z,.21,.083)*.53+band(z,.364,.031)*.45+rim*.55;
      float left=band(z,.61,.115)*band(u,-.648,.245)*max(0.,-v);
      float right=band(z,.475,.076)*band(u,.551,.256)*max(0.,-v);
      float flare=band(z,.47,.055)*band(u,.65,.1)*max(0.,-v);
      ink=mix(ink,cool,rim*.43+sky*.055)+cool*(left*2.98+sky*sky*.12)+ivory*(right*1.47+flare);
      ink+=ivory*(edge*(.46-v*.31)+orb*.04)+amber*((.55*band(z,.275,.22)+.13)*pow(max(0.,u),3.));
      ink+=scene[5].xyz*(orb*band(z,.51,.38)*.28);
      ink+=cool*(band(z,.505,.092)*band(u,-.59,.3)*max(-v,0.)*(.46+.25*sin(49.*z+4.*v)))
          +ivory*(band(z,.18,.039)*sat(.46-v))+amber*(band(z,.49,.18)*sat(u*.72+v)*.39);
      outputColor.rgb=quantize(ink);
    }
  `
  const contacts = `
    uniform vec3 pairs[8], rays[8];
    float sampleDepth(ivec2 pos){
      return texelFetch(heights,pos,0).r;
    }
    void main(){
      ivec2 p=ivec2(gl_FragCoord.xy);
      float code=round(255.*texelFetch(surface,p,0).a);
      if(code==0.) { outputColor=vec4(0); return; }
      float z=sampleDepth(p);
      float shade=0.;
      for(int i=0;i<8;i++){
        ivec2 dp=ivec2(pairs[i].xy);
        float a=(sampleDepth(p+dp)-z)*2.;
        float b=(sampleDepth(p-dp)-z)*2.;
        float h=clamp(a*pairs[i].z,-1.,1.)+clamp(b*pairs[i].z,-1.,1.);
        shade+=sat(h)*sat(1.25-max(a,b)*5.);
        float diff=(sampleDepth(p+ivec2(rays[i].xy))-z)*2.;
        shade+=.46*sat((diff*rays[i].z-.78)*2.)*sat(1.42-diff*4.);
      }
      // A two-channel fixed-point field works on devices without float targets.
      float field=sat(shade*.125)*255.;
      outputColor=vec4(floor(field)/255.,fract(field),float(code==254.),float(code==253.));
    }
  `
  const resolve = `
    vec4 row(ivec2 p,ivec2 h){
      return texelFetch(lighting,p-h,0)+2.*texelFetch(lighting,p,0)+texelFetch(lighting,p+h,0);
    }
    void main(){
      ivec2 p=ivec2(gl_FragCoord.x,side-gl_FragCoord.y);
      vec4 base=texelFetch(surface,p,0);
      if(base.a==0.) { outputColor=vec4(0); return; }
      int r=max(1,int(round(side*.006)));
      ivec2 a=ivec2(r,0),b=ivec2(0,r);
      vec4 field=(row(p-b,a)+2.*row(p,a)+row(p+b,a))/16.;
      float shade=8.*(field.r+field.g/255.);
      vec3 color=base.rgb*(1.-shade*vec3(.061,.07,.079));
      vec3 light=field.b*vec3(1.,.43,.07)+field.a*vec3(.09,1.,.62);
      outputColor=vec4(mix(color,vec3(1.),light*.65),base.a>=253./255.?1.:base.a);
    }
  `
  function compile(vs, fs) {
    const program = gl.createProgram()
    for (const [type, source] of [
      [gl.VERTEX_SHADER, vs],
      [gl.FRAGMENT_SHADER, common + fs],
    ]) {
      const shader = gl.createShader(type)
      gl.shaderSource(shader, source)
      gl.compileShader(shader)
      gl.attachShader(program, shader)
      gl.deleteShader(shader)
    }
    gl.linkProgram(program)
    return program
  }
  const parallel = gl.getExtension('KHR_parallel_shader_compile')
  const programs = [
    compile(vertex, mesh),
    ...[face, glass, contacts, resolve].map((fs) => compile(screen, fs)),
  ]
  // Keep drawing in software while the driver compiles all five passes.
  const deadline = performance.now() + 2000
  while (parallel && !programs.every((p) => gl.getProgramParameter(p, parallel.COMPLETION_STATUS_KHR))) {
    if (gl.isContextLost() || performance.now() >= deadline) throw Error('Guide program unavailable')
    await new Promise((resolve) => setTimeout(resolve, 8))
  }
  const passes = programs.map((program) => {
    if (!gl.getProgramParameter(program, gl.LINK_STATUS))
      throw new Error(
        gl
          .getAttachedShaders(program)
          .map((shader) => gl.getShaderInfoLog(shader))
          .join(' ') + gl.getProgramInfoLog(program),
      )
    gl.useProgram(program)
    const location = (name) => gl.getUniformLocation(program, name)
    gl.uniform1i(location('surface'), 0)
    gl.uniform1i(location('heights'), 1)
    gl.uniform1i(location('lighting'), 2)
    return {
      program,
      side: location('side'),
      scene: location('scene'),
      pairs: location('pairs'),
      rays: location('rays'),
    }
  })
  const [geometry, pearl, visor, contact, finish] = passes
  const vao = gl.createVertexArray()
  gl.bindVertexArray(vao)
  const points = gl.createBuffer(),
    tags = gl.createBuffer(),
    indices = gl.createBuffer()
  gl.bindBuffer(gl.ARRAY_BUFFER, points)
  gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 24, 0)
  gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 24, 12)
  gl.bindBuffer(gl.ARRAY_BUFFER, tags)
  gl.vertexAttribPointer(2, 4, gl.UNSIGNED_SHORT, false, 8, 0)
  for (let i = 0; i < 3; i++) gl.enableVertexAttribArray(i)
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, indices)
  gl.bindVertexArray(null)
  gl.disable(gl.DITHER)
  gl.clearDepth(0)

  function target() {
    const framebuffer = gl.createFramebuffer()
    const rgba = gl.createTexture()
    const height = gl.createTexture()
    return { framebuffer, rgba, height }
  }
  const solid = target(), helmet = target()
  function resizeTarget({ framebuffer, rgba, height }, n) {
    gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer)
    function attach(tex, format, layout, type, attachment) {
      gl.bindTexture(gl.TEXTURE_2D, tex)
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST)
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST)
      gl.texImage2D(gl.TEXTURE_2D, 0, format, n, n, 0, layout, type, null)
      gl.framebufferTexture2D(gl.FRAMEBUFFER, attachment, gl.TEXTURE_2D, tex, 0)
    }
    attach(rgba, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, gl.COLOR_ATTACHMENT0)
    attach(height, gl.DEPTH_COMPONENT24, gl.DEPTH_COMPONENT, gl.UNSIGNED_INT, gl.DEPTH_ATTACHMENT)
    if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE)
      throw Error('Missing character render target')
  }
  let side, topology
  function resize(n) {
    side = n
    gl.canvas.width = gl.canvas.height = n
    gl.viewport(0, 0, n, n)
    for (const target of [solid, helmet]) resizeTarget(target, n)
    for (const pass of passes) {
      gl.useProgram(pass.program)
      gl.uniform1f(pass.side, n)
    }
    gl.useProgram(contact.program)
    const pairs = [
      [0.009, 0],
      [0, 0.009],
      [0.015, 0.015],
      [-0.015, 0.015],
      [0.038, 0.014],
      [-0.014, 0.038],
      [0.032, 0.061],
      [-0.061, 0.032],
    ]
    const round = (x) => Math.sign(x) * Math.round(Math.abs(x))
    gl.uniform3fv(
      contact.pairs,
      pairs.flatMap(([x, y]) => [round(n * x), round(n * y), 1 / (0.45 * Math.hypot(x, y))]),
    )
    gl.uniform3fv(
      contact.rays,
      pairs.flatMap((_, i) => {
        const h = (i + 1) * 0.011
        return [round(n * h * (-0.46 + 0.23 * Math.cos(i * 2.4))), round(-0.8 * n * h), 1 / h]
      }),
    )
  }
  const bind = (unit, tex) => {
    gl.activeTexture(gl.TEXTURE0 + unit)
    gl.bindTexture(gl.TEXTURE_2D, tex)
  }
  const read = (target) => {
    bind(0, target.rgba)
    bind(1, target.height)
  }
  const quad = (pass, dst, scene) => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, dst?.framebuffer || null)
    gl.useProgram(pass.program)
    if (scene) gl.uniform4fv(pass.scene, scene)
    gl.drawArrays(gl.TRIANGLES, 0, 3)
  }
  return (buffer, ptr, n) => {
    if (n !== side) resize(n)
    const [vertices, count, index, total, material, params, revision] = new Uint32Array(buffer, ptr, 7)
    const scene = new Float32Array(buffer, params, 32)
    gl.bindFramebuffer(gl.FRAMEBUFFER, solid.framebuffer)
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT)
    gl.enable(gl.DEPTH_TEST)
    gl.depthFunc(gl.GEQUAL)
    gl.useProgram(geometry.program)
    gl.bindVertexArray(vao)
    gl.bindBuffer(gl.ARRAY_BUFFER, points)
    const pose = new Uint8Array(buffer, vertices, count * 24)
    if (revision !== topology) {
      gl.bufferData(gl.ARRAY_BUFFER, pose, gl.DYNAMIC_DRAW)
      gl.bindBuffer(gl.ARRAY_BUFFER, tags)
      gl.bufferData(gl.ARRAY_BUFFER, new Uint16Array(buffer, material, count * 4), gl.STATIC_DRAW)
      gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint32Array(buffer, index, total), gl.STATIC_DRAW)
      topology = revision
    } else {
      // Topology includes the vertex count. Reuse the pose store across frames.
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, pose)
    }
    gl.drawElements(gl.TRIANGLES, total, gl.UNSIGNED_INT, 0)
    gl.bindVertexArray(null)
    if (scene[7]) quad(pearl, solid, scene)
    read(solid)
    if (scene[3]) {
      gl.depthFunc(gl.ALWAYS)
      quad(visor, helmet, scene)
      read(helmet)
    }
    gl.disable(gl.DEPTH_TEST)
    // Sample the finished surface and reuse the other color attachment for
    // contact lighting. The depth pass is over and no third target is needed.
    const light = scene[3] ? solid : helmet
    quad(contact, light)
    bind(2, light.rgba)
    quad(finish)
  }
}
