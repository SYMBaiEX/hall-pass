use super::*;

fn mac<'a>(t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let screen = ctx.get_image("code.png").expect("editor");
    let zoom = ease((t - 14.27) / 1.62);
    let enter = ease((t - 11.91) / 0.86);
    let size = 1.03 + 0.034 * (t - 12.) + 0.79 * zoom;
    let x = 960. - size * mix(660., 780., zoom);
    let y = 221. + 252. * (1. - enter) - 550. * zoom - 11. * (t - 12.);
    let tilt = -3. * (1. - enter) + 0.72 * (t - 13.) * (1. - zoom);
    let cursor = ease((t - 15.43) / 1.26);
    let ping = ease((t - 16.77) / 0.96);
    svgr!(<g>
      <g opacity={1.-zoom}>
        {middle(960.,151.+36.*(1.-enter),102.,"Code offline on your Mac.",WHITE)}
      </g>
      <g transform={pose(x,y,size,tilt)}>
        <rect x="-6" y="-6" width="1332" height="902" rx="9" stroke="#938d84" stroke-width="1" fill="#242324"/>
        <image href={screen.href()} width="1320" height="890"/>
        <g opacity={zoom}>
          <circle cx="861" cy="666" r={1.+84.*ping} fill="none" stroke="#ffd294" stroke-width="3" opacity={1.-ping}/>
          <g transform={pose(1045.-184.*cursor,420.+246.*cursor,1.1-0.19*(PI*ping).sin(),-10.)}>
            <path d="M0,0 L0,26 L7,20 L11,31 L16,28 L11,18 L21,18 Z" fill="#ffc376" stroke="#0f0e10" stroke-width="1.5"/>
          </g>
        </g>
      </g>
    </g>)
}

fn browser<'a>(t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let screen = ctx.get_image("web-dashboard.png").expect("dashboard");
    let pan = ease((t - 20.2) / 1.31);
    let size = 1.04 + 0.037 * (t - 18.) + 0.56 * pan;
    let x = mix(960. - 720. * size, 746., pan);
    let y = 214. - 76. * pan - 19. * (t - 18.);
    let count = (919. * ease((t - 20.73) / 1.04)).round() as u32;
    let theta = (t - 18.) * 2.1;
    svgr!(<g>
      <g opacity={show(t,18.23,20.62)}>{middle(960.,139.,93.,"Keep going in your browser.",WHITE)}</g>
      <g transform={pose(x,y,size,-0.89*(1.-pan))}>
        <rect x="-6" y="-6" width="1452" height="912" rx="9" stroke="#938d84" stroke-width="1" fill="#242324"/>
        <image href={screen.href()} width="1440" height="900"/>
        <g transform={pose(901.,284.,1.,-20.)}>
            <circle cx={125.*theta.cos()} cy={25.*theta.sin()} r="5" fill="#ffcf80"/>
        </g>
      </g>
      <g opacity={show(t,20.79,23.50)} transform={pose(-89.*(1.-pan),0.,1.,0.)}>
        {word(122.,354.,163.,&format!("{count}"),SUN)}
        {word(126.,452.,94.,"lessons",WHITE)}
        {line(t-21.47,126.,597.,84.,"across eight",HAZE)}
        {line(t-21.61,126.,692.,84.,"paths.",WHITE)}
        {mono(132.,808.,34.,"HALL PASS CLOUD",SUN)}
      </g>
    </g>)
}

fn guide(t: f32) -> Svgr<'static> {
    let a = ease((t - 23.55) / 0.96);
    let out = ease((t - 29.23) / 0.58);
    let b = ease((t - 25.93) / 0.71);
    let c = ease((t - 27.18) / 0.67);
    let x = 466. + 19. * (2. * t).sin();
    let y = 528. + 31. * (2.4 * t).cos();
    svgr!(<g opacity={a*(1.-out)} transform={pose(160.*(1.-a)-330.*out,0.,1.,0.)}>
       {orbit(452.,538.,337.,t*1.44,40)}
       {sparks(t,452.,538.,340.,24)}
       {mascot(0,t,x,y,805.,6.*(t*2.6).sin())}
       {line(t-23.94,856.,333.,102.,"What should I",WHITE)}
       {line(t-24.11,856.,447.,102.,"study next?",WHITE)}
       <g opacity={b} transform={Transform::translate(0.,47.*(1.-b))}>
         {word(856.,601.,100.,"Ask Wisp.",SUN)}
       </g>
       <g opacity={c} transform={pose(860.,687.+42.*(1.-c),1.,0.)}>
         <rect width="915" height="165" rx="28" fill="#17161a" stroke="#736352" stroke-width="2"/>
         {mono(37.,59.,27.,"NEXT LESSON",SUN)}
         {word(36.,121.,48.,"Arithmetic as a Model of Change",WHITE)}
         <g transform={Transform::translate(850.+6.*(t*6.).cos(),84.)}>
           <path d="M-14,0 H14 M2,-12 L14,0 L2,12" stroke="#ffc376" stroke-width="4" fill="none"/>
         </g>
       </g>
    </g>)
}
fn cast(t: f32) -> Svgr<'static> {
    let exit = ease((t - 33.23) / 0.76);
    let people = ["Wisp", "Kip", "Luma", "Byte", "Puff", "Sol"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| {
            let q = i as f32;
            let a = ease((t - 29.68 - q * 0.108) / 0.65);
            let phase = t * 2.48 + q * 1.31;
            let dx = (q - 2.5) * 293.;
            let x = 960. + dx * (1. - exit);
            let y = 535. + 33. * phase.cos() + 85. * (dx / 745.).powi(2);
            let size = (364. + 21. * phase.sin()) * (1. - 0.58 * exit);
            svgr!(<g opacity={a} transform={pose(x,mix(y,540.,exit)+160.*(1.-a),1.,0.)}>
          {mascot(i,t,0.,0.,size,phase.sin()*6.+exit*dx*0.14)}
          <g opacity={1.-exit}>{middle(0.,224.,41.,name,WHITE)}</g>
        </g>)
        })
        .collect::<Vec<_>>();
    svgr!(<g>
        <g opacity={show(t,29.72,33.59)}>{middle(960.,233.,115.,"Choose your guide.",WHITE)}</g>
        {sparks(t,960.,548.,792.,52)}
        {people}
        {nova(960.,540.,(1.-exit)*exit*7.,120.*exit)}
    </g>)
}
fn closing<'a>(t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let logo = ctx.get_image("HallPass.png").expect("logo");
    let a = ease((t - 34.) / 0.74);
    let day = ease((t - 34.67) / 0.6);
    let link = ease((t - 35.34) / 0.52);
    let push = 1. + (t - 35.) * 0.013;
    svgr!(<g transform={pose(960.,470.,push,0.)}>
        {sparks(t,0.,0.,664.,32)}
        <g transform={pose(0.,0.,1.35-0.35*a,0.)}>
            <image href={logo.href()} x="-111" y="-370" width="222" height="222"/>
            {middle(0.,12.,167.,"Hall Pass",WHITE)}
        </g>
        <g opacity={day} transform={Transform::translate(0.,35.*(1.-day))}>{middle(0.,116.,61.,"Draw your first flower.",SUN)}</g>
        <g opacity={link} transform={Transform::translate(0.,35.*(1.-link))}>{middle(0.,231.,52.,"hallpasslabs.com",WHITE)}</g>
    </g>)
}

pub(super) fn stage<'a>(t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let slide = ease((t - 17.48) / 1.05);
    let retreat = ease((t - 23.36) / 0.84);
    let code = (t < 18.54).then(|| mac(t, ctx));
    let web = (17.48..24.2).contains(&t).then(|| browser(t, ctx));
    let ask = (23.55..29.81).contains(&t).then(|| guide(t));
    let crew = (29.81..34.).contains(&t).then(|| cast(t));
    let end = (t >= 34.).then(|| closing(t, ctx));
    svgr!(<g>
        <g opacity={1.-slide} transform={Transform::translate(-1710.*slide,0.)}>{code}</g>
        <g opacity={slide*(1.-retreat)} transform={Transform::translate(1650.*(1.-slide)-1510.*retreat,0.)}>{web}</g>
        {ask}{crew}{end}
    </g>)
}
