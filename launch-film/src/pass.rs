use super::*;

// Same three planes as Art/Brand/HallPass.svg, with the original brand colors.
pub(super) fn mark(x: f32, y: f32, side: f32) -> Svgr<'static> {
    svgr!(<g transform={pose(x,y,side/896.,0.)}>
       <g transform="scale(0.8660254 1) translate(0 -526)">
        <path fill="#eff3f8" transform="matrix(1 -0.5 1 0.5 -448 224)" d="M0 0 V448 H448 V346 H102 V0 Z"/>
        <path fill="#c6d0df" transform="matrix(1 0.5 0 1 -464 248)" d="M0 0 H102 V173 H346 V0 H448 V448 H346 V275 H102 V448 H0 Z"/>
        <path fill="#8699b4" transform="matrix(1 -0.5 0 1 16 472)" fill-rule="evenodd" d="M0 0 H448 V275 H102 V448 H0 Z M102 102 V173 H346 V102 Z"/>
       </g>
    </g>)
}

fn cover(t: f32) -> Svgr<'static> {
    let wave = ease(t / 1.15);
    let glance = ease((t - 2.77) / 0.74);
    let depart = ease((t - 3.75) / 0.89);
    let px = 453. + 31. * (2.3 * t).sin() - 73. * glance + 71. * depart;
    let py = -12. + 31. * (2.6 * t).cos() - 50. * wave + 38. * glance - 94. * depart;
    let stamp = ease((t - 0.49) / 0.42);
    let a = unit((t - 1.03) / 0.84);
    svgr!(<g>
        {mark(-627.,-182.,91.)}
        {word(-554.,-156.,76.,"Hall Pass",WHITE)}
        {word(-657.,1.,126.,"Learn to code",WHITE)}
        {word(-657.,129.,126.,"with Wisp.",WHITE)}
        <g opacity={a}>
          <path d="M-380 154 Q-233 130 -52 146" stroke="#ffe38b" stroke-width="5" stroke-linecap="round" stroke-dasharray={format!("{} 500",a*330.)} fill="none"/>
          {nova(-380.+a*328.,153.-a*8.-9.*(a*PI).sin(),(a*PI).sin()*0.8,t*140.)}
        </g>
        <g opacity={stamp} transform={pose(-654.,222.+11.*(1.-stamp),1.,0.)}>
          {mono(0.,0.,32.,"INTERACTIVE LESSONS",WHITE)}
          <circle cx="411" cy="-11" r="4" fill="#999"/>
          {mono(452.,0.,32.,"MAC + WEB",WHITE)}
        </g>
        {orbit(452.,0.,222.,-t*1.9,40)}
        <g opacity={1.-depart}>{sparks(t,449.,-24.,267.,26)}</g>
        {mascot(0,t,px,py,565.+88.*wave+38.*(t*3.4).sin()-153.*depart,-9.+9.*(t*2.4).sin()+17.*glance-30.*depart)}
        {nova(277.,143.,0.82+0.16*(4.*t).cos(),15.*t)}
        {nova(640.,-126.,0.59+0.18*(5.*t).cos(),-12.*t)}
    </g>)
}

impl LaunchFilmVideo {
    fn example(&self, t: f32, frame: &Frame) -> Svgr<'static> {
        let strokes = |time: f32| ease((time - 5.34) / 1.15) + 23. * ease((time - 6.91) / 1.71);
        let draw = ease((t - 6.91) / 1.71);
        let burst = show(t, 8.14, 9.26);
        let layer = self.flower.draw(
            frame,
            ShaderUniforms::new()
                .float("clock", t)
                .float("angle", 15.)
                .float("circles", strokes(t))
                .float("exposure", strokes(t) - strokes(t - 1. / 30.))
                .float("guide", 0.)
                .float("measure", 0.)
                .float("burst", burst),
        );
        let press = show(t, 8.86, 9.56);
        let approach = ease((t - 8.06) / 1.04);
        let ripple = unit((t - 9.14) / 0.48);
        svgr!(<g>
          {mark(-627.,-185.,86.)}
          {mono(-555.,-170.,36.,"PYTHON   /   SAMPLE LESSON",WHITE)}
          {line(t-4.71,-657.,-17.,109.,"Draw a flower",WHITE)}
          {line(t-4.89,-657.,94.,109.,"with a loop.",WHITE)}
          <g transform={pose(-435.,197.,1.-0.067*press,0.)} opacity={ease((t-5.26)/0.51)}>
           <rect x="-218" y="-52" width="436" height="104" rx="52" fill="#fff"/>
           {word(-168.,16.,46.,"Start lesson","#0a0a0a")}
           <path d="M113 0 H160 M143 -17 L160 0 L143 17" stroke="#101010" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" fill="none"/>
          </g>
          <g transform={pose(452.,91.*(1.-draw),0.51+0.083*draw,0.)}>
             <image href={layer.href()} x="-500" y="-500" width="1000" height="1000"/>
          </g>
          <g opacity={burst}>{sparks(t,452.,0.,256.,28)}</g>
          <g opacity={show(t,8.,9.65)} transform={pose(297.-603.*approach,309.-103.*approach-108.*(approach*PI).sin(),1.-0.21*press,0.)}>
            <circle r={0.01+67.*ripple} opacity={1.-ripple} stroke="#fff" stroke-width="4" fill="none"/>
            <path d="M0 0 L4 58 L20 42 L34 67 L46 59 L32 36 L53 35Z" fill="#fff" stroke="#050505" stroke-width="4" stroke-linejoin="round"/>
          </g>
        </g>)
    }

    pub(super) fn ticket(&self, t: f32, frame: &Frame) -> Svgr<'static> {
        let cut = 30.;
        if t > 10.3 && (t - cut).abs() > 0.55 {
            return svgr!(<g/>);
        }
        let stock = self.paper.draw(
            frame,
            ShaderUniforms::new().float("clock", t).float("shadow", 0.),
        );
        let shade = self.paper.draw(
            frame,
            ShaderUniforms::new().float("clock", t).float("shadow", 1.),
        );
        let metal = svgr!(<g>
           <image href={shade.href()} x="-790" y="-380" width="1600" height="820"/>
           <image href={stock.href()} x="-800" y="-410" width="1600" height="820"/>
        </g>);
        if t > 10.3 {
            let delta = t - cut;
            let tilt = -11.;
            return svgr!(<g transform={pose(1380.-760.*delta,540.-5040.*delta,2.93,tilt)}>
             {metal}
             {mark(-148.,0.,258.)}
             <path d="M-630 0H-310 M14 0H123" stroke="#aaa" stroke-width="2" stroke-dasharray="11 7"/>
           </g>);
        }
        let land = ease(t / 1.24);
        let exit = ease((t - 9.34) / 0.54);
        // Spin the pass about its spine. The back bears the very lesson we enter.
        let turn = ease((t - 4.03) / 1.34);
        let profile = (turn * PI).cos().abs().max(0.008);
        let flip = Transform::scale((profile as f64, 1. - 0.99 * (exit as f64).powi(2)));
        let face = if turn < 0.5 {
            cover(t)
        } else {
            self.example(t, frame)
        };
        let zoom = 1.061 + 0.084 * land + 0.018 * (t * 0.94).sin()
            - 0.133 * (turn * PI).sin()
            - 0.23 * exit;
        let tilt = -7. + 5. * land + 1.7 * (t * 1.21).sin() + 5. * (turn * PI).sin() + 2. * turn;
        svgr!(<g opacity={1.-exit.powi(4)} transform={pose(960.-57.*exit,533.+13.*(t*2.05).sin()+41.*(1.-land),zoom,tilt)}>
            <g transform={flip}>{metal}{face}</g>
        </g>)
    }
}
