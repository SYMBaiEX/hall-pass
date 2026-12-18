// The lesson in the editor is cs01-loops-repeat-work, number 7 in
// From Calculation to Programs. Its successor is the Cloud handoff.
use super::*;

// The editor's own semantic colors, plus the preceding scene's flower inks.
const KEYWORD: &str = "#ff895b";
const FUNCTION: &str = "#55dcff";
const NUMBER: &str = "#cd9afe";
const XP: &str = "#ffb64d";
const PASSED: &str = "#6ee79b";
const PETALS: [&str; 6] = [
    "#b99aff", "#d79dff", "#f89add", "#ffa3be", "#f89add", "#d79dff",
];

// The path tiles and planet are crops of the same full-color captures.
static CROP: LazyLock<Shader> = LazyLock::new(|| {
    Shader::sksl(
        r#"
    uniform shader photo;
    uniform float3 iResolution;
    uniform float2 origin;
    uniform float2 size;
    uniform float feather;
    half4 main(float2 p) {
        half4 c=photo.eval(origin+p*size/iResolution.xy);
        if (feather>0.) {
            float2 uv = p/iResolution.xy;
            float2 edge = min(uv,1.-uv);
            c.a*=smoothstep(0.,.085,min(edge.x,edge.y));
            c.rgb*=c.a;
        }
        return c;
    }
"#,
    )
});

fn shot(ctx: &FFramesContext<'_, '_>, file: &str, x: f32, y: f32, w: f32, h: f32) -> Svgr<'static> {
    let photo = ctx.get_image(file).expect("Hall Pass screen");
    if x == 0. && y == 0. {
        return svgr!(<image href={photo.href()} width={w} height={h}/>);
    }
    let layer = CROP.draw(
        &Frame::new(0, 0, DEFAULT_FPS),
        ShaderUniforms::new()
            .image("photo", photo)
            .float("feather", if w < 300. { 1. } else { 0. })
            .float2("origin", x, y)
            .float2("size", w, h),
    );
    svgr!(<image href={layer.href()} width={w} height={h}/>)
}

// Exactly the 24 circles in the preceding demo. The trail leaves the pen
// twice, once per subject, and leads into the two cards from below.
fn branching(t: f32) -> Svgr<'static> {
    let petals=(0..24).map(|i|{
        let u=i as f32;
        let turn=(u*15.+23.*(t-31.)).to_radians();
        let draw=ease((t-31.04-0.025*u)/0.56);
        let r=53.*draw+0.1;
        let glow=0.75+0.25*(u*0.51+3.7*t).cos();
        let ink=PETALS[i/4];
        svgr!(<g transform={Transform::translate(960.+r*turn.sin(),841.-r*turn.cos())} fill="none" stroke={ink} opacity={draw*glow}>
            <circle r={r} stroke-width="8" stroke-opacity=".08"/>
            <circle r={r} stroke-width="1.7"/>
        </g>)
    }).collect::<Vec<_>>();
    let trails = [-1., 1.]
        .into_iter()
        .enumerate()
        .map(|(i, side)| {
            let born = 31.52 + i as f32 * 0.98;
            let d=if i==0 {"M960 841 Q555 841 524 787 Q512 767 512 650"}else{"M960 841 Q1365 841 1396 787 Q1408 767 1408 650"};
            let dots=(0..56).map(|j|{
            let u=j as f32/55.;
            let p=ease((t-born-0.005*u*55.)/0.94);
            // Cubic easing across x, then bend smoothly up into the tile.
            let x=960.+side*(1.-(1.-p).powi(3))*448.;
            let y=841.-p.powi(3)*191.;
            let light=(1.-u).powi(2)*show(t,born,born+1.11);
            svgr!(<circle cx={x} cy={y} r={1.+6.*light} fill={PETALS[i*3]} opacity={light}/>)
        }).collect::<Vec<_>>();
            svgr!(<g>
                <path d={d} stroke={PETALS[i*3]} fill="none" stroke-width="2" opacity={0.53*ease((t-born-0.37)/0.53)}/>
                {dots}
            </g>)
        })
        .collect::<Vec<_>>();
    svgr!(<g>{trails}{petals}<g opacity={ease((t-31.04)/0.61)}>{glint(960.,841.,1.,[0.93,0.52,1.])}<circle cx="960" cy="841" r="5" fill="#ffebf2"/></g></g>)
}

fn cursor(x: f32, y: f32, t: f32) -> Svgr<'static> {
    let pulse = unit(t / 0.49);
    svgr!(<g transform={pose(x,y,1.-0.17*show(t+0.17,0.,0.52),-8.)}>
        <circle r={2.+51.*pulse} stroke="#ffa3be" fill="#f89add" fill-opacity=".2" stroke-width="4" opacity={(1.-pulse)*unit(60.*pulse)}/>
        <path d="M0 0 L2 34 L11 26 L18 40 L25 36 L18 23 L30 22Z" fill="#ffffff" stroke="#080808" stroke-width="2.4" stroke-linejoin="round"/>
    </g>)
}

fn paths(t: f32, ctx: &FFramesContext<'_, '_>) -> Svgr<'static> {
    // The two named paths separate from the catalog into a close-up. They
    // stay in their original columns, so the eye can follow either choice.
    let open = ease((t - 30.82) / 1.16);
    let select = ease((t - 33.75) / 0.53);
    let pan = ease((t - 34.05) / 0.77);
    let scale = 1.08 + 0.04 * (t - 30.);
    let x = 960. - 660. * scale;
    let y = 228. - 17. * (t - 30.) - 94. * open;
    let cards=[
        (238.,597.,"Computer Science","20 courses  ·  304 lessons","From Calculation to Programs"),
        (772.,210.,"Artificial Intelligence","5 courses  ·  72 lessons","Machine Learning Foundations"),
    ].into_iter().enumerate().map(|(i,(a,b,title,count,course))|{
        let u=i as f32;
        let focus=ease((t-30.82-u*0.15)/1.16);
        let s=mix(scale,1.58+0.019*(t-32.),focus)*(1.+(0.18-0.26*u)*pan);
        let cx=mix(x+(a+259.)*scale,512.+896.*u,focus)+(335.-195.*u)*pan;
        let cy=mix(y+(b+57.)*scale,505.+(1.-2.*u)*5.*(t-32.).sin(),focus);
        let highlight=show(t,31.55+0.99*u,32.96+0.99*u).max(select*(1.-u));
        let close=ease((focus-0.26)/0.63);
        let half=57.+37.*close;
        let ink=PETALS[i*3];
        svgr!(<g transform={pose(cx-259.*s,cy-half*s,s,0.)} opacity={1.-ease((t-34.28+0.21*u)/0.42)}>
            <rect rx="17" width="518" height={2.*half} stroke="#595959" stroke-width=".9" fill="#141414"/>
            {(close<0.45).then(||svgr!(<g opacity={1.-ease(close/0.45)} transform={Transform::translate(0.,half-57.)}>{shot(ctx,"paths.png",a,b,518.,114.)}</g>))}
            {(close>0.33).then(||svgr!(<g opacity={ease((close-0.33)/0.67)}>
                <g transform={pose(342.,6.,1.42,0.)}>{shot(ctx,"paths.png",a+386.,b+12.,111.,58.)}</g>
                <path d="M24 100 H494" stroke="#3b3b3b"/>
                {word(24.,49.,31.,title,WHITE)}
                {mono(25.,80.,16.,count,HAZE)}
                {mono(25.,132.,14.,"FIRST COURSE",ink)}
                {word(24.,161.,21.,course,WHITE)}
                <g transform={Transform::translate(456.+4.*highlight,143.)}>
                    <circle r="23" stroke={ink} stroke-width="1" fill={ink} fill-opacity={0.08+0.23*highlight}/>
                    <path d="M-8 0 H8 M1 -7 L8 0 L1 7" stroke="#fff" stroke-width="2.2" stroke-linecap="round" fill="none"/>
                </g>
                <rect rx="17" width="518" height="188" stroke={ink} stroke-width="1.7" opacity={highlight} fill={ink} fill-opacity=".065"/>
            </g>))}
        </g>)
    }).collect::<Vec<_>>();
    let arrow = ease((t - 33.27) / 0.63);
    let retreat = ease((t - 30.84) / 0.62);
    svgr!(<g>
        <g transform={pose(x,y,scale,0.)} opacity={1.-retreat}>
            {shot(ctx,"paths.png",0.,0.,1320.,890.)}
            <rect x="238" y="597" width="518" height="114" fill="#0b0b0b"/>
            <rect x="772" y="210" width="518" height="114" fill="#0b0b0b"/>
        </g>
        <g opacity={1.-ease((t-34.04)/0.37)}>
            {middle(960.,149.+101.*ease((t-31.19)/0.83)-118.*pan,96.,"Pick a learning path.",WHITE)}
            {(t>31.).then(||branching(t))}
        </g>
        {cards}
        <g opacity={show(t,33.15,34.41)}>{cursor(985.-143.*arrow,749.-158.*arrow,t-33.96)}</g>
    </g>)
}

// The editor uses 14px Geist Mono with an advance of 8.4px. Lay out tokens
// separately to preserve indentation and put the caret at the edit.
fn code_row(row: usize, indent: usize, spans: &[(&str, &'static str)]) -> Svgr<'static> {
    let y = 243. + 21. * row as f32;
    let mut col = indent;
    let tokens = spans
        .iter()
        .map(|&(snippet, color)| {
            let x = 841. + 8.4 * (col + snippet.len() - snippet.trim_start().len()) as f32;
            col += snippet.len();
            mono(x, y, 14., snippet.trim(), color)
        })
        .collect::<Vec<_>>();
    svgr!(<g>{mono(808.,y,14.,&row.to_string(),HAZE)}{tokens}</g>)
}

fn exercise(t: f32, ctx: &FFramesContext<'_, '_>) -> Svgr<'static> {
    let slide = ease((t - 34.25) / 0.84);
    let zoom = ease((t - 35.68) / 1.09);
    let leave = ease((t - 39.36) / 0.83);
    let s = 1.17 + 0.033 * (t - 35.) + 2.09 * zoom;
    let x = mix(960. - 660. * s, 960. - 1032. * s, zoom);
    let y = mix(218., 569. - 295. * s, zoom);
    // Ease each keystroke over a few frames. The parenthesis and cursor
    // advance together, so the edit stays legible through the dolly.
    let key = |i: f32| ease((t - 36.91 - i * 0.115) / 0.13);
    let caret = 1093. + 8.4 * (key(0.) + key(1.) + key(2.) + key(3.));
    let step = ease((t - 37.54) / 0.44);
    // Only one label occupies the action area, even between frame samples.
    let action = if t < 38.32 {
        let press = ease((t - 38.16) / 0.16);
        svgr!(<g opacity={step*(1.-press)} transform={Transform::translate(0.,13.*(1.-step)+5.*press)}>
            <rect x="920" y="380" width="223" height="42" rx="21" fill="#f5f5f5"/>
            {middle(1031.,407.,19.,"Submit for XP","#101010")}
            <g transform={pose(1090.,415.,0.54,0.)}>{cursor(0.,0.,t-38.11)}</g>
        </g>)
    } else {
        let check = ease((t - 38.32) / 0.21);
        svgr!(<g opacity={check} transform={Transform::translate(0.,7.*(1.-check))}>
            <path d="M917 402 l6 6 l12 -14" stroke={PASSED} stroke-width="2.6" fill="none"/>
            {word(944.,408.,20.,"5 tests passed",WHITE)}
            {word(1093.,408.,19.,"+15 XP",XP)}
        </g>)
    };
    let details = (zoom < 0.2).then(|| {
        svgr!(<g opacity={1.-ease((zoom-0.09)/0.11)}>
            {mono(1202.,31.,13.,"75 XP",XP)}
            <rect x="1132" y="39" width="55" height="7" rx="3.5" fill={XP}/>
            {word(297.,98.,15.,"From Calculation to Programs",WHITE)}
            {word(696.,98.,14.,"Ch. 2   Mechanisms…",WHITE)}
            {word(899.,98.,14.,"L3   Loops repeat…",WHITE)}
            {mono(1188.,98.,13.,"7 / 304",WHITE)}
            {word(232.,230.,36.,"Loops repeat a process",WHITE)}
            <rect x="233" y="257" width="493" height="128" fill="#151515" rx="9"/>
            {word(249.,288.,18.,"First principles",NUMBER)}
            {word(249.,326.,18.,"Python stops just before the end of a range.",HAZE)}
            {word(249.,355.,18.,"Make sure the loop includes the final turn.",HAZE)}
            {word(233.,444.,26.,"Count every turn",WHITE)}
            {mono(233.,488.,18.,"1 + 2 + 3 + 4 = 10",HAZE)}
        </g>)
    });
    let heading = show(t, 34.42, 39.78);
    svgr!(<g opacity={1.-leave} transform={pose(180.*(1.-slide)-82.*leave,195.*(1.-slide)+126.*leave,1.-0.36*(1.-slide)-0.23*leave,0.)}>
        <g transform={pose(x,y,s,0.)}>
            {shot(ctx,"code.png",0.,0.,1320.,890.)}
            <rect x="1192" y="14" width="54" height="22" fill="#121212"/>
            <rect x="296" y="74" width="259" height="36" fill="#121212"/>
            <rect x="687" y="82" width="146" height="21" fill="#0c0c0c"/>
            <rect x="893" y="82" width="158" height="21" fill="#0c0c0c"/>
            <rect x="1184" y="76" width="64" height="32" fill="#121212"/>
            <rect x="216" y="186" width="531" height="659" fill="#0b0b0b"/>
            <rect x="216" y="70" width="1104" height="48" fill="#101010" opacity={ease((zoom-0.09)/0.11)}/>
            {details}
            <rect x="771" y="133" width="125" height="50" fill="#101010" opacity={ease((zoom-0.63)/0.15)}/>
            <rect x="1229" y="144" width="74" height="36" fill="#101010"/>
            {(zoom<0.3).then(||svgr!(<g opacity={ease((0.3-zoom)/0.2)}>{mono(1247.,167.,14.,"15 XP",XP)}</g>))}
            <rect x="789" y="244" width="492" height="362" fill="#0e0e0e"/>
            <rect x="790" y="290" width="486" height="21" fill="#222222"/>
            {code_row(1,0,&[("def ",KEYWORD),("total_crank_steps",FUNCTION),("(turns):",WHITE)])}
            {code_row(2,4,&[("total = ",WHITE),("0",NUMBER)])}
            {code_row(3,4,&[("for ",KEYWORD),("turn ",WHITE),("in ",KEYWORD),("range",FUNCTION),("(",WHITE),("1",NUMBER),(", turns",WHITE)])}
            <g opacity={key(1.)}>{mono(1101.4,306.,14.,"+",NUMBER)}</g>
            <g opacity={key(3.)}>{mono(1118.2,306.,14.,"1",NUMBER)}</g>
            {mono(caret,306.,14.,"):",WHITE)}
            {code_row(4,8,&[("total = total + turn",WHITE)])}
            {code_row(5,4,&[("return ",KEYWORD),("total",WHITE)])}
            <rect x={caret+1.} y="293" width="1" height="16" fill="#ffffff" opacity={1.-step}/>
            <g opacity={show(t,37.16,39.41)}>
                <rect x="1098" y="290" width="31" height="21" rx="3" fill={NUMBER} fill-opacity=".19"/>
                <rect x="1098" y="310" width={1.+30.*ease((t-37.12)/0.37)} height="1" fill={NUMBER}/>
            </g>
            {action}
        </g>
        <rect x="-160" y="0" width="2240" height={206.-14.*zoom} fill="#090909" opacity={ease(zoom*2.)}/>
        <g opacity={heading}>{middle(960.,146.,92.,"Code offline on Mac.",WHITE)}</g>
    </g>)
}

fn cloud(t: f32, ctx: &FFramesContext<'_, '_>) -> Svgr<'static> {
    let travel = ease((t - 39.45) / 0.96);
    let aim = ease((t - 41.01) / 1.17);
    let s = 1.11 + aim * 0.84 + (t - 40.) * 0.033;
    let x = mix(960. - 700. * s, 960. - 647. * s, aim);
    let y = 279. - 227. * aim;
    let hover = ease((t - 42.32) / 1.21);
    let rail=(0..5).map(|i|{
        let f=i as f32;
        let completed=i<3;
        let progress=ease((t-40.72-0.3*f)/0.5);
        let tick=completed.then(||svgr!(<path d="M-6,0 L-2,5 L6,-5" stroke="#0b0b0b" stroke-width="2" stroke-linecap="round" fill="none" opacity={progress}/>));
        svgr!(<g transform={Transform::translate(303.+164.*f,444.)}>
            <circle r="16" fill="#141414" stroke="#888888"/>
            <circle r={0.1+15.9*progress} fill={PASSED} opacity={if completed {1.}else{0.}}/>
            {tick}
            {(i==3).then(||svgr!(<path d="M-4,-6 L6,0 L-4,6 Z" fill="#ffffff"/>))}
        </g>)
    }).collect::<Vec<_>>();
    let browser = (aim < 0.1).then(
        || svgr!(<g opacity={1.-ease(aim/0.1)}>{middle(700.,-17.,14.,"Hall Pass Cloud",WHITE)}</g>),
    );
    svgr!(<g transform={pose(585.*(1.-travel),184.*(1.-travel),0.67+0.33*travel,0.)}>
        <g transform={pose(x,y,s,0.)}>
            <rect x="-2" y="-44" width="1404" height="926" rx="18" stroke="#636363" fill="#232323"/>
            <circle cx="22" cy="-22" r="5" fill="#ff6058"/><circle cx="40" cy="-22" r="5" fill="#ffbf2f"/><circle cx="58" cy="-22" r="5" fill="#28ca41"/>
            <rect x="419" y="-36" width="562" height="28" rx="9" fill="#131313"/>
            {browser}
            {shot(ctx,"web-gpui.png",0.,0.,1400.,880.)}
            <rect x="1279" y="12" width="53" height="23" fill="#111111"/>
            <rect x="1218" y="38" width="66" height="7" rx="3.5" fill={XP}/>
            {(aim<0.2).then(||svgr!(<g opacity={1.-ease(aim*5.)}>{mono(1287.,30.,13.,"90 XP",XP)}</g>))}
            <rect x="252" y="80" width="823" height="84" fill="#090909"/>
            {word(252.,139.,37.,"From Calculation to Programs",WHITE)}
            <rect x="252" y="178" width="793" height="352" rx="23" stroke="#555555" fill="#181818"/>
            <g transform={Transform::translate(713.,205.)}>{shot(ctx,"web-gpui.png",713.,205.,294.,187.)}</g>
            {mono(282.,217.,17.,"COMPUTER SCIENCE   /   LESSON 08 OF 16",HAZE)}
            {word(282.,265.,35.,"Accumulators and",WHITE)}
            {word(282.,304.,35.,"doubling multiplication",WHITE)}
            {word(282.,340.,17.,"Chapter 2  ·  Mechanisms, Tables, and Repetition",HAZE)}
            <rect x="281" y="360" width="164" height="49" rx="24.5" fill="#f8f8f8"/>
            {middle(363.,391.,20.,"Continue →","#0b0b0b")}
            {mono(803.,411.,17.,"07 / 16 COMPLETE",WHITE)}
            <path d="M314 444 H971" stroke="#656565" stroke-width="1"/>
            <rect x="303" y="443" width={1.+491.*ease((t-40.72)/1.38)} height="2" fill={PASSED}/>
            {rail}
            <rect x="1050" y="177" width="316" height="676" fill="#090909"/>
            <rect x="1061" y="178" width="295" height="352" rx="18" fill="#191919" stroke="#494949"/>
            <g opacity={1.-ease(aim*2.)}>
                {(aim<0.5).then(||svgr!(<g>
                    {word(1087.,222.,23.,"This week",WHITE)}
                    {word(1087.,313.,52.,"7",WHITE)}
                    {word(1132.,312.,19.,"lessons passed",HAZE)}
                    <path d="M1087 358 H1320" stroke="#333333"/>
                    {word(1087.,416.,19.,"View achievements →",WHITE)}
                </g>))}
            </g>
            <rect x="237" y="536" width="830" height="330" fill="#090909"/>
            <g opacity={aim}>{cursor(557.-159.*hover,460.-64.*hover-39.*(hover*PI).sin(),t-43.57)}</g>
        </g>
        <rect x="-160" y="0" width="2240" height="204" fill="#090909" opacity={ease(aim*7.)}/>
        <g opacity={ease((t-39.78)/0.45)}>
            {middle(960.,76.,40.,"Hall Pass Cloud",HAZE)}
            {middle(960.,165.,92.,"Continue in your browser.",WHITE)}
        </g>
    </g>)
}

// Carry the successful check out of the editor and onto the first complete
// node. The endpoint is in the browser camera's coordinates at 40.93s.
fn handoff(t: f32) -> Svgr<'static> {
    let point = |p: f32| {
        (
            mix(592., 507., p) + 650. * (p * PI).sin(),
            mix(932., 785., p) - 455. * (p * PI).sin() - 134. * (2. * p * PI).sin(),
        )
    };
    let trail = (0..50)
        .rev()
        .map(|i| {
            let k = i as f32 / 49.;
            let p = ease((t - 39.18 - k * 0.27) / 1.75);
            let (x, y) = point(p);
            let r = 1. + 10. * (1. - k).powi(2);
            let a = (1. - k) * show(t, 39.14, 41.18);
            svgr!(<g opacity={a} transform={Transform::translate(x,y)}>
            <circle r={r*2.8} fill={PASSED} opacity=".06"/>
            <circle r={r} fill={PASSED}/>
            <circle r={r*0.6} fill="#ffffff" opacity=".9"/>
        </g>)
        })
        .collect::<Vec<_>>();
    let p = ease((t - 39.18) / 1.75);
    let (x, y) = point(p);
    svgr!(<g>
        {trail}
        <g opacity={show(t,39.14,41.18)}>
          {glint(x,y,0.88+(p*PI).sin(),[0.27,1.,0.52])}
          {nova(x,y,0.63,80.*t)}
        </g>
    </g>)
}

// The click becomes the light that lands inside the editor. The two screens
// trade places behind it, using the same move as the Mac-to-browser handoff.
fn select_path(t: f32) -> Svgr<'static> {
    let k = ease((t - 34.01) / 1.24);
    let x = mix(842., 1368., k);
    let y = mix(591., 566., k) - 157. * (PI * k).sin();
    svgr!(<g opacity={show(t,33.93,35.42)}>
        {glint(x,y,0.8+2.7*(PI*k).sin(),[0.71,0.45,1.])}
        {nova(x,y,0.76,150.*t)}
    </g>)
}
// The click opens an iris into the new workspace. An opaque cut moving
// across the screen keeps lines of code from mixing with the next lesson.
fn arrive(content: Svgr<'static>, k: f32, x: f32, y: f32, ink: &'static str) -> Svgr<'static> {
    if k >= 1. {
        return content;
    }
    let r = 0.1 + 1380. * ease(k);
    svgr!(<g>
        <defs><clipPath id="study-reveal"><circle cx={x} cy={y} r={r}/></clipPath></defs>
        <g clip-path="url(#study-reveal)">{content}</g>
        <g fill="none" stroke={ink} opacity={0.74*(1.-k)}>
            <circle cx={x} cy={y} r={r} stroke-width="24" stroke-opacity=".08"/>
            <circle cx={x} cy={y} r={r} stroke-width="7" stroke-opacity=".21"/>
            <circle cx={x} cy={y} r={r} stroke-width="2"/>
        </g>
    </g>)
}

pub(super) fn stage<'a>(t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let catalog = (t < 34.70).then(|| paths(t, ctx));
    let pick = (33.93..35.42).contains(&t).then(|| select_path(t));
    let mac = (34.25..40.19)
        .contains(&t)
        .then(|| arrive(exercise(t, ctx), (t - 34.25) / 0.66, 885., 550., PETALS[0]));
    let web = (t >= 39.45).then(|| arrive(cloud(t, ctx), (t - 39.45) / 0.83, 754., 755., PASSED));
    let transfer = (39.14..41.18).contains(&t).then(|| handoff(t));
    svgr!(<g>{catalog}{mac}{pick}{web}{transfer}</g>)
}
