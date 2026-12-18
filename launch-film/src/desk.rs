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

// Reframe the original product captures inside the lesson and Cloud scenes.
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

// The same 24 circles as the Python drawing, now at the center of the
// catalog. Give each path its own color and subject mark, with no small print.
const SUBJECTS: [(&str, &str, &str); 8] = [
    (
        "General Education",
        "#ffcb89",
        "M0 -15 Q-13 -26 -32 -21 V21 Q-11 16 0 27 Q11 16 32 21 V-21 Q13 -26 0 -15 V27 M-23 -8 L-11 -6 M11 -6 L23 -8",
    ),
    (
        "Artificial Intelligence",
        "#ffa6ca",
        "M0 -31 V-15 M-7 -23 H7 M-5 -15 Q-5 5 -26 6 Q-5 7 -5 28 Q-4 7 16 6 Q-4 5 -5 -15 M21 -15 V-1 M14 -8 H28",
    ),
    (
        "Quantum Computing",
        "#80def7",
        "M-25 25 A35.36 13 -45 1 0 25 -25 A35.36 13 -45 1 0 -25 25 M-25 -25 A35.36 13 45 1 0 25 25 A35.36 13 45 1 0 -25 -25 M-3 0 A3 3 0 1 0 3 0 A3 3 0 1 0 -3 0",
    ),
    (
        "Blockchain Engineering",
        "#afdebf",
        "M0 -32 L29 -16 V16 L0 32 L-29 16 V-16 Z M-29 -16 L0 0 L29 -16 M0 0 V32 M-14 -24 L14 -8 V7",
    ),
    (
        "Computer Science",
        PETALS[0],
        "M-16 -16 L-32 0 L-16 16 M16 -16 L32 0 L16 16 M8 -25 L-8 25",
    ),
    (
        "Full-Stack Development",
        "#9fc4ff",
        "M0 -30 L32 -14 L0 2 L-32 -14 Z M-32 0 L0 16 L32 0 M-32 14 L0 30 L32 14",
    ),
    (
        "Vibe Coding",
        "#fc9ddd",
        "M-30 -4 V4 M-18 -16 V16 M-6 -29 V29 M6 -11 V11 M18 -21 V21 M30 -6 V6",
    ),
    (
        "Agentic Engineering",
        "#b7e5dc",
        "M0 -12 V0 M-24 12 V0 H24 V12 M-10 -30 H10 V-12 H-10 Z M-33 12 H-15 V30 H-33 Z M15 12 H33 V30 H15 Z",
    ),
];
const ORIGIN: f32 = 516.;

fn branching(t: f32) -> Svgr<'static> {
    let settle = ease((t - 30.) / 0.78);
    let petals = (0..24).map(|i| {
        let u = i as f32;
        let turn = (u * 15. + 23. * (t - 30.)).to_radians();
        let radius = 32. + 81. * (1. - settle) + 1.5 * (t * 4.).sin();
        let glow = 0.72 + 0.27 * (u * 0.51 + 3.7 * t).cos();
        svgr!(<g transform={Transform::translate(radius*turn.sin(), -radius*turn.cos())} fill="none" stroke={PETALS[i/4]} opacity={glow}>
            <circle r={radius} stroke-width="8" stroke-opacity=".08"/>
            <circle r={radius} stroke-width="1.65"/>
        </g>)
    }).collect::<Vec<_>>();
    svgr!(<g transform={Transform::translate(960., ORIGIN)}>
        {petals}
        {glint(0.,0.,0.83,[0.93,0.52,1.])}
        <circle r="4" fill="#ffebf2"/>
    </g>)
}

fn cursor(x: f32, y: f32, t: f32) -> Svgr<'static> {
    let pulse = unit(t / 0.49);
    svgr!(<g transform={pose(x,y,1.-0.17*show(t+0.17,0.,0.52),-8.)}>
        <circle r={2.+51.*pulse} stroke="#ffa3be" fill="#f89add" fill-opacity=".2" stroke-width="4" opacity={(1.-pulse)*unit(60.*pulse)}/>
        <path d="M0 0 L2 34 L11 26 L18 40 L25 36 L18 23 L30 22Z" fill="#ffffff" stroke="#080808" stroke-width="2.4" stroke-linejoin="round"/>
    </g>)
}

fn paths(t: f32, _ctx: &FFramesContext<'_, '_>) -> Svgr<'static> {
    let choose = ease((t - 33.57) / 0.37);
    let open = ease((t - 34.02) / 0.59);
    let cards = SUBJECTS.iter().enumerate().map(|(i, &(name, ink, symbol))| {
        let row = (i / 2) as f32;
        let side = if i % 2 == 0 { -1. } else { 1. };
        let y = 291. + row * 150.;
        let reveal = ease((t - 30.18 - 0.085 * row - 0.032 * side) / 0.51);
        let hover = show(t, 30.71 + 0.23*row, 31.42 + 0.23*row);
        let poetry = if name == "General Education" { show(t,30.39,32.38) } else { 0. };
        let selected = if name == "Computer Science" { choose } else { 0. };
        let highlight = (0.42 * hover).max(0.91 * poetry) + selected;
        let x = 960. + side * (475. - 95. * (1. - reveal) + 13. * selected);
        // From each petal to the near edge of a subject, turning horizontally.
        let dy = y - ORIGIN;
        let dx = side * 127.;
        let stem = format!("M0 0 C{} {} {} {dy} {dx} {dy}",side * 59.,0.52 * dy,side * 18.);
        let s = 0.93 + 0.07 * reveal + 0.035 * selected;
        svgr!(<g opacity={reveal}>
            <g transform={Transform::translate(960., ORIGIN)} stroke={ink} fill="none" stroke-width="2.6" opacity={0.41+highlight*0.42}>
                <path d={stem} />
            </g>
            <g transform={pose(x,y,s,0.)}>
                <rect x="-359" y="-61" width="718" height="122" rx="29" fill="#141416" stroke="#38383b" stroke-width="2"/>
                <rect x="-359" y="-61" width="718" height="122" rx="29" stroke={ink} stroke-width="3" fill={ink} fill-opacity=".095" opacity={highlight}/>
                <g transform={pose(-294.,0.,0.93+0.1*highlight,-6.*(1.-reveal))}>
                    <circle r="46" fill={ink} opacity={0.07+highlight*0.08}/>
                    <path d={symbol} stroke={ink} stroke-width="4.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>
                </g>
                {word(-222.,16.,47.,name,WHITE)}
                {(poetry > 0.).then(||svgr!(<g transform={Transform::translate(258.,17.*(1.-poetry))} opacity={poetry}>
                    <rect x="-75" y="-30" width="150" height="60" rx="30" fill={ink} fill-opacity="0.14" stroke={ink} stroke-opacity="0.55" stroke-width="2"/>
                    {middle(0.,11.,36.,"Poetry",ink)}
                </g>))}
                <g transform={Transform::translate(305.+7.*highlight,0.)} opacity={selected}>
                    <circle r="27" fill={ink}/>
                    <path d="M-11 0 H11 M1 -10 L11 0 L1 10" stroke="#131318" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>
                </g>
            </g>
        </g>)
    }).collect::<Vec<_>>();
    let add = ease((t - 31.82) / 0.59);
    let focus = show(t, 32.23, 33.85);
    let arrow = ease((t - 33.22) / 0.71);
    let light = ease((t - 31.22) / 0.98);
    let y = mix(ORIGIN, 867., light);
    svgr!(<g opacity={1.-open}>
        {middle(960.,149.,96.,"Pick a learning path.",WHITE)}
        {cards}
        <g opacity={show(t,31.25,34.12)}>
            <path d={format!("M960 {ORIGIN} V{y}")} stroke="#faadce" stroke-width="2" opacity="0.62"/>
            {glint(960.,y,0.75,[1.,0.45,0.76])}
            {nova(960.,y,0.4,180.*light)}
        </g>
        {branching(t)}
        <g opacity={add} transform={pose(960.,917.+59.*(1.-add),1.+0.047*focus,0.)}>
            <rect x="-255" y="-54" width="510" height="108" rx="54" fill="#202024" stroke="#69696d" stroke-width="2"/>
            <rect x="-255" y="-54" width="510" height="108" rx="54" fill="#f89add" fill-opacity=".14" stroke="#ffb5da" stroke-width="2.6" opacity={focus}/>
            <path d="M-200 0 H-162 M-181 -19 V19" stroke="#ffb5da" stroke-linecap="round" stroke-width="5"/>
            {word(-132.,17.,48.,"Create a course",WHITE)}
        </g>
        <g opacity={show(t,32.69,34.31)}>
            {cursor(1130.-333.*arrow-102.*(PI*arrow).sin(),936.-345.*arrow,t-33.96)}
        </g>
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
    let leave = ease((t - 39.06) / 0.44);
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
            {word(944.,408.,19.,"Lesson 7 passed",WHITE)}
            {word(1100.,408.,19.,"+15 XP",XP)}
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
    let heading = show(t, 34.42, 39.57);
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
        <g opacity={heading}>{middle(960.,146.,92.,"Learn offline on Mac.",WHITE)}</g>
    </g>)
}

// Both the page and the incoming spark must follow the same moving camera.
fn browser_camera(t: f32) -> (f32, f32, f32, f32) {
    let aim = ease((t - 41.71) / 0.99);
    let s = 1.11 + aim * 0.84 + (t - 40.) * 0.033;
    let x = mix(960. - 700. * s, 960. - 647. * s, aim);
    let y = 279. - 227. * aim;
    (x, y, s, aim)
}

fn cloud(t: f32, ctx: &FFramesContext<'_, '_>) -> Svgr<'static> {
    let travel = ease((t - 40.83) / 0.67);
    let (x, y, s, aim) = browser_camera(t);
    let hover = ease((t - 42.32) / 1.21);
    // Carry lesson seven from the Mac result to its own node. The original
    // short rail showed a different number of checks from the printed total.
    let rail=(0..16).map(|i|{
        let f=i as f32;
        let completed=i<7;
        let progress=ease((t-41.29-0.093*f)/0.32);
        let tick=completed.then(||svgr!(<path d="M-6,0 L-2,5 L6,-5" stroke="#0b0b0b" stroke-width="2" stroke-linecap="round" fill="none" opacity={progress}/>));
        svgr!(<g transform={Transform::translate(303.+45.*f,444.)}>
            <circle r="13" fill="#141414" stroke="#888888"/>
            <circle r={0.1+12.9*progress} fill={PASSED} opacity={if completed {1.}else{0.}}/>
            {tick}
            {(i==7).then(||svgr!(<g>
                <circle r="15" fill="#fff" opacity={ease((t-42.)/0.36)}/>
                <path d="M-4,-6 L6,0 L-4,6 Z" fill="#171717"/>
            </g>))}
        </g>)
    }).collect::<Vec<_>>();
    let browser = (aim < 0.1).then(
        || svgr!(<g opacity={1.-ease(aim/0.1)}>{middle(700.,-17.,14.,"hallpasslabs.com",WHITE)}</g>),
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
            <rect x="281" y="360" width="242" height="49" rx="24.5" fill="#f8f8f8"/>
            {middle(402.,391.,21.,"Continue to lesson 8 →","#0b0b0b")}
            {mono(763.,413.,20.,"7 OF 16 COMPLETE",WHITE)}
            <path d="M303 444 H978" stroke="#656565" stroke-width="1"/>
            <rect x="303" y="443" width={1.+315.*ease((t-41.29)/0.86)} height="2" fill={PASSED}/>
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
    </g>)
}

// A close-up of Profile → Hall Pass Cloud. Reconnecting makes Sync now
// available. Only move the check onto the web rail after the click.
fn sync_panel(t: f32) -> Svgr<'static> {
    let enter = ease((t - 39.34) / 0.41);
    let send = ease((t - 40.36) / 0.26);
    let leave = ease((t - 40.83) / 0.32);
    let press = show(t, 40.06, 40.65);
    let aim = ease((t - 39.65) / 0.69);
    let panel = (t < 41.39).then(||svgr!(<g opacity={enter*(1.-leave)}
        transform={pose(960.,577.+162.*(1.-enter)-85.*leave,0.82+0.18*enter-0.18*leave,0.)}>
        <rect x="-676" y="-156" width="1352" height="312" rx="57" fill="#020202" opacity="0.72"/>
        <rect x="-676" y="-165" width="1352" height="312" rx="57" fill="#171719" stroke="#454549" stroke-width="2"/>
        <g transform="translate(-551 -9)">
            <circle r="66" stroke={PASSED} stroke-width="4" fill="#182b21"/>
            <path d="M-30 1 L-8 24 33 -23" fill="none" stroke={PASSED} stroke-linecap="round" stroke-linejoin="round" stroke-width="10"/>
        </g>
        {word(-445.,-18.,69.,"Lesson 7 complete",WHITE)}
        <text x="-445" y="51" fill="#c8c8cb" font-family="Geist" font-weight="500" font-size="42">"Loops repeat a process"</text>
        <g transform={pose(423.,-9.,1.-0.06*press,0.)}>
            <rect x="-177" y="-61" width="354" height="122" rx="61" fill="#fff"/>
            <rect x="-177" y="-61" width="354" height="122" rx="61" fill={PASSED} opacity={send}/>
            <g opacity={1.-send}>{middle(0.,16.,49.,"Sync now","#101010")}</g>
            <g opacity={send}>{middle(0.,16.,49.,"Synced","#101010")}</g>
        </g>
        <g opacity={show(t,39.61,40.91)}>{cursor(218.+294.*aim,196.-179.*aim-86.*(PI*aim).sin(),t-40.36)}</g>
    </g>));
    let dock = ease((t - 40.69) / 0.87);
    svgr!(<g>
        {panel}
        <g opacity={enter} transform={pose(960.+29.*(1.-0.34*dock),278.-182.*dock,1.0-0.34*dock,0.)}>
            <path d="M-349 7 H-396 A26 26 0 0 1 -401 -44 A39 39 0 0 1 -325 -39 A23 23 0 0 1 -326 7 Z"
                fill="none" stroke="#eeeeff" stroke-width="7" stroke-linejoin="round"/>
            {word(-265.,10.,91.,"Hall Pass Cloud",WHITE)}
        </g>
        <g opacity={ease((t-41.04)/0.49)}>
            {middle(960.,176.,60.,"Continue in your browser.","#ceced4")}
        </g>
    </g>)
}

// The spark travels from the sync confirmation to the seventh check.
fn handoff(t: f32) -> Svgr<'static> {
    let (x, y, s, _) = browser_camera(t);
    let target = (x + s * (303. + 6. * 45.), y + s * 444.);
    let point = |p: f32| {
        (
            mix(1383., target.0, p) + 235. * (p * PI).sin(),
            mix(568., target.1, p) - 222. * (p * PI).sin() - 84. * (2. * p * PI).sin(),
        )
    };
    let trail = (0..50)
        .rev()
        .map(|i| {
            let k = i as f32 / 49.;
            let p = ease((t - 40.86 - k * 0.25) / 1.13);
            let (x, y) = point(p);
            let r = 1. + 10. * (1. - k).powi(2);
            let a = (1. - k) * show(t, 40.81, 42.27);
            svgr!(<g opacity={a} transform={Transform::translate(x,y)}>
            <circle r={r*2.8} fill={PASSED} opacity=".06"/>
            <circle r={r} fill={PASSED}/>
            <circle r={r*0.6} fill="#ffffff" opacity=".9"/>
        </g>)
        })
        .collect::<Vec<_>>();
    let p = ease((t - 40.86) / 1.13);
    let (x, y) = point(p);
    svgr!(<g>
        {trail}
        <g opacity={show(t,40.81,42.27)}>
          {glint(x,y,0.88+(p*PI).sin(),[0.27,1.,0.52])}
          {nova(x,y,0.63,80.*t)}
        </g>
    </g>)
}

// The click becomes the light that lands inside the editor. The two screens
// trade places behind it, using the same move as the Mac-to-browser handoff.
fn select_path(t: f32) -> Svgr<'static> {
    let k = ease((t - 34.01) / 1.24);
    let x = mix(797., 1368., k) + 168. * (PI * k).sin();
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
    let r = 0.1 + x.max(1920. - x).hypot(y.max(1080. - y)) * ease(k);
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
    // Let the create-course control stay in view through the spoken invitation.
    // Recover the half-second during the move into the editor, before typing.
    let t = t - 0.53 * ease((t - 32.03) / 1.45) * (1. - ease((t - 35.58) / 1.29));
    let catalog = (t < 34.70).then(|| paths(t, ctx));
    let pick = (33.93..35.42).contains(&t).then(|| select_path(t));
    let mac = (34.25..39.96)
        .contains(&t)
        .then(|| arrive(exercise(t, ctx), (t - 34.25) / 0.66, 885., 550., PETALS[0]));
    let web = (t >= 40.83).then(|| arrive(cloud(t, ctx), (t - 40.83) / 0.77, 1383., 568., PASSED));
    let sync = (t >= 39.19).then(|| sync_panel(t));
    let transfer = (40.81..42.27).contains(&t).then(|| handoff(t));
    svgr!(<g>{catalog}{mac}{pick}{web}{sync}{transfer}</g>)
}
