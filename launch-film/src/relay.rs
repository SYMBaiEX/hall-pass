use super::*;
const NAMES: [&str; 6] = ["Kip", "Luma", "Byte", "Puff", "Sol", "Wisp"];
const LIGHT: [&str; 6] = [
    "#ffab74", "#90afff", "#65edcd", "#ffa282", "#ffe481", "#cfacff",
];
const FIRST: f32 = 46.25;
const CLICK: f32 = 43.57;
const STEP: f32 = 1.25;
static IDENT: LazyLock<Shader> = LazyLock::new(|| {
    Shader::sksl(concat!(
        include_str!("optics.sksl"),
        include_str!("ident.sksl")
    ))
});
const DOCK: f32 = 55.625;
const HUB: (f32, f32) = (960., 430.);
const CAST: f32 = 52.91;

fn handoff(t: f32) -> f32 {
    ease((t - CAST) / 0.26)
}

fn lockup(t: f32) -> f32 {
    ease((t - DOCK) / 0.86)
}

// A shared camera push. The squad drifts toward the horizon while Wisp
// moves into the foreground, keeping the same rig live through the hold.
fn recede(i: usize, t: f32) -> f32 {
    if i == 5 {
        0.
    } else {
        ease((t - 52.79 - 0.09 * (i as f32 - 2.).abs()) / 1.57)
    }
}
fn catch(i: usize) -> f32 {
    FIRST + STEP * i as f32
}
fn landing(i: usize, t: f32) -> (f32, f32, f32) {
    let u = i as f32;
    let phase = t * 2.3 + u * 1.82;
    let age = t - catch(i);
    let bob = 24. * phase.cos();
    let attack = ease((age + 0.06) / 0.20);
    let rebound = ease((age - 0.14) / 0.29);
    let settle = ease((age - 0.43) / 0.62);
    let z = ease((age + 1.) / 0.72) - ease((age - 0.27) / 0.65);
    let entry = ease((t - 44.95 - u * 0.112) / 0.93);
    let x = 960. + (u - 2.5) * 288.;
    let y = 637. + (u - 2.5).powi(2) * 5. + bob + 43. * attack - 110. * rebound
        + 67. * settle
        + 610. * (1. - entry);
    let w = 318. + 79. * z + 8. * phase.sin();
    if i < 5 {
        let retreat = recede(i, t);
        return (
            mix(x, 960., 0.36 * retreat),
            y + 260. * retreat,
            w * (1. - 0.67 * retreat),
        );
    }
    let follow = ease((t - 52.81) / 1.49);
    let push = lockup(t);
    (
        mix(x, 1446. + 13. * (t * 1.8).cos(), follow) + 81. * push,
        mix(y, 485. + 24. * phase.cos(), follow) - 42. * (push * PI).sin(),
        mix(w, 492., follow) + 239. * push,
    )
}
// Follow the actor through the compression, then release the light on the upswing.
fn path(t: f32) -> (f32, f32) {
    let s = (t - FIRST) / STEP;
    if s < 0. {
        // The pointer becomes the light. It skims the progress rail, rounds
        // the course planet, then arcs back into Kip's hands.
        let (x, y, w) = landing(0, FIRST);
        let cubic = |u: f32, a: f32, b: f32, c: f32, d: f32| {
            a * (1. - u).powi(3)
                + 3. * b * (1. - u).powi(2) * u
                + 3. * c * (1. - u) * u * u
                + d * u.powi(3)
        };
        if t < 44.91 {
            let u = unit((t - CLICK) / (44.91 - CLICK));
            return (
                cubic(u, 445., 650., 1722., 1380.),
                cubic(u, 871., 1020., 940., 483.),
            );
        }
        let u = unit((t - 44.91) / (FIRST - 44.91));
        return (
            cubic(u, 1380., 1038., 229., x),
            cubic(u, 483., 26., 38., y - w * 0.29),
        );
    }
    let k = (s.floor() as usize).min(5);
    let u = unit((t - catch(k) - 0.30) / (STEP - 0.30));
    let (x, y, size) = landing(k, t.min(catch(k) + 0.30));
    let (a, b, r) = if k < 5 {
        landing(k + 1, catch(k + 1))
    } else {
        (HUB.0, HUB.1, 0.)
    };
    let u = if k == 5 { ease(u) } else { u };
    (
        mix(x, a, u),
        mix(y - size * 0.29, b - r * 0.29, u)
            - (if k < 5 { 158. } else { 176. }) * 4. * u * (1. - u),
    )
}
pub(super) fn baton(t: f32) -> Svgr<'static> {
    if !(CLICK..54.24).contains(&t) {
        return svgr!(<g/>);
    }
    // Tuck the trail in on the first catch so it clears the title before
    // stretching out again on Kip's toss.
    let length = 0.59 - 0.30 * show(t, FIRST - 0.72, FIRST + 0.45);
    let trail=(0..48).map(|i|{
        let u=i as f32/48.;
        let then = t-u*length;
        let (x,y)=path(then);
        let jitter=12.*u*(i as f32*31.7+t*4.).sin();
        let light = LIGHT[(((then-FIRST)/STEP).max(0.) as usize).min(5)];
        svgr!(<circle cx={x+jitter} cy={y-jitter} r={0.8+4.4*(1.-u)} fill={light} opacity={0.92*(1.-u)*unit((then-CLICK)*4.)}/>)
    }).collect::<Vec<_>>();
    let (x, y) = path(t);
    let arrive = ease((t - 53.44) / 0.31);
    let split = ease((t - 53.75) / 0.49);
    let light = LIGHT[(((t - FIRST) / STEP).max(0.) as usize).min(5)];
    let glow = (1..26)
        .take(if handoff(t) < 1. { 25 } else { 0 })
        .map(|i| {
            let n = i as f32;
            svgr!(<circle cx={x} cy={y} r={n*5.4} opacity={0.13*(-n*0.131).exp()} fill={light}/>)
        })
        .collect::<Vec<_>>();
    svgr!(<g opacity={ease((t-CLICK)/0.29)*(1.-split)}>
        {trail}<g opacity={1.-handoff(t)}>{glow}</g>
        {nova(x,y,(1.16+0.15*(t*12.).sin()+arrive*0.45)*(1.-split),132.*t)}
    </g>)
}
fn ensemble(frame: &Frame) -> Svgr<'static> {
    let t = frame.seconds();
    let crew=(0..6).filter(|&i|recede(i,t)<1.).map(|i|{
        let (x,y,w)=landing(i,t);
        let age=t-catch(i);
        let pulse=ease(age/0.77);
        let salute=ease((t-52.8)/0.57);
        let arc=if i<5 {8.}else{-8.};
        let lean=if i==5 {-12.*salute+7.*ease((t-53.42)/0.88)+5.*lockup(t)}else{salute*(i as f32-2.5)*3.};
        let rot=4.*(t*2.5+i as f32).sin()+arc*(age*PI*2.).sin()*(-age.abs()*3.).exp()+lean;
        let star=show(t,catch(i)-0.14,catch(i)+1.13);
        let actor=if i==5 && t>=55. {
            // Pull focus onto the high-resolution portrait over the last
            // beat of the fold. Keep one layer opaque throughout so the
            // background never leaks through Wisp's face or cape.
            let matte=(t<DOCK).then(||mascot(0,t,x,y,w,rot));
            let coat=rim::lit_wisp(frame,x,y,w,rot,(1527.,485.,326.));
            svgr!(<g>
              <g opacity={ease((t-55.)/0.18)}>{coat}</g>
              <g opacity={ease((DOCK-t)/(DOCK-55.18))}>{matte}</g>
            </g>)
        } else {
            mascot((i+1)%6,t,x,y,w,rot)
        };
        svgr!(<g opacity={1.-recede(i,t)}>
           <circle cx={x} cy={y-89.} r={4.+159.*pulse} opacity={0.85*ease(age/0.08)*(1.-pulse)} fill="none" stroke={LIGHT[i]} stroke-width="3"/>
           {actor}
           <g opacity={star}>{sparks(age,x,y-88.,133.,17)}</g>
           <g opacity={show(t,45.81+i as f32*0.135,53.14)} transform={pose(x,960.-8.*star,1.+star/9.,0.)}>
              {middle(0.,0.,45.,NAMES[i],HAZE)}
              <g opacity={star}>
                 {middle(0.,0.,45.,NAMES[i],LIGHT[i])}
              </g>
           </g>
        </g>)
    }).collect::<Vec<_>>();
    let first = ease((t - 46.10) / 0.36);
    let leave = ease((t - 48.72) / 0.36);
    let second = ease((t - 49.02) / 0.46);
    let lift = ease((t - 50.16) / 0.53);
    let free = ease((t - 50.55) / 0.45);
    let last = ease((t - 52.68) / 0.51);
    svgr!(<g>
       <g opacity={first*(1.-leave)}>
          {middle(960.,267.+45.*(1.-first)-95.*leave,117.,"Who’s coming with you?",WHITE)}
       </g>
       <g opacity={second*(1.-last)}>
          {middle(960.,260.+109.*(1.-second)-64.*lift-44.*last,127.,"Try a lesson for free.",WHITE)}
          <g opacity={free}>{middle(960.,298.+10.*(1.-free)-44.*last,65.,"No account needed.",HAZE)}</g>
       </g>
       {crew}
    </g>)
}
impl<const RATE: usize> LaunchFilmVideo<RATE> {
    pub(super) fn relay(&self, frame: &Frame) -> Svgr<'static> {
        let t = frame.seconds();
        let stage = ensemble(frame);
        let fold = (t >= CAST).then(|| {
            let full = lockup(t);
            let spark = path(t);
            let layer = IDENT.draw(
                frame,
                ShaderUniforms::new()
                    .float("clock", t - 53.75)
                    .float("dock", full)
                    .float("handoff", handoff(t))
                    .float2("spark", spark.0, spark.1)
                    .float2("hub", HUB.0, HUB.1),
            );
            svgr!(<image href={layer.href()} width="1920" height="1080"/>)
        });
        let coda=(t>56.).then(||{
        let brand = ease((t - 56.31) / 0.32);
        let tagline = ease((t - 56.34) / 0.42);
        let link = ease((t - 56.42) / 0.52);
        svgr!(<g>
           <g opacity={brand} transform={pose(28.*(1.-brand),20.*(1.-brand),1.,0.)}>
             {word(430.,438.,162.,"Hall Pass",WHITE)}
           </g>
           <g opacity={tagline} transform={pose(0.,32.*(1.-tagline),1.,0.)}>
             <text x="210" y="586" font-family="Geist" font-weight="500" letter-spacing="-2" font-size="66" fill="#e5e4ec">"Your hall pass to knowledge."</text>
           </g>
           <g opacity={link}>
              <g transform={pose(210.,694.+35.*(1.-link),1.,0.)}>
                <rect y="-53" width="585" height="108" rx="54" fill="#fff"/>
                {word(45.,19.,50.,"hallpasslabs.com","#080808")}
                <path d="M482 0H533 M514 -19L533 0L514 19" fill="none" stroke="#111" stroke-linecap="round" stroke-linejoin="round" stroke-width="6"/>
              </g>
           </g>
        </g>)
    });
        svgr!(<g>{fold}{stage}{baton(t)}{coda}</g>)
    }
}
