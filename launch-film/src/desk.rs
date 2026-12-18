// Six bars at 96 BPM. The same spark leads the eye from a subject to a line of code
// and finally to the middle book in each remaining range.
use super::*;

fn window<'a>(ctx: &FFramesContext<'a, '_>, file: &str, width: f32, height: f32) -> Svgr<'a> {
    let screen = ctx.get_image(file).expect("Hall Pass screen");
    svgr!(<g>
        <rect x="-8" y="-8" width={width+16.} height={height+16.} rx="15" stroke="#90877a" stroke-width="1" fill="#292827"/>
        <image href={screen.href()} width={width} height={height}/>
    </g>)
}

fn path_choice<'a>(t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let aim = ease((t - 32.26) / 1.12);
    let choose = ease((t - 32.80) / 0.77);
    let pulse = ease((t - 33.56) / 0.82);
    let up = ease((t - 34.24) / 0.87);
    let scale = 1.03 + (t - 30.) * 0.031 + 1.33 * aim;
    let x = mix(960. - 720. * scale, 157., aim) + 192. * aim * (1. - aim);
    let y = 262. - (t - 30.) * 16. - 502. * aim;
    let point_x = 451. - 265. * choose;
    let point_y = 374. - 38. * choose - 58. * (choose * PI).sin();
    let heading = 1. - ease((t - 32.05) / 0.42);
    svgr!(<g transform={Transform::translate(0.,-2160.*up)} opacity={1.-up}>
       <g transform={pose(x,y,scale,(t-31.)*0.48*(1.-aim))}>
          {window(ctx,"web-dashboard.png",1440.,900.)}
          <g opacity={aim}>
              <rect x="10" y="316" width={1.+204.*choose} height="38" rx="10" fill="#ffc571" fill-opacity=".13" stroke="#ffc571" stroke-width="1"/>
              <circle cx="186" cy="336" r={1.+56.*pulse} opacity={1.-pulse} stroke="#ffda84" stroke-width="1.5" fill="none"/>
              {nova(point_x,point_y,0.28+0.08*(t*7.).sin(),26.*t)}
          </g>
       </g>
       <g opacity={heading}>
           {mono(770.,72.,31.,"HALL PASS ON THE WEB",SUN)}
           {middle(960.,185.-40.*(1.-heading),100.,"Where else can a loop take you?",WHITE)}
       </g>
    </g>)
}

// Complete the stub in the actual exercise. Preserve its inclusive lower and
// exclusive upper bound, returning the indices checked in order.
fn solution(t: f32) -> Svgr<'static> {
    let lines = [
        "while lo < hi:",
        "    m = (lo + hi) // 2",
        "    trace.append(m)",
        "    if values[m] == target:",
        "        break",
        "    if values[m] < target:",
        "        lo = m + 1",
        "    else:",
        "        hi = m",
        "return trace",
    ];
    let row = (t - 36.89) * 5.8;
    let text=lines.iter().enumerate().map(|(i,body)| {
        let n=i as f32;
        let y=323.+21.*n;
        let letters=(unit(row-n)*body.len() as f32).round() as usize;
        let active=row>=n && row<n+1.;
        let cursor=active.then(||svgr!(<rect x={875.+8.4*letters as f32} y={y-13.} width="0.95" height="17" fill="#ffe2a2"/>));
        svgr!(<g opacity={unit((row-n)*6.)}>
            {mono(809.-if i>=6{8.4}else{0.},y,14.,&format!("{}",4+i),HAZE)}
            {mono(875.,y,14.,&body[..letters],if i==0 || i==1 {SUN}else{WHITE})}
            {cursor}
        </g>)
    }).collect::<Vec<_>>();
    svgr!(<g opacity={ease((t-36.73)/0.16)}>
       <rect x="798" y="312" width="475" height="239" fill="#0d0d0d"/>
       <path d="M841,312 V521 M858,312 V521 M875,330 V500 M892,330 V500" stroke="#232323" stroke-width=".8" fill="none" />
       {text}
    </g>)
}

fn exercise<'a>(t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let enter = ease((t - 34.24) / 0.87);
    let zoom = ease((t - 36.80) / 0.94);
    let rise = ease((t - 39.13) / 0.84);
    let scale = 1.09 + (t - 35.) * 0.027 + 2.24 * zoom;
    let x = mix(960. - 660. * scale, 960. - 1033. * scale, zoom);
    let y = 251. - 17. * (t - 35.) - 972. * zoom;
    let alpha = ease((t - 37.53) / 0.38);
    let mark = ease((t - 37.83) / 0.79);
    let heading = show(t, 34.78, 36.94);
    svgr!(<g transform={Transform::translate(0.,1510.*(1.-enter)-64.*rise)} opacity={1.-rise}>
      <g transform={pose(x,y,scale,0.)}>
         {window(ctx,"code.png",1320.,890.)}
         {solution(t)}
         <g opacity={alpha}>
             <rect x="871" y="331" width={1.+208.*mark} height="18" rx="2" fill="#ffbf61" opacity=".15"/>
             {nova(873.+209.*mark,349.,0.221,53.*t)}
         </g>
      </g>
      <g opacity={heading}>{mono(805.,72.,31.,"HALL PASS ON MAC",SUN)}{middle(960.,185.-39.*zoom,100.,"Try the school library.",WHITE)}</g>
    </g>)
}

fn book(t: f32, i: i32) -> Svgr<'static> {
    // The shelf is sorted by volume number. Probe 8, then 12, then 10.
    let q = i as f32;
    let x = 960. + (q - 8.) * 104.;
    let group = if i <= 8 {
        40.98
    } else if i >= 12 {
        42.22
    } else if i != 10 {
        43.46
    } else {
        99.
    };
    let drop = ease((t - group) / 0.52);
    let arrival = ease((t - 39.25 - 0.025 * q) / 0.61);
    let chosen = match i {
        8 => 40.625,
        12 => 41.875,
        10 => 43.125,
        _ => 99.,
    };
    let lift = ease((t - chosen + 0.21) / 0.36) * (1. - drop);
    let won = if i == 10 {
        ease((t - 43.21) / 0.77)
    } else {
        0.
    };
    let h = 382. + (q * 2.65).sin() * 27.;
    let y = 827. + 302. * (1. - arrival) - 39. * lift - 22. * won;
    let tint = ["#8d5141", "#245e60", "#86613c", "#704257", "#415e6b"][i as usize % 5];
    let foil = if won > 0.45 { "#603713" } else { "#ffe7c1" };
    let bands=[-h+41.,-h+51.,-56.,-46.].into_iter().map(|yy|
       svgr!(<path transform={Transform::translate(0.,yy)} d="M-43,0 Q0,5 43,0" fill="none" stroke="#ffe4a8" stroke-width="2.7" opacity=".74"/>)
    ).collect::<Vec<_>>();
    svgr!(<g transform={pose(x,y,1.+0.145*won,-2.8*won)} opacity={arrival*(1.-drop*0.81)}>
        <rect x="-48" y={-h} width="96" height={h} rx="10" fill={tint} stroke="#a79d90" stroke-width="1"/>
        <rect x="-48" y={-h} width="96" height={h} rx="10" opacity={lift} fill="#e7a555"/>
        <rect x="-48" y={-h} width="96" height={h} rx="10" fill="url(#cloth)"/>
        {bands}
        {middle(0.,-h+130.,48.,&i.to_string(),foil)}
        <g transform={pose(0.,-122.,0.86,0.)}>
            <path d="M-25,0 Q0,-6 0,-27 Q0,-6 25,0 Q0,6 0,27 Q0,6 -25,0Z" fill={foil} opacity=".85"/>
            <circle r="33" fill="none" stroke={foil} stroke-width="1.5" opacity=".54"/>
        </g>
    </g>)
}

fn shelf(t: f32) -> Svgr<'static> {
    let first = ease((t - 39.51) / 0.59);
    let a = ease((t - 41.07) / 0.805);
    let b = ease((t - 42.32) / 0.805);
    let won = ease((t - 43.13) / 0.54);
    let px = 960. + 416. * a - 208. * b - 19. * won;
    let py = 386. - 64. * (PI * (a + b)).sin().abs() - 22. * won;
    let books = (1..=15).map(|i| book(t, i)).collect::<Vec<_>>();
    let burst = (0..18)
        .map(|i| {
            let f = i as f32;
            let u = unit((t - 43.21 - 0.01 * f) / (0.69 + 0.3 * (1. + f.cos())));
            let angle = f * 2.4;
            let r = 24. + (140. + 94. * (0.74 * f).sin()) * (1. - (1. - u).powi(2));
            let x = 1155. + r * angle.cos();
            let y = 488. + r * angle.sin() * 0.72 + 118. * u * u;
            nova(x, y, 0.37 * (PI * u).sin().max(0.), f + 130. * u)
        })
        .collect::<Vec<_>>();
    svgr!(<g>
        <defs>
           <linearGradient id="cloth" x1="0%" x2="100%" y1="0%" y2="0%">
              <stop offset="0%" stop-color="#0d0714" stop-opacity=".61"/>
              <stop offset="20%" stop-color="#ffdeac" stop-opacity=".08"/>
              <stop offset="34%" stop-color="#fff1d0" stop-opacity=".21"/>
              <stop offset="74%" stop-color="#5c3c38" stop-opacity=".1"/>
              <stop offset="100%" stop-color="#0d0714" stop-opacity=".62"/>
           </linearGradient>
        </defs>
        <g opacity={first}>
           {mono(804.,111.,40.,"BINARY SEARCH",SUN)}
           <g opacity={1.-ease((t-42.97)/0.29)}>{middle(960.,223.+27.*(1.-first)-32.*won,91.,"Find volume 10.",WHITE)}</g>
           <g opacity={ease((t-43.26)/0.26)}>{middle(960.,223.+32.*(1.-won),91.,"Found in three steps.",WHITE)}</g>
           <rect x="143" y="839" width="1634" height="5" rx="2" fill="#a78459" opacity=".72"/>
        </g>
        {books}
        {burst}
        <g opacity={first}>
           {nova(px,py,0.84+0.18*(t*9.).cos(),162.*t)}
           {sparks(t,px,py,41.,6)}
           {trace(t)}
        </g>
    </g>)
}

fn trace(t: f32) -> Svgr<'static> {
    let steps=[8,12,10].into_iter().enumerate().map(|(i,n)|{
        let a=ease((t-40.46-1.25*i as f32)/0.38);
        let arrow=(i>0).then(||svgr!(<g transform={pose(-94.,0.,a,0.)}>
            <path d="M-27,0 H27 M11,-12 L27,0 L11,12" stroke="#85796c" fill="none" stroke-width="4.5" stroke-linecap="round"/>
        </g>));
        svgr!(<g transform={Transform::translate(772.+188.*i as f32,929.+14.*(1.-a))} opacity={a}>
            {arrow}
            {middle(0.,23.,62.,&n.to_string(),if i==2{SUN}else{WHITE})}
        </g>)
    }).collect::<Vec<_>>();
    svgr!(<g>{steps}</g>)
}

pub(super) fn stage<'a>(t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let intro = (t < 35.11).then(|| path_choice(t, ctx));
    let mac = (34.24..39.97).contains(&t).then(|| exercise(t, ctx));
    let library = (t >= 39.11).then(|| shelf(t));
    svgr!(<g>{intro}{mac}{library}</g>)
}
