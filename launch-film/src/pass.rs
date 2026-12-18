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
    // A comet signs the pass. Its tip runs along the quadratic, below the p.
    let u = ease((t - 0.58) / 1.06);
    let x = -404. + 325. * u + 15. * u * u;
    let y = 149. - 38. * u + 23. * u * u;
    svgr!(<g>
        {mark(-612.,-171.,87.)}
        {word(-548.,-149.,65.,"Hall Pass",WHITE)}
        {word(-649.,-8.,113.,"Learn to code",WHITE)}
        {word(-649.,104.,113.,"with Wisp.",WHITE)}
        <g opacity={unit(u*10.)}>
          <path d="M-404 149 Q-241.5 130 -64 134" stroke="#ffdb98" stroke-width="5" stroke-linecap="round" stroke-dasharray={format!("{} 500",u*344.)} fill="none"/>
          {nova(x,y,(u*PI).sin().max(0.)*0.95,170.*u)}
        </g>
        <g transform="translate(-645 211)">
          {mono(0.,0.,28.,"INTERACTIVE LESSONS","#efeff3")}
          <path d="M353 -7h59 M402 -17l10 10-10 10" stroke="#d8d9df" stroke-width="2.5" fill="none"/>
          {mono(447.,0.,28.,"MAC + WEB","#efeff3")}
        </g>
    </g>)
}

impl LaunchFilmVideo {
    fn prism(&self, frame: &Frame, x: f32, y: f32, r: f32, travel: f32) -> Svgr<'static> {
        let ring = self.portal.draw(
            frame,
            ShaderUniforms::new()
                .float2("hub", x, y)
                .float("radius", r)
                .float("travel", travel),
        );
        svgr!(<image href={ring.href()} width="1920" height="1080"/>)
    }

    fn departure(&self, t: f32, frame: &Frame) -> Svgr<'static> {
        let land = ease(t / 1.29);
        let depart = ease((t - 3.52) / 1.36);
        let zoom = 1.029 + 0.068 * land + 0.019 * (t * 1.29).sin() - 0.31 * depart;
        let tilt = -5.6 + 4.5 * land + 1.63 * (t * 1.75).sin() + 16. * depart;
        let x = 960. - 373. * depart;
        let y = 426. + 11. * (t * 2.).sin() + 13. * (1. - land) + 117. * depart;
        // The engraved roundel, refracting glass and actor share one pivot
        // until lift-off. The camera then follows the glass instead of the pass.
        let a = tilt.to_radians();
        let unlock = ease((t - 3.5) / 1.01);
        let cx = mix(x + 432. * zoom * a.cos(), 960., unlock);
        let cy = mix(y + 432. * zoom * a.sin(), 519., unlock);
        let rush = ease((t - 3.87) / 1.76);
        let radius = 227. * mix(zoom, 1.22, unlock) + 1310. * rush * rush;
        let inlay = (t < 4.53).then(|| {
            let sheet = |shadow| {
                self.paper.draw(
                    frame,
                    ShaderUniforms::new()
                        .float("clock", t)
                        .float("shadow", shadow),
                )
            };
            let stock = sheet(0.);
            let shade = sheet(1.);
            svgr!(<g transform={pose(x,y,zoom,tilt)} opacity={1.-ease((t-3.71)/0.82)}>
              <image href={shade.href()} x="-793" y="-387" width="1600" height="820"/>
              <image href={stock.href()} x="-800" y="-410" width="1600" height="820"/>
              {cover(t)}
            </g>)
        });
        let dive = ease((t - 4.05) / 0.87);
        let flight = (t < 4.92).then(|| {
            let gaze = ease((t - 2.72) / 0.69) * (1. - unlock);
            let bank = (unlock * PI).sin();
            let px = cx
                + (19. * (t * 2.3).sin() - 33. * gaze + 98. * bank - 60. * (dive * PI).sin())
                    * (1. - dive);
            let py = cy
                + (25. * (t * 2.82).cos() - 43. * land + 32. * gaze + 106. * bank
                    - 72. * (dive * PI).sin())
                    * (1. - dive);
            let scale =
                (545. + 79. * land + 29. * (3.46 * t).sin() + 95. * unlock) * (1. - dive) + 6.;
            let spin = -7. + 9. * (t * 2.4).sin() + 15. * gaze + 23. * bank - 58. * dive;
            svgr!(<g opacity={1.-dive*dive}>
              {rim::lit_wisp(t,px,py,scale,spin,(cx,cy,radius))}
            </g>)
        });
        let tail = (t > 4.27).then(|| {
            // Carry Wisp's spark to the pen at the start of the first circle.
            let pulse = show(t, 4.27, 5.51);
            let pen = ease((t - 4.79) / 0.59);
            let x = mix(cx, 1368., pen);
            let y = mix(cy, 664., pen) - 108. * (PI * pen).sin();
            svgr!(<g opacity={pulse}>
                {glint(x,y,2.2-1.53*pen,[1.,0.39,0.79])}
                {nova(x,y,pulse*(1.42-0.99*pen),80.*t)}
                <g opacity={(1.-pen)*ease((t-4.57)/0.32)}>{sparks(t,cx,cy,180.+182.*ease((t-4.47)/0.85),13)}</g>
            </g>)
        });
        svgr!(<g>
            {inlay}
            <g opacity={1.-ease((t-4.98)/0.74)}>
                {self.prism(frame,cx,cy,radius,ease((t-3.58)/0.89))}
                {sparks(t,cx,cy,1.06*radius,25)}
            </g>
            {flight}
            {tail}
        </g>)
    }

    fn example(&self, t: f32, frame: &Frame) -> Svgr<'static> {
        let strokes = |time: f32| ease((time - 5.38) / 1.09) + 23. * ease((time - 6.91) / 1.71);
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
        let press = show(t, 8.86, 9.48);
        let approach = ease((t - 8.06) / 1.04);
        let ripple = unit((t - 9.12) / 0.48);
        let arrival = ease((t - 4.95) / 0.71);
        let exit = ease((t - 9.26) / 0.39);
        let x = 1368.;
        let y = 502. + 162. * (1. - draw);
        let s = 0.89 + 0.12 * draw - 0.06 * exit;
        svgr!(<g>
           <g transform={pose(-108.*exit+85.*(1.-arrival),0.,1.,0.)} opacity={arrival*(1.-exit)}>
            {mark(175.,260.,68.)}
            {mono(235.,272.,34.,"PYTHON   /   SAMPLE LESSON","#e4deef")}
            {line(t-5.13,142.,452.,115.,"Draw a flower",WHITE)}
            {line(t-5.29,142.,569.,115.,"with a loop.",WHITE)}
            <g transform={pose(358.,715.,1.-0.067*press,0.)} opacity={ease((t-5.62)/0.57)}>
             <rect x="-218" y="-52" width="436" height="104" rx="52" fill="#fff"/>
             {word(-168.,16.,46.,"Start lesson","#0a0a0a")}
             <path d="M113 0 H160 M143 -17 L160 0 L143 17" stroke="#101010" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" fill="none"/>
            </g>
            <g opacity={show(t,8.,9.65)} transform={pose(1150.-663.*approach,825.-108.*approach-139.*(approach*PI).sin(),1.-0.21*press,0.)}>
              <circle r={0.01+67.*ripple} opacity={1.-ripple} stroke="#fff" stroke-width="4" fill="none"/>
              <path d="M0 0 L4 58 L20 42 L34 67 L46 59 L32 36 L53 35Z" fill="#fff" stroke="#050505" stroke-width="4" stroke-linejoin="round"/>
            </g>
           </g>
           <g transform={pose(x,y,s,0.)} opacity={1.-ease((t-9.5)/0.74)}>
             <image href={layer.href()} x="-500" y="-500" width="1000" height="1000"/>
             <g opacity={burst}>{sparks(t,0.,0.,343.,32)}</g>
           </g>
        </g>)
    }

    pub(super) fn ticket(&self, t: f32, frame: &Frame) -> Svgr<'static> {
        if (29.11..30.64).contains(&t) {
            let r = 427. + 940. * ease((t - 29.34) / 1.15).powi(2);
            return svgr!(<g opacity={show(t,29.11,30.64)}>{self.prism(frame,960.,527.,r,0.71)}</g>);
        }
        if t > 10.3 {
            return svgr!(<g/>);
        }
        let first = (t < 5.72).then(|| self.departure(t, frame));
        let lesson = (t > 4.94).then(|| self.example(t, frame));
        svgr!(<g>{lesson}{first}</g>)
    }
}
