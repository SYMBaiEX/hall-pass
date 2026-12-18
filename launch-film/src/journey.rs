use super::*;

const LILAC: &str = "#c5aaff";
const ROSE: &str = "#ffa3be";
const ORCHID: &str = "#f89add";

fn pointer(t: f32, x: f32, y: f32, click: f32, opacity: f32) -> Svgr<'static> {
    let age = t - click;
    let press = show(t, click - 0.26, click + 0.26);
    let ring = unit(age / 0.46);
    svgr!(<g opacity={opacity} transform={pose(x,y,1.-0.19*press,0.)}>
      <circle r={1.+65.*ring} stroke="#fff" fill="none" stroke-width="3" opacity={1.-ring}/>
      <path d="M0 0 L6 53 L19 40 L31 62 L43 56 L31 34 L50 33 Z" fill="#fff" stroke="#080808" stroke-width="4" stroke-linejoin="round"/>
    </g>)
}

fn learner(t: f32) -> Svgr<'static> {
    let (from, until, click, x, y) = if t < 14. {
        (9.89, 11.35, 10.7, 728., 115.)
    } else if t < 23. {
        (16.12, 17.58, 16.93, 545., 117.)
    } else {
        let run = ease((t - 25.66) / 0.78);
        let click = if t < 25.82 { 25.2 } else { 26.55 };
        (
            24.39,
            27.2,
            click,
            // Leave the changed digit visible while the cursor heads for Draw.
            mix(385., 728., run),
            mix(433., 115., run) + 58. * (run * PI).sin(),
        )
    };
    let enter = 1. - ease((t - from) / 0.69);
    let leave = ease((t - until + 0.65) / 0.7);
    pointer(
        t,
        x + 151. * enter + 78. * leave,
        y + 86. * enter + 66. * leave,
        click,
        show(t, from, until),
    )
}

fn editor(t: f32) -> Svgr<'static> {
    let (correction, ink) = if t < 25.51 {
        ("12", ROSE)
    } else {
        ("15", ORCHID)
    };
    let play = show(t, 10.27, 11.02) + show(t, 26.10, 26.85);
    let hint = show(t, 16.48, 17.25);
    let edit = show(t, 24.66, 26.52);
    svgr!(<g>
        {line(t-9.54,0.,0.,70.,"Draw a flower in Python",WHITE)}
        <rect y="52" width="812" height="438" rx="36" fill="#101010" stroke="#494949" stroke-width="2"/>
        <path d="M1 151 H811" stroke="#393939" stroke-width="2"/>
        <path d="M42 79 H67 L80 92 V123 H42 Z M65 79 V94 H80 M51 105 H70 M51 114 H65" fill="none" stroke="#bbb" stroke-width="3" stroke-linejoin="round"/>
        {mono(100.,115.,39.,"flower.py",WHITE)}
        <g transform={pose(524.,101.,1.-0.08*hint,0.)}>
          <rect x="-71" y="-33" width="142" height="66" rx="33" fill="#222" stroke="#555" stroke-width="2"/>
          {middle(0.,13.,36.,"Hint",WHITE)}
        </g>
        <g transform={pose(697.,101.,1.-0.08*play,0.)}>
          <rect x="-89" y="-33" width="178" height="66" rx="33" fill="#f5f5f5"/>
          <path d="M-59 -12 L-40 0 L-59 12 Z" fill="#080808"/>
          {middle(14.,13.,36.,"Draw","#080808")}
        </g>
        {mono(41.,246.,36.,"1","#777")}
        {mono(41.,336.,36.,"2","#777")}
        {mono(41.,426.,36.,"3","#777")}
        <rect x="89" y="189" width="634" height="78" rx="14" fill="#333" opacity={show(t,9.96,11.05)}/>
        <rect x="154" y="279" width="385" height="78" rx="14" fill="#333" opacity={show(t,10.77,12.01)}/>
        <rect x="154" y="369" width="286" height="78" rx="14" fill="#333" opacity={show(t,11.82,13.44)}/>
        <rect x="570" y="194" width="74" height="66" rx="8" fill={LILAC} opacity={0.27*show(t,22.,24.13)}/>
        {mono(108.,246.,52.,"for",ORCHID)}
        {mono(233.,246.,52.,"i",WHITE)}
        {mono(295.,246.,52.,"in",ORCHID)}
        {mono(389.,246.,52.,"range(",WHITE)}
        {mono(576.,246.,52.,"24",LILAC)}
        {mono(638.,246.,52.,"):",WHITE)}
        {mono(173.,336.,52.,"circle(",WHITE)}
        {mono(391.,336.,52.,"100",LILAC)}
        {mono(485.,336.,52.,")",WHITE)}
        {mono(173.,426.,52.,"left(",WHITE)}
        <rect x="327" y="375" width="69" height="66" rx="8" fill={ink} opacity={0.24*edit}/>
        {mono(329.,426.,52.,correction,ink)}
        <rect x="391" y="379" width="3" height="58" fill="#fff" opacity={show(t,25.19,26.46)}/>
        {mono(391.,426.,52.,")",WHITE)}
        <rect x="326" y="444" width="70" height="3" rx="1" fill={ink}/>
        {learner(t)}
    </g>)
}

fn tutoring(t: f32) -> Svgr<'static> {
    let arrive = ease((t - 14.59) / 0.77);
    // Hand the conversation across the desk on the Hint click. Each
    // balloon moves toward its speaker's side, with only one line in view.
    let reply = ease((t - 16.87) / 0.22);
    let hint = ease((t - 17.09) / 0.31);
    let lift = ease((t - 19.8) / 0.62);
    let answer = ease((t - 24.76) / 0.38);
    svgr!(<g>
      <g opacity={arrive*(1.-reply)} transform={pose(28.*reply,14.*(1.-arrive)-9.*reply,1.-0.13*reply,0.)}>
        <path d="M121 -11 Q163 19 208 19 Q186 7 184 -22 Z" fill="#242424"/>
        <rect x="-208" y="-89" width="416" height="91" rx="44" fill="#242424"/>
        {middle(0.,-27.,47.,"Why the gap?",WHITE)}
      </g>
      <g opacity={hint} transform={pose(-35.*(1.-hint),21.*(1.-hint)-39.*lift,0.85+0.15*hint,0.)}>
        <path d="M-151 -19 Q-184 11 -229 17 Q-213 4 -212 -33 Z" fill="#f3f3f3"/>
        <rect x="-234" y="-120" width="468" height="118" rx="38" fill="#f3f3f3"/>
        {middle(0.,-69.,39.,"How many degrees","#080808")}
        {middle(0.,-26.,39.,"in a full turn?","#080808")}
      </g>
      <g opacity={lift} transform={pose(-196.,55.+21.*(1.-lift),1.13,0.)}>
        {word(-28.,0.,61.,"360°",WHITE)}
        <g opacity={ease((t-22.08)/0.46)}>{word(113.,0.,61.,"÷ 24",LILAC)}</g>
        <g opacity={answer}>{word(251.,0.,61.,"= 15°",ORCHID)}</g>
      </g>
    </g>)
}

fn measure(t: f32) -> Svgr<'static> {
    let gap = show(t, 14.63, 19.97);
    let points = show(t, 20., 26.62);
    // Isolate a single interval on the ruler in the unused part of the turn.
    // Two adjacent notches, spaced exactly 360/24 degrees apart, bound it.
    let slice = show(t, 22.47, 26.37);
    let advance = ease((t - 22.47) / 0.96);
    let angle = (2. + advance) * PI / 12.;
    let tip_x = 404. * angle.sin();
    let tip_y = -404. * angle.cos();
    let sector = format!("M0 0 L202 -349.874 A404 404 0 0 1 {tip_x} {tip_y} Z");
    let ticks = (0..24)
        .map(|i| {
            let a = i as f32 * PI / 12.;
            let tick = ease((t - 20.08 - i as f32 * 0.073) / 0.24);
            svgr!(<circle cx={-404.*a.sin()} cy={-404.*a.cos()} r={1.+tick*8.} opacity={tick} fill={LILAC}/>)
        })
        .collect::<Vec<_>>();
    svgr!(<g>
      <g opacity={gap}>
        <path d="M0 -424 A424 424 0 0 1 403.25 -131.026" stroke={ROSE} stroke-width="6" fill="none" stroke-linecap="round"/>
        {middle(284.,-366.,48.,"72°",ROSE)}
      </g>
      <g opacity={points}>{ticks}</g>
      <g opacity={slice}>
        <path d={sector} fill={ORCHID} fill-opacity="0.18" stroke={ORCHID} stroke-width="3"/>
        <circle cx="202" cy="-349.874" r="10" fill={ORCHID}/>
        {glint(tip_x,tip_y,0.55,[1.,0.26,0.78])}
        <circle cx={tip_x} cy={tip_y} r="10" fill="#fff"/>
        <g opacity={show(t,23.23,24.75)}>{middle(292.,-360.,51.,"?",ORCHID)}</g>
        <g opacity={ease((t-24.76)/0.38)}>{middle(292.,-360.,51.,"15°",ORCHID)}</g>
      </g>
    </g>)
}

impl<const RATE: usize> LaunchFilmVideo<RATE> {
    pub(super) fn lesson(&self, t: f32, frame: &Frame) -> Svgr<'static> {
        if !(9.5..30.).contains(&t) {
            return svgr!(<g/>);
        }
        let start = ease((t - 9.5) / 0.8);
        let cheer = ease((t - 26.64) / 1.43);
        let exit = ease((t - 26.6) / 0.6);
        let redraw = t >= 26.55;
        // Keep the tip lit as the old ink clears. A separate flare bridges
        // the last frame of the failed attempt and the first new stroke.
        let ink = if redraw { 1. } else { ease((26.55 - t) / 0.21) };
        let reset = show(t, 26.26, 26.72);
        let strokes = |at| {
            if redraw {
                24. * ease((at - 26.55) / 1.74)
            } else {
                ease(at - 10.7) + 23. * ease((at - 12.24) / 2.41)
            }
        };
        let circles = strokes(t);
        let burst = ease((t - 28.) / 0.54);
        let sweep = ease((t - 29.25) / 0.75);
        let layer = self.flower.draw(
            frame,
            ShaderUniforms::new()
                .float("clock", t)
                .float("circles", circles)
                .float(
                    "nib",
                    show(t, 10.44, 14.98) + ease((t - 26.55) / 0.13) * ease((28.66 - t) / 0.33),
                )
                .float("exposure", circles - strokes(t - 1. / frame.fps as f32))
                .float("angle", if redraw { 15. } else { 12. })
                .float("guide", show(t, 11.56, 26.55) + show(t, 26.55, 28.59))
                .float("measure", show(t, 19.9, 26.55))
                .float("burst", burst * (1. + 0.7 * show(t, 28., 29.05))),
        );
        // Trade the editor's room for a close-up of the two study partners.
        let focus = ease((t - 14.12) / 1.08) * ease((25.17 - t) / 1.05);
        let x = 1368. + 63. * focus - 408. * cheer;
        let y = 502. + 25. * cheer;
        let size = 0.95 - 0.036 * focus + 0.26 * cheer + 0.09 * burst + 0.88 * sweep;
        let approach = ease((t - 14.14) / 0.89);
        let assist = ease((t - 16.67) / 0.84);
        let flight = ease((t - 29.05) / 0.91);
        let wisp_x = 155. + 139. * cheer + 22. * (assist * PI).sin();
        let kip_x = 880. + 23. * focus + 742. * cheer - 37. * (approach * PI).sin();
        let base = 861. - 66. * focus - 242. * cheer - 133. * (cheer * PI).sin() - 1050. * flight;
        svgr!(<g opacity={start*(1.-sweep)} transform={pose(205.*(1.-start),0.,1.,0.)}>
          <g opacity={1.-exit} transform={pose(95.+60.*focus-72.*exit,167.-37.*focus+33.*exit,1.-0.14*focus-0.13*exit,0.)}>
             {editor(t)}
          </g>
          <g opacity={ink} transform={pose(x,y,size,burst*12.+sweep*27.)}>
            <image href={layer.href()} x="-500" y="-500" width="1000" height="1000"/>
            {measure(t)}
          </g>
          {(reset > 0.).then(|| svgr!(<g opacity={reset}>{glint(x,y,0.91,[1.,0.32,0.78])}</g>))}
          <g opacity={show(t,10.73,20.17)}>
            <g transform={pose(x-122.*ease((t-14.17)/0.63),973.,1.,0.)}>
              {middle(-86.,0.,48.,"24 circles",LILAC)}
              <g opacity={ease((t-11.93)/0.49)}>{middle(112.,0.,48.,"× 12°",ROSE)}</g>
              <g opacity={ease((t-14.37)/0.53)}>{middle(292.,0.,48.,"= 288°",WHITE)}</g>
            </g>
          </g>
          <g opacity={1.-exit} transform={pose(515.,882.-59.*focus+60.*exit,1.,0.)}>{tutoring(t)}</g>
          {mascot(0,t,wisp_x,base-21.*(t*2.9).cos()-36.*(assist*PI).sin(),271.+111.*focus+226.*cheer,5.*(t*2.6).sin()+19.*(assist*PI).sin()-22.*flight)}
          {mascot(1,t,kip_x,base+19.*(t*2.8).sin()-44.*(approach*PI).sin(),267.+103.*focus+188.*cheer,-6.*(t*2.6).cos()-18.*(approach*PI).sin()+19.*flight)}
          <g opacity={burst}>{sparks(t,960.,524.,784.,38)}</g>
        </g>)
    }
}
