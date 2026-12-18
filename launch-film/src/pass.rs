use super::*;
const INK: &str = "#1b2426";
fn handwriting(t: f32) -> Svgr<'static> {
    // One continuous graphite stroke per letter. The nib lifts between strokes.
    let letters = [
        (
            "M0,58Q9,24 9,4M-2,10C50,-19 49,27 9,27Q16,30 37,59",
            0.14,
            0.32,
        ),
        (
            "M59,22C33,25 39,73 60,55Q78,30 61,23Q54,26 77,34",
            0.54,
            0.21,
        ),
        (
            "M98,22C72,25 78,73 99,55Q117,30 100,23Q93,26 116,34",
            0.77,
            0.20,
        ),
        (
            "M120,23L115,57Q140,-9 136,55Q163,-8 158,47Q158,62 174,49",
            1.04,
            0.33,
        ),
        ("M193,14L208,3L203,56M191,56L216,56", 1.41, 0.16),
        (
            "M225,19C232,-12 279,4 228,47L220,58Q232,52 259,56",
            1.58,
            0.21,
        ),
    ];
    let script = letters
        .iter()
        .filter(|(_, at, _)| t > *at)
        .map(|(path, at, len)| {
            let u = unit((t - at) / len);
            svgr!(<path d={*path} stroke-dasharray={format!("{} 300",u*207.)}/>)
        })
        .collect::<Vec<_>>();
    svgr!(<g transform={pose(-367.,12.,1.,-2.)} stroke={INK} stroke-linecap="round" fill="none" stroke-width="5" stroke-linejoin="round">
        {script}
    </g>)
}
fn chalk(t: f32) -> Svgr<'static> {
    let a = t * 0.13;
    svgr!(<g opacity=".53" transform={pose(960.,540.,1.+0.022*t,-7.+a)}>
    <g stroke="#f3dfb0" fill="none" stroke-width="3" opacity=".8">
      <path d="M-1040,-84L-750,-412L-470,-84Z M-751,-412V-85H-722V-110H-751 M-791,-366Q-751,-334 -711,-366 M-420,326 Q-512,304 -631,438 T-1122,322 M-420,396 Q-512,374 -631,508 T-1122,392" />
      <circle cx="760" cy="312" r="244"/><circle cx="760" cy="312" r="252"/>
      <path d="M449,312H1032 M760,50V600 M760,312L930,128 M820,312Q822,284 801,267" />
      <path d="M-240,-410 C100,-555 230,-300 801,-469 M788,-479L808,-471L795,-452" stroke-dasharray="10 8"/>
    </g>
    <g opacity=".73">
     {mono(-714.,-380.,44.,"x + y = 12",WHITE)}
     {mono(-230.,430.,45.,"circle(100)",WHITE)}
     {mono(801.,286.,38.,"x",WHITE)}
    </g>
 </g>)
}
impl LaunchFilmVideo {
    pub(super) fn ticket<'a>(
        &self,
        t: f32,
        ctx: &FFramesContext<'a, '_>,
        frame: &Frame,
    ) -> Svgr<'a> {
        let start = t < 5.;
        let at = if t < 38. { 30. } else { 45. };
        if !start && (t - at).abs() > 0.65 {
            return svgr!(<g/>);
        }
        let picture = ctx.get_image("HallPass-Ink.png").expect("brand");
        let paper = self.paper.draw(
            frame,
            ShaderUniforms::new().float("clock", t).float("shadow", 0.),
        );
        let shadow = self.paper.draw(
            frame,
            ShaderUniforms::new().float("clock", t).float("shadow", 1.),
        );
        let reveal = ease((t - 1.72) / 0.34);
        let bounce = ease((t - 2.06) / 0.29);
        let punch = ease((t - 3.6) / 1.37);
        let land = ease(t / 1.25);
        // Pass the reverse side of the ticket across the lens between destinations.
        if !start {
            let delta = t - at;
            let slope = if at == 30. { -12. } else { 12. };
            return svgr!(<g transform={pose(1080.-740.*delta,540.-4680.*delta,2.99,slope)}>
           <image href={shadow.href()} x="-805" y="-371" width="1600" height="820"/>
           <image href={paper.href()} x="-800" y="-410" width="1600" height="820"/>
           <rect x="-642" y="-252" width="965" height="504" rx="9" stroke={INK} stroke-width="3" fill="none"/>
           <image href={picture.href()} x="-239" y="-115" width="230" height="230"/>
           <path d="M-642,0H-285 M46,0H323" fill="none" stroke={INK} stroke-width="3" stroke-dasharray="12 6"/>
           {nova(98.,-110.,0.72,0.)}
        </g>);
        }
        let before = (t < 4.52).then(|| {
            let board = self.board.draw(frame, ShaderUniforms::new());
            svgr!(<g opacity={1.-ease((t-3.36)/1.05)}>
          <image href={board.href()} width="1920" height="1080"/>
          {chalk(t)}
          {sparks(t,920.,510.,1030.,38)}
       </g>)
        });
        let scale =
            0.91 + 0.13 * land + 0.016 * t - 0.038 * (reveal - bounce) + 33. * punch.powi(4);
        let tilt = -11. + 6. * land + 2. * (t * 1.31).sin() + 6. * punch;
        let x = 935. + 26. * land - 510. * scale * tilt.to_radians().cos() * ease(punch * 1.65);
        let y = 625. - 79. * land + 14. * (1.8 * t).sin()
            - 510. * scale * tilt.to_radians().sin() * ease(punch * 1.65);
        let entrance = 1. - ease((t - 4.66) / 0.30);
        // Wisp dives through the punched stub. The camera follows through the hole.
        let dive = ease((t - 3.03) / 0.84);
        let lift = ease((t - 0.05) / 1.75);
        let tuck = ease((t - 3.53) / 0.34);
        let flash = show(t, 3.25, 4.25);
        let usher = (t < 3.86).then(|| {
            let px = mix(423. + 88. * lift + 34. * (t * 2.8).cos(), 510., dive);
            let py = mix(-347. + 110. * lift + 28. * (t * 2.61).sin(), 0., dive);
            let size = 408. - 373. * dive;
            svgr!(<g opacity={1.-tuck}>
          {sparks(t,px,py,172.-125.*dive,14)}
          {mascot(0,t,px,py,size,-10.+11.*(t*2.4).cos()+115.*dive)}
        </g>)
        });
        let seal = svgr!(<g transform={pose(-33.,145.,1.+1.35*(1.-reveal)+0.055*(reveal-bounce),-6.+(1.-reveal)*11.)} opacity={reveal}>
        <rect x="-220" y="-67" width="440" height="144" rx="13" fill="none" stroke="#be431f" stroke-width="6"/>
        <rect x="-209" y="-56" width="418" height="122" rx="6" fill="none" stroke="#be431f" stroke-width="2"/>
        {middle(0.,29.,77.,"Anywhere","#b33318")}
    </g>);
        svgr!(<g>
        {before}
        <g opacity={entrance} transform={pose(x,y,scale,tilt)}>
          <image href={shadow.href()} x="-786" y="-369" width="1600" height="820"/>
          <image href={paper.href()} x="-800" y="-410" width="1600" height="820"/>
          <rect x="-642" y="-252" width="965" height="504" rx="9" stroke={INK} stroke-width="3" fill="none"/>
          <image href={picture.href()} x="-581" y="-202" width="142" height="142"/>
          {word(-399.,-73.,156.,"Hall Pass",INK)}
          <path d="M-642,-29 H323 M-642,-20 H323 M-586,88 H270 M-586,204 H270" stroke={INK} stroke-width="2.2"/>
          {mono(-584.,64.,35.,"FROM",INK)}
          {handwriting(t)}
          {mono(-584.,177.,35.,"TO",INK)}
          {seal}
          <g transform={Transform::translate(0.,3.)}>
           <path d="M402,168v57 m8,-57v57 m13,-57v57 m20,-57v57 m28,-57v57 m28,-57v57 m16,-57v57 m8,-57v57 m27,-57v57 m18,-57v57 m15,-57v57 m21,-57v57" stroke={INK} stroke-width="5"/>
           <path d="M431,168v57 m25,-57v57 m29,-57v57 m50,-57v57 m52,-57v57 m28,-57v57" stroke={INK} stroke-width="10"/>
          </g>
          <g opacity={flash}>
            {nova(510.,0.,1.25-0.97*punch,t*130.)}
            {sparks(t,510.,0.,77.,21)}
          </g>
          {usher}
        </g>
    </g>)
    }
}
