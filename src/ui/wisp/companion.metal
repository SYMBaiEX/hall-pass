#include <metal_stdlib>
using namespace metal;

struct Scene {
    float4 visor, face; // xyz center in pixels, radius
    float4 right, down, forward; // w carries side, blink, held
    float4 accent; // w carries orb
    float4 gaze, primary, speech;
};
struct Vertex { packed_float3 p, color; };
struct Varying { float4 position [[position]]; float3 color; float2 uv; float3 normal; uint mat [[flat]]; };
struct Pixel { float4 color [[color(0)]]; float depth [[depth(any)]]; };
float4 project(float3 p, float side) {
    return float4((p.xy+.5)/side*float2(2,-2)+float2(-1,1), .5+p.z/side,1);
}
vertex Varying meshVertex(uint i [[vertex_id]], device const Vertex *v [[buffer(0)]],
                          constant Scene& s [[buffer(1)]]) {
    float3 info=v[i].color;
    float4 pos=project(v[i].p,s.right.w);
    if (info.x>=0.) return {pos,info/255.,float2(-1),float3(0),0};
    uint cols=uint(info.y)%1024, rows=uint(info.z)%1024;
    uint x=uint(info.y)/1024, y=uint(info.z)/1024;
    float3 dx=float3(v[x+1<cols?i+1:i].p)-float3(v[x>0?i-1:i].p);
    float3 dy=float3(v[y+1<rows?i+cols:i].p)-float3(v[y>0?i-cols:i].p);
    float3 n=cross(dx,dy);
    n/=max(length(n),1e-6);
    // The same parametric coordinates drive the tailoring and the deformation.
    float2 uv=float2(x,y)/float2(cols-1,rows-1);
    return {pos,float3(cols,rows,0),uv,n,uint(-info.x)};
}

// Filter each frequency against its projected footprint. Fibres stay in
// cloth coordinates as a cape billows or a sleeve turns edge-on.
float yarn(float2 st) {
    float2 a=fract(st);
    uint2 cell=uint2(floor(st)+4096.);
    uint4 x=cell.x+uint4(0,1,0,1);
    uint4 y=cell.y+uint4(0,0,1,1);
    uint4 h=(x*0x9e3779b9u)^(y*0x315eb397u);
    h=(h^(h>>16))*0x7feb352du;
    float4 value=float4(h>>24)/255.-.5;
    float2 stripe=mix(value.xz,value.yw,a.x);
    float scale=max(fwidth(st.x),fwidth(st.y));
    return mix(stripe.x,stripe.y,a.y)*(1.-smoothstep(.65,2.2,scale));
}
float seam(float distance,float width) {
    return 1.-smoothstep(0.,width+fwidth(distance)*.5,abs(distance));
}

fragment float4 material(Varying v [[stage_in]],constant Scene& s [[buffer(1)]]) {
    if(v.mat==0) return float4(v.color,1);
    float3 n=v.normal*(v.normal.z<0.?-1.:1.)*rsqrt(max(dot(v.normal,v.normal),1e-8));
    float2 uv=v.uv;
    float2 grid=v.color.xy;
    float vcoord=uv.y;
    float key=max(dot(n,float3(-.56,-.71,.43)),0.);
    float warm=max(dot(n,float3(.91,-.32,-.23)),0.);
    float rim=saturate(1.-n.z);
    float shine=pow(max(dot(n,float3(-.41,-.46,.787)),0.),30.);
    float bounce=saturate(n.y);
    float3 white(255,249,240), gold(255,184,76);
    float3 ink;
    switch (v.mat) {
        case 1:
            ink=float3(128,122,152)+float3(102,106,94)*key+float3(104,79,57)*warm+
                float3(101,76,53)*bounce+white*(rim*rim*.26+shine*.23);
            if(grid.x==89) ink*=.69+.31*saturate(uv.y*2.4);
            break;
        case 2:
            ink=s.primary.rgb*(.33+.71*key)+float3(3,0,2)+float3(72,42,34)*warm+
                float3(63,74,102)*rim*rim+float3(18,19,27)*shine+float3(22,10,5)*bounce+s.accent.rgb*(.045*rim);
            if (grid.x==65) {
                float edge=min(min(uv.x,1.-uv.x)*64.,(1.-uv.y)*13.);
                ink=mix(ink,s.accent.rgb,.19*saturate(1.-edge));
                ink*=.66+.34*saturate(uv.y*3.);
            }
            break;
        case 3:
            ink=float3(111,59,19)+float3(141,128,70)*key+gold*(warm*.8+.45*rim)
                +white*(shine+.47*pow(max(cos(n.y*5.),0.),5.));
            break;
        case 5: ink=s.primary.rgb*(.64+.43*key+.3*warm+.14*bounce)+float3(24,19,32)*rim
                +white*(shine*.19)+float3(34,18,8)*warm; break;
        case 6: ink=float3(8,8,17)+float3(33,48,88)*pow(key,4.)+float3(72,42,29)*warm
                +float3(54,59,74)*pow(rim,3.)+float3(35,21,9)*pow(bounce,4.)+white*pow(shine,3.)*.24; break;
        case 7: ink=float3(103,247,198)+white*(key*.22); break;
        case 8: ink=float3(159,126,105)+float3(111,112,107)*key+float3(91,68,41)*warm
                +float3(58,44,30)*bounce+white*(.16*rim+.25*shine); break;
        case 9: ink=float3(255,176,43)+white*(key*.35); break;
        case 10: ink=float3(45,13,15)+float3(69,21,8)*bounce+float3(49,24,13)*uv.y; break;
        case 11: ink=float3(211,54,59)+float3(48,76,67)*key+float3(41,36,28)*uv.y; break;
        case 12: ink=s.primary.rgb*(.92+.1*key)+float3(35,-41,-20)*(1.-rim)+white*(.28*rim+.08*shine)+float3(34,49,17)*pow(uv.y,5.); break;
        case 13: ink=s.primary.rgb*(.91+.08*key)+float3(23,15,-21)+float3(46,47,22)*key+float3(43,71,102)*rim+white*(.49*pow(rim,3.)+.08*shine); break;
        case 14: ink=mix(s.primary.rgb*(.26+.36*key)+float3(5,11,26)+white*(.31*rim+.19*shine),
                    float3(205,165,159)+float3(44,59,85)*key+float3(48,44,35)*bounce,saturate((vcoord-.345)*3.65)); break;
        case 15: ink=mix(s.primary.rgb*.36+float3(14,20,31)+float3(48,52,69)*key,float3(255,165,73),sqrt(vcoord))+white*(.27*rim+.15*shine)+float3(30,26,41)*pow(uv.y,4.); break;
        case 16: ink=float3(255,203,91)+white*(.37*key); break;
        case 17: ink=float3(252,137,105)+float3(6,25,21)*key; break;
        case 18: ink=float3(8,19,26)+float3(46,47,54)*pow(key,3.)+float3(95,65,45)*warm; break;
        case 19: ink=float3(138,21,20)+float3(119,46,32)*key+white*(shine*.9+rim*.3); break;
        case 20: ink=float3(139,112,98)+float3(105,105,99)*key+float3(91,69,42)*warm+float3(49,39,30)*bounce+white*(.19*rim*rim+.081*shine);break;
        case 21: ink=s.primary.rgb*(.49+.52*key+.19*bounce+.23*warm)+float3(35,18,8)*warm+white*(.16*rim*rim+.087*shine);break;
        case 22: ink=s.primary.rgb*(.57+.49*key+.12*bounce+.28*warm)+float3(48,19,0)*warm+white*(.15*rim*rim+.13*shine);break;
        case 23: ink=float3(145,111,85)+float3(99,98,96)*key+float3(96,78,51)*warm+float3(39,32,29)*bounce+white*(.19*rim+.1*shine);break;
        case 24: ink=float3(149,134,129)+float3(98,98,94)*key+float3(92,69,44)*warm+float3(61,49,39)*bounce+white*(.16*rim*rim+.24*shine);break;
        case 25: ink=float3(90,61,43)+float3(119,109,87)*key+float3(105,83,61)*warm+white*(.12*rim+.71*shine);break;
        case 26: ink=float3(9,10,22)+float3(69,99,139)*pow(key,3.)+float3(129,76,31)*bounce*rim+white*(.14*rim+.63*shine);break;
        case 27: ink=float3(24,25,48)+float3(42,54,78)*key+float3(67,48,41)*warm+float3(34,31,59)*rim+white*.19*shine;break;
        default: ink=float3(31,34,55)+float3(54,53,61)*key+float3(63,42,36)*warm+white*shine*.12;
    }
    ink/=255.;
    if(v.mat==2 || (v.mat>=20 && v.mat<=23)) {
        float2 st=uv*grid;
        if(v.mat==22) st=uv*float2(55,28);
        if(v.mat==23) st=uv*float2(2,24);
        float pile=yarn(st*float2(11,6))+.47*yarn(st*float2(4,3));
        float nap=v.mat==2?.48:.19;
        ink*=1.+nap*pile;
        ink+=float3(.62,.71,1.)*max(0.,pile)*rim*nap*.66;
        if(v.mat==21 && grid.x==37) {
            float hem=min(uv.y,1.-uv.y);
            ink*=1.-.25*seam(hem-.077,.024);
            ink+=.14*seam(hem-.051,.024)*smoothstep(-.5,.3,cos(uv.x*185.));
        }
        if(v.mat==22 && grid.x==81) {
            float latitude=abs(sin((uv.y-.5)*15.708+.48));
            float meridian=abs(sin((uv.x-.5)*18.8496));
            ink*=1.-.42*seam(latitude,.175)-.22*seam(meridian,.043);
            ink+=float3(.11,.052,.02)*seam(latitude-.17,.048)*smoothstep(-.7,.2,sin(uv.x*754.));
        }
        if(v.mat==23) {
            float stitch=seam(abs(uv.x-.5)-.36,.045);
            ink*=1.-.24*stitch;
            ink+=.22*stitch*smoothstep(-.2,.3,cos(uv.y*271.));
        }
    }
    if(v.mat==8 || v.mat==24 || v.mat==25 || v.mat==3)
        ink*=1.+.068*yarn(uv*grid*6.);
    if(v.mat==14 || v.mat==15 || v.mat==12 || v.mat==13) {
        float grain=yarn(uv*grid*6.);
        ink+=float3(1,.87,.63)*(.065*grain+.34*smoothstep(.35,.48,grain));
    }
    if(v.mat==6 || v.mat==18) {
        // Curved softbox reflections on the pilots’ visors and CRT glass.

        float2 q=float2(n.x+.46,n.y+.52);
        float2 uv=float2(q.x*.8+q.y*.6,q.y*.8-q.x*.6);
        float2 l=abs(uv)/float2(.082,.205);
        float2 r=abs(float2(n.x-.55,n.y+.5))/float2(.063,.136);
        ink+=(float3(.55,.76,1.)*saturate(1.35-dot(l,l))+
              float3(1.,.83,.74)*saturate(1.2-dot(r,r))+
              float3(.24,.28,.46)*pow(1.-saturate(n.z),2.))*(v.mat==6?1.:.24);
    }
    // Fresnel strip lights and a reflected warm floor in the optical glass.
    if(v.mat==6 || v.mat==18) {
        float3 reflected=reflect(float3(0,0,-1),n);
        float horizon=reflected.y+.19*reflected.x;
        float3 studio=float3(.14,.19,.32)*seam(horizon+.67,.24)*saturate(-reflected.x)
                     +float3(.19,.105,.087)*seam(horizon-.77,.11)
                     +float3(.12,.15,.26)*seam(n.z-.43,.13);
        ink+=studio*(v.mat==6?1.:.3);
        if(v.mat==18) {
            float line=(uv.y-.5)*183.;
            ink*=1.-.06*cos(line)*(1.-smoothstep(.6,2.2,fwidth(line)));
        }
    }
    // Reserve two alpha codes for luminous solid surfaces until resolve.
    return float4(ink,v.mat==7?253./255.:(v.mat==16?254./255.:1.));
}
vertex Varying visorVertex(uint i [[vertex_id]], constant Scene& s [[buffer(1)]],
                    constant uint& layer [[buffer(2)]]) {
    float4 b = layer==1 ? s.face : s.visor;
    float2 uv=float2(i&1,i>>1)*2.-1.;
    return {project(float3(b.xy+uv*b.w,b.z),s.right.w), float3(0), uv,float3(0),0};
}

constant float3 ivory(255,249,240);
float sq(float x) {return x*x;}
float band(float x,float a,float w) {return saturate(1.-sq((x-a)/w));}
float3 pearl(float3 n, constant Scene& s) {
    float3 gaze=s.gaze.xyz;
    float a=dot(n,s.right.xyz), d=dot(n,s.down.xyz), f=dot(n,s.forward.xyz);
    float b=d*cos(.26*gaze.y)-f*sin(.26*gaze.y);
    float3 ink=float3(158,151,170)
        +float3(61,65,63)*saturate(dot(n,float3(-.58,-.5,.64)))
        +float3(89,59,37)*saturate(dot(n,float3(.95,-.2,.25)))
        +float3(53,54,70)*sq(1.-n.z)+float3(28,19,10)*saturate(n.y)
        +float3(92,114,132)*pow(saturate(dot(n,float3(-.57,-.49,.659))),96.);
    ink*=1.-saturate((d-.29)*1.55)*(1.-s.accent.w)*.35;
    if (f<=.22) return ink;
    float joy=s.gaze.w;
    float dx=abs(a)-.397,dy=b+.025+.022*joy;
    float blush=saturate(1.-sq((dx-.098)*3.1)-sq((dy-.269)*5.5));
    ink=mix(ink,float3(255,142,96),blush*blush*(.66+.29*joy));
    float2 q(dx,dy);
    if (distance(q,float2(.087,.251))<.0205 || distance(q,float2(.17,.278))<.0205 ||
        distance(q,float2(.211,.236))<.0205) ink=ivory;
    float held=s.forward.w, open=(1.-s.down.w)*(1.-.36*joy);
    float jaw=s.speech.x, pinch=s.speech.y, attention=s.speech.z;
    float width=.102+.05*joy+.052*jaw-.052*pinch-.025*held;
    float u=clamp(a/width,-1.,1.);
    float curve=sqrt(max(0.,1.-u*u));
    float top=.181+(.03+.012*joy-.053*pinch-.022*jaw)*curve;
    float height=.022+.078*joy+.225*jaw+.07*held;
    float lower=top+curve*height;
    float smile=length(float2(a-width*u,b-clamp(b,top,lower)));
    float tongue=saturate((b-lower+height*(.42-.82*u*u))*72.);
    ink=mix(ink,mix(float3(53,25,36),float3(246,112,115),tongue),saturate((.025-smile)*65.));
    float arch=dy+.312+.046*attention-2.8*dx*dx;
    ink=mix(ink,float3(98,62,62),saturate(1.-abs(arch)*42.)*saturate(1.-sq(dx*9.6))*.68);
    float x=dx/(.212-.013*held);
    float y=(dy-dx*(.036-.13*joy-.06*held)-(.012+.042*joy)*(x*x-.5))/(.231+.035*held);
    float eye=x*x+sq(y/max(open,.07));
    ink=mix(ink,float3(113,69,55),clamp(1.72-eye,0.,.72)*.45);
    if (eye>1.) return ink;
    float3 white=float3(240,218,208)-float3(58,73,67)*(max(-y,0.)*.65+eye*.36);
    float px=x-sign(a)*gaze.x*.36+.086, py=y-gaze.y*.34+.063;
    float iris=(px*px*1.12+py*py*.81)*(1.-.23*held);
    float hx=px+.22*sign(a), hy=py+.27;
    float3 pupil=float3(25,18,25)+float3(109,69,41)*max(py,0.)*saturate(iris*2.)
        +ivory*(saturate(1.-(hx*hx+hy*hy)*19.)*1.8
               +saturate(1.-(sq(hx-.46*sign(a))+sq(hy-.63))*62.)*.65);
    // A warm limbal ring and upper eyelid shadow under the two catchlights.
    pupil+=float3(81,45,13)*band(iris,.56,.25)*saturate(py+.27);
    white*=1.-.17*saturate(-y*1.8);
    return mix(float3(54,31,31),mix(white,pupil,saturate((.84-iris)*11.)),
               saturate((.9-eye+y*.095)*7.)*saturate(open*2.));
}
float3 normalAt(float2 uv) {
    float d=1.-dot(uv,uv);
    if (d<0.) discard_fragment();
    return float3(uv,sqrt(max(0.,d)));
}
fragment Pixel sphere(Varying v [[stage_in]],constant Scene& s [[buffer(1)]],
                      constant uint& layer [[buffer(2)]]) {
    float3 n=normalAt(v.uv);
    if (layer==1) return {float4(pearl(n,s)/255.,1),.5+(s.face.z+s.face.w*n.z)/s.right.w};
    float rim=pow(1.-n.z,3.);
    float3 back=float3(56,68,92)+float3(86,98,128)*(rim+.37-.13*n.y)
        +float3(118,91,64)*max(n.x+n.y*.54,0.);
    return {float4(back,min(252.,183.+72.*rim))/255.,.5+(s.visor.z-s.visor.w*n.z)/s.right.w};
}
fragment Pixel reflection(Varying v [[stage_in]],constant Scene& s [[buffer(1)]]) {
    float3 n=normalAt(v.uv);
    float x=n.x,y=n.y,z=n.z,rim=pow(1.-z,3.),orb=s.accent.w;
    float3 cool(153,209,255), amber=mix(float3(255,187,128),s.accent.rgb,.18);
    float sky=max(-y*.68-x*.43,0.);
    float edging=band(z,.21,.083)*.53+band(z,.364,.031)*.45+rim*.55;
    float left=band(z,.61,.115)*band(x,-.648,.245)*max(-y,0.);
    float right=band(z,.475,.076)*band(x,.551,.256)*max(-y,0.);
    float flare=band(z,.47,.055)*band(x,.65,.1)*max(-y,0.);
    float opacity=rim*.43+sky*.055;
    float3 ink=cool*(opacity+left*2.98+sky*sky*.12)
        +ivory*(right*1.47+flare+edging*(.46-y*.31)+orb*.04)
        +amber*((.55*band(z,.275,.22)+.13)*pow(max(x,0.),3.))
        +s.accent.rgb*(orb*band(z,.51,.38)*.28);
    float window=band(z,.505,.092)*band(x,-.59,.3)*saturate(-y);
    ink+=cool*window*(.46+.25*sin(49.*z+4.*y))
        +ivory*band(z,.18,.039)*saturate(.46-y)
        +amber*band(z,.49,.18)*saturate(x*.72+y)*.39;
    return {float4(ink/255.,opacity),.5+(s.visor.z+s.visor.w*z)/s.right.w};
}

// Gather both sides of each axis. A locally flat slope cancels, a crease
// retains the nearby occluder. Depth is normalized to the full image width.
constant float2 taps[] = {{.009,0}, {0,.009}, {.015,.015}, {-.015,.015},
                          {.038,.014}, {-.014,.038}, {.032,.061}, {-.061,.032}};
kernel void lighting(texture2d<float,access::read> color [[texture(0)]],
                    depth2d<float,access::read> depth [[texture(1)]],
                    texture2d<float,access::write> output [[texture(2)]],
                    uint2 p [[thread_position_in_grid]]) {
    if (p.x>=output.get_width() || p.y>=output.get_height()) return;
    uint2 q=p*2;
    // The face lights are sometimes narrower than a final pixel.
    // Cover all four subsamples so a moving lamp never blinks in and out
    // just because it crossed the top-left tap.
    float4 codes = round(255.*float4(color.read(q).a,color.read(q+uint2(1,0)).a,
                                    color.read(q+uint2(0,1)).a,color.read(q+uint2(1,1)).a));
    if(all(codes==0.)) {output.write(float4(0),p);return;}
    float amber = dot(select(float4(0), float4(.25), codes==254.),float4(1));
    float mint = dot(select(float4(0), float4(.25), codes==253.),float4(1));
    float3 emission = amber*float3(1,.43,.07) + mint*float3(.09,1,.62);
    float z=depth.read(q);
    if(z==0.) {output.write(float4(emission,0),p);return;}
    float occlusion=0;
    for(uint i=0;i<8;++i){
        int2 offset=int2(round(taps[i]*float(output.get_width())))*2;
        float a=depth.read(uint2(int2(q)+offset))-z;
        float b=depth.read(uint2(int2(q)-offset))-z;
        float bias=.45*length(taps[i]);
        float h=clamp(a/bias,-1.,1.)+clamp(b/bias,-1.,1.);
        occlusion+=saturate(h)*saturate(1.25-max(a,b)*5.);
    }
    // Broad key light above the left shoulder. Check a fan of rays for
    // nearby blockers and soften the penumbra in the light-field filter.
    for(uint j=0;j<8;++j) {
        float h=float(j+1)*.011;
        float2 ray=float2(-.46+.23*cos(float(j)*2.4),-.8)*h;
        int2 offset=int2(round(ray*float(output.get_width())))*2;
        float dz=depth.read(uint2(int2(q)+offset))-z;
        occlusion+=.46*saturate((dz/h-.78)*2.)*saturate(1.42-dz*4.);
    }
    output.write(float4(emission,occlusion*.125),p);
}

// Filter the light field separately so contact shadows stay soft while the
// actual eyes, embroidery, type and silhouettes retain full resolution.
kernel void resolve(texture2d<float,access::read> color [[texture(0)]],
                    texture2d<float,access::sample> light [[texture(1)]],
                    texture2d<float,access::write> output [[texture(2)]],
                    uint2 p [[thread_position_in_grid]]) {
    if(p.x>=output.get_width() || p.y>=output.get_height()) return;
    float4 sum=0;
    for(uint i=0; i<4; ++i) {
        float4 c=color.read(p*2+uint2(i%2,i/2));
        if(c.a>=253./255.) c.a=1.;
        sum+=float4(c.rgb*c.a,c.a);
    }
    if(sum.a==0) {output.write(float4(0),p);return;}
    constexpr sampler linearFilter(coord::pixel,filter::linear,address::clamp_to_zero);
    float4 field=0;
    float radius=float(output.get_width())*.0055;
    for(int j=-2;j<=2;++j) for(int i=-2;i<=2;++i) {
        float weight=float((3-abs(i))*(3-abs(j)))/81.;
        field+=weight*light.sample(linearFilter,float2(p)+.5+float2(i,j)*radius);
    }
    float3 ink=sum.rgb/sum.a;
    ink*=1.-float3(.488,.56,.632)*field.a;
    ink+=field.rgb*.65*(1.-ink);
    output.write(float4(ink,sum.a*.25),p);
}
