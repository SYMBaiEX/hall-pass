use super::*;
const FIRST: f32 = 46.25;
const STEP: f32 = 1.25;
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
    let go = ease((t - 53.43 - (u - 2.5).abs() * 0.114) / 1.20);
    let x = 960. + (u - 2.5) * 288. * (1. - go * 0.41);
    let y = 719. + (u - 2.5).powi(2) * 8. + bob + 43. * attack - 110. * rebound
        + 67. * settle
        + 610. * (1. - entry)
        + 117. * (go * PI).sin()
        - 1200. * go;
    (x, y, 318. + 79. * z + 8. * phase.sin() + 98. * go)
}
// Follow the actor through the compression, then release the light on the upswing.
fn path(t: f32) -> (f32, f32) {
    let s = (t - FIRST) / STEP;
    if s < 0. {
        let u = unit(1. + s);
        let (x, y, size) = landing(0, FIRST);
        return (
            mix(590., x, u),
            mix(1050., y - size * 0.29, u) - 515. * (u * PI).sin(),
        );
    }
    let k = (s.floor() as usize).min(5);
    let u = unit((t - catch(k) - 0.30) / (STEP - 0.30));
    let (x, y, size) = landing(k, t.min(catch(k) + 0.30));
    let (a, b, r) = if k < 5 {
        landing(k + 1, catch(k + 1))
    } else {
        (960., 467., 0.)
    };
    (
        mix(x, a, u),
        mix(y - size * 0.29, b - r * 0.29, u)
            - (if k < 5 { 158. } else { 176. }) * 4. * u * (1. - u),
    )
}
fn baton(t: f32) -> Svgr<'static> {
    let trail=(0..48).map(|i|{
        let u=i as f32/48.;
        let (x,y)=path(t-u*0.59);
        let jitter=12.*u*(i as f32*31.7+t*4.).sin();
        svgr!(<circle cx={x+jitter} cy={y-jitter} r={0.8+4.4*(1.-u)} fill="#ffd994" opacity={0.8*(1.-u)}/>)
    }).collect::<Vec<_>>();
    let (x, y) = path(t);
    let arrive = ease((t - 53.47) / 0.71);
    let glow=(1..26).map(|i|{
        let n=i as f32;
        svgr!(<circle cx={x} cy={y} r={(1.+arrive*2.8)*n*5.4} opacity={0.14*(-n*0.131).exp()} fill="#ffb24f"/>)
    }).collect::<Vec<_>>();
    svgr!(<g opacity={1.-ease((t-54.54)/0.50)}>
        {trail}{glow}{nova(x,y,1.16+0.15*(t*12.).sin()+arrive*3.,132.*t)}
    </g>)
}
fn ensemble(t: f32) -> Svgr<'static> {
    let crew=(0..6).map(|i|{
        let (x,y,w)=landing(i,t);
        let age=t-catch(i);
        let pulse=ease(age/0.77);
        let salute=ease((t-53.24)/0.6);
        let arc=if i<5 {8.}else{-8.};
        let rot=4.*(t*2.5+i as f32).sin()+arc*(age*PI*2.).sin()*(-age.abs()*3.).exp()+salute*(i as f32-2.5)*7.;
        let star=show(t,catch(i)-0.14,catch(i)+1.13);
        svgr!(<g>
           <circle cx={x} cy={y-89.} r={4.+159.*pulse} opacity={0.85*(1.-pulse)} fill="none" stroke="#ffd98f" stroke-width="3"/>
           {mascot((i+1)%6,t,x,y,w,rot)}
           <g opacity={star}>{sparks(age,x,y-88.,133.,17)}</g>
        </g>)
    }).collect::<Vec<_>>();
    let first = ease((t - 45.58) / 0.77);
    let second = ease((t - 48.71) / 0.83);
    let last = ease((t - 52.75) / 0.70);
    svgr!(<g>
       <g opacity={first*(1.-last)}>
          {middle(960.,278.+45.*(1.-first)-81.*second-44.*last,124.,"One good question",WHITE)}
          <g opacity={second}>{middle(960.,327.+45.*(1.-second)-44.*last,124.,"can take you anywhere.",SUN)}</g>
       </g>
       {crew}{baton(t)}
    </g>)
}
impl LaunchFilmVideo {
    pub(super) fn relay<'a>(&self, t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let stage = (t < 55.12).then(|| ensemble(t));
        let logo = ctx.get_image("HallPass.png").expect("brand");
        let enter = ease((t - 54.12) / 1.08);
        let full = ease((t - 55.24) / 0.94);
        let brand = ease((t - 55.95) / 0.61);
        let link = ease((t - 56.86) / 0.71);
        let coda=(t>54.).then(||{
        let orb=ease((t-55.18)/1.58);
        let finale=(t>55.18).then(||mascot(0,t,2237.-734.*orb+30.*(t*2.).cos(),
                505.+36.*(t*2.25).sin()-190.*(orb*PI).sin(),742.,-21.*(1.-orb)+6.*(t*2.45).cos()));
        svgr!(<g>
           <g opacity={enter} transform={pose(960.-656.*full,469.-86.*full,0.7+0.70*enter-0.54*full,27.*(1.-enter))}>
              <image href={logo.href()} x="-111" y="-111" width="222" height="222"/>
           </g>
           <g opacity={brand} transform={pose(0.,45.*(1.-brand),1.,0.)}>
             {word(449.,444.,173.,"Hall Pass",WHITE)}
             <text x="210" y="606" font-family="Alegreya" font-size="75" fill="#ffcf89">"Your hall pass to knowledge."</text>
           </g>
           <g opacity={link}>
              {mono(215.,751.+35.*(1.-link),50.,"hallpasslabs.com",WHITE)}
           </g>
           <g opacity={orb}>{orbit(1500.,500.,329.,(t-55.)*1.54,56)}{sparks(t,1460.,505.,392.,24)}</g>
           {finale}
        </g>)
    });
        svgr!(<g>{stage}{coda}</g>)
    }
}
