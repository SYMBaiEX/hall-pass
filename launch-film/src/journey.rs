use super::*;
fn phrase(
    age: f32,
    anchor: f32,
    width: f32,
    first: &str,
    second: &str,
    right: bool,
) -> Svgr<'static> {
    let side = if right { 1. } else { -1. };
    let a = ease(age / 0.47);
    let b = ease((age - 0.28) / 0.45);
    let exit = ease((age - 3.81) / 0.48);
    let h = side * (width * 0.30);
    let tail = format!(
        "M{} 200 q{} 66 {} 88 q{} -6 {} -88",
        h - 58. * side,
        24. * side,
        89. * side,
        -28. * side,
        -24. * side
    );
    svgr!(<g opacity={a*(1.-exit)} transform={pose(anchor+side*43.*(a-1.),125.+75.*(1.-a)-83.*exit,0.89+0.11*a,side*(2.8*(1.-a)+0.7*(age*2.).cos()))}>
      <path d={tail} fill="#fff2d5"/>
      <rect x={-width*0.5} width={width} height="224" rx="74" fill="#fff2d5"/>
      {middle(0.,94.,79.,first,"#1c2020")}
      <g opacity={b}>{middle(0.,179.-16.*(b-1.),79.,second,"#1c2020")}</g>
    </g>)
}
fn characters(t: f32) -> Svgr<'static> {
    let arrive = ease((t - 4.32) / 1.13);
    let two = ease((t - 9.3) / 1.34);
    let focus = ease((t - 19.22) / 1.02);
    let cheer = ease((t - 24.3) / 1.4);
    let fly = ease((t - 28.66) / 1.21);
    let kip_x = 430. - 765. * (1. - arrive) - 69. * two + 53. * focus - 102. * cheer + 83. * fly;
    let kip_y = 762. - 85. * two + 55. * focus - 139. * cheer
        + 23. * (t * 2.52).sin()
        + 110. * (fly * PI).sin()
        - 1020. * fly;
    let start = ease((t - 9.72) / 1.31);
    let wisp = (t > 9.7).then(|| {
        mascot(
            0,
            t,
            1540. + 737. * (1. - start) - 70. * focus + 153. * cheer - 80. * fly,
            703. - 19. * (t * 2.49).cos() + 62. * focus
                - 133. * cheer
                - 95. * (start * PI).sin()
                - 1150. * fly,
            777. - 123. * focus + 66. * cheer,
            -25. * (1. - start) + 5. * (2.72 * t).sin() - 14. * fly,
        )
    });
    svgr!(<g>
      {mascot(1,t,kip_x,kip_y,484.+201.*two-175.*focus+67.*cheer,-6.*(t*2.1).cos()+29.*(1.-arrive)+18.*fly)}
      {wisp}
    </g>)
}
impl LaunchFilmVideo {
    pub(super) fn lesson(&self, t: f32, frame: &Frame) -> Svgr<'static> {
        if t < 4.01 {
            return svgr!(<g/>);
        }
        let start = ease((t - 4.) / 1.1);
        let two = ease((t - 9.42) / 1.26);
        let equation = ease((t - 19.19) / 1.02);
        let answer = ease((t - 22.08) / 0.77);
        let close = ease((t - 23.68) / 1.52);
        let bloom = ease((t - 24.88) / 1.63);
        let sweep = ease((t - 28.7) / 1.44);
        let circles = 1. + 23. * ease((t - 5.48) / 3.28);
        let layer = self.flower.draw(
            frame,
            ShaderUniforms::new()
                .float("clock", t)
                .float("circles", circles)
                .float("angle", 12. + 3. * close)
                .float("guide", show(t, 7.65, 25.66))
                .float("burst", bloom + 1.6 * sweep),
        );
        let x = 1330. - 370. * two;
        let y = 536. + 64. * two - 3. * equation - 76. * bloom;
        let size = 0.97 - 0.39 * two + 0.023 * (t * 1.91).sin() + 0.46 * bloom + 1.4 * sweep;
        let code = svgr!(<g opacity={start*(1.-two)} transform={pose(143.-120.*two,168.+48.*(1.-start),1.,0.)}>
       {line(t-4.52,0.,64.,94.,"A Python loop",WHITE)}
       <g opacity={show(t,4.99,9.72)}>{mono(6.,176.,55.,"for i in range(24):",WHITE)}</g>
       <g opacity={show(t,5.35,9.72)}>{mono(73.,249.,55.,"circle(100)",WHITE)}</g>
       <g opacity={show(t,5.73,9.72)}>{mono(73.,322.,55.,"left(12)",SUN)}</g>
    </g>);
        let question = (10.35..14.84)
            .contains(&t)
            .then(|| phrase(t - 10.35, 515., 650., "Why is there", "a gap?", false));
        let hint = (14.91..19.39).contains(&t).then(|| {
            phrase(
                t - 14.91,
                1375.,
                850.,
                "How many degrees",
                "in a full turn?",
                true,
            )
        });
        let gap = show(t, 11.78, 14.76);
        let point = show(t, 16.41, 19.55);
        let arc=(0..25).map(|i|{
        let th=-(i as f32)*PI/12.;
        let strength=ease((t-16.5-i as f32*0.07)/0.19);
        svgr!(<circle cx={-271.*th.sin()} cy={-271.*th.cos()} r={4.+5.*strength} opacity={point*strength} fill="#ffd980"/>)
    }).collect::<Vec<_>>();
        let edit = show(t, 22.67, 25.86);
        let fix = ease((t - 23.56) / 0.33);
        let correction = svgr!(<g opacity={edit} transform={pose(960.,940.+27.*(1.-edit),1.,0.)}>
        {mono(-165.,0.,66.,"left(",WHITE)}
        <g opacity={1.-fix} transform={Transform::translate(0.,-40.*fix)}>{mono(33.,0.,66.,"12","#ff9576")}</g>
        <g opacity={fix} transform={Transform::translate(0.,40.*(1.-fix))}>{mono(33.,0.,66.,"15",SUN)}</g>
        {mono(113.,0.,66.,")",WHITE)}
        <rect x="32" y="12" width="80" height="4" fill="#ffcc89"/>
    </g>);
        let answer_group = svgr!(<g opacity={equation*(1.-bloom)} transform={pose(960.,225.+92.*(1.-equation)-48.*bloom,1.,0.)}>
        {middle(-337.,0.,135.,"360°",WHITE)}
        <g opacity={ease((t-20.42)/0.57)}>{middle(26.,0.,135.,"÷ 24 =",WHITE)}</g>
        <g opacity={answer} transform={pose(354.,0.,1.+0.27*(1.-answer),-7.*(1.-answer))}>{middle(0.,0.,150.,"15°",SUN)}</g>
        <g opacity={ease((t-22.9)/0.44)*(1.-close)}>
          <path d="M228,28 Q331,10 488,17 Q356,20 271,38" fill="#ffbc76"/>
        </g>
    </g>);
        svgr!(<g>
       {code}
       <g opacity={start} transform={pose(x,y,size,0.)}>
         <image href={layer.href()} x="-500" y="-500" width="1000" height="1000"/>
       </g>
       <g transform={pose(x,y,1.,0.)}>
          <g opacity={gap}>
           <path d="M0,-255 A255,255 0 0,1 243,-79" fill="none" stroke="#ff9d62" stroke-width="9" stroke-linecap="round"/>
           {middle(201.,-244.,65.,"72°","#ffbc76")}
          </g>
          {arc}
          <g opacity={show(t,17.7,19.43)}>{middle(0.,367.,70.,"360°",SUN)}</g>
       </g>
       {characters(t)}{question}{hint}{answer_group}{correction}
       <g opacity={bloom}>{sparks(t,960.,508.,720.,80)}</g>
       <g opacity={show(t,25.88,29.04)}>
         {middle(960.,975.,64.,"24 × 15° = 360°",WHITE)}
       </g>
    </g>)
    }
}
