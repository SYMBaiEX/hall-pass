use super::super::*;
use std::{cell::RefCell, fmt::Write as _};

const WIDTH: f32 = 420.;
const HEIGHT: f32 = 260.;

// Keep only the last plate: changes to any variable or theme invalidate it.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Key {
    topic: u8,
    goal: u8,
    values: [i32; 2],
    palette: [u32; 6],
}

type CachedPlate = Option<(Key, Arc<RenderImage>)>;
thread_local! {
    static PLATE: RefCell<CachedPlate> = const { RefCell::new(None) };
}

#[derive(Clone, Copy)]
struct Ink {
    ink: u32,
    muted: u32,
    panel: u32,
    live: u32,
    amber: u32,
    error: u32,
}

impl Ink {
    fn current() -> Self {
        let c = colors();
        Self {
            ink: c.ink,
            muted: c.soft,
            panel: c.deep,
            live: c.green,
            amber: c.flame,
            error: c.red,
        }
    }

    fn signature(self) -> [u32; 6] {
        [
            self.ink, self.muted, self.panel, self.live, self.amber, self.error,
        ]
    }
}

struct Label {
    x: f32,
    y: f32,
    width: f32,
    size: f32,
    text: String,
    color: u32,
}

fn label(labels: &mut Vec<Label>, rect: [f32; 3], size: f32, text: impl ToString, color: u32) {
    labels.push(Label {
        x: rect[0],
        y: rect[1],
        width: rect[2],
        size,
        text: text.to_string(),
        color,
    });
}

fn tank(out: &mut String, labels: &mut Vec<Label>, c: Ink, goal: u8, values: [i32; 2]) {
    let [rate, minutes] = values;
    let target = if goal == 0 { 72 } else { 90 };
    let pumped = rate * minutes;
    let stored = (36 + pumped).min(100);
    let spill = (36 + pumped - 100).max(0);
    let level = |n: i32| 216. - n as f32 * 1.64;
    let water = level(stored);
    let target_y = level(target);
    let initial = level(36);
    let Ink {
        ink,
        muted,
        panel,
        live,
        amber,
        error,
    } = c;
    write!(out, r##"
      <path d="M41 85h47v-28h54" stroke="#{muted:06x}" stroke-width="18" fill="none" stroke-linejoin="round"/>
      <path d="M41 85h47v-28h54" stroke="#{panel:06x}" stroke-width="11" fill="none" stroke-linejoin="round"/>
      <path d="M50 85h39V57h48" stroke="#{live:06x}" stroke-width="3" fill="none" stroke-dasharray="7 6"/>
      <path d="M128 53l12 4-12 4" fill="none" stroke="#{live:06x}" stroke-width="2"/>
      <circle cx="43" cy="85" r="23" fill="#{panel:06x}" stroke="#{muted:06x}" stroke-width="2"/>
      <path d="M43 66v38M24 85h38M30 72l26 26m-26 0 26-26" stroke="#{muted:06x}" opacity=".75"/>
      <circle cx="43" cy="85" r="7" fill="#{live:06x}"/>
      <rect x="124" y="44" width="154" height="178" rx="12" fill="#{panel:06x}" stroke="#{muted:06x}" stroke-width="2"/>
      <rect x="132" y="{water}" width="138" height="{}" rx="3" fill="#{live:06x}" opacity=".24"/>
      <path d="M132 {water}h138" stroke="#{live:06x}" stroke-width="3"/>
      <path d="M112 {target_y}h170" stroke="#{amber:06x}" stroke-width="2" stroke-dasharray="5 4"/>
      <path d="M132 {initial}h138" stroke="#{muted:06x}" stroke-dasharray="2 4"/>"##, 216. - water).unwrap();
    for n in [0, 25, 50, 75, 100] {
        let y = level(n);
        write!(out, r##"<path d="M282 {y}h9" stroke="#{muted:06x}"/>"##).unwrap();
        label(labels, [294., y - 8., 64.], 12., format!("{n} L"), muted);
    }
    for n in [8, 24, 40, 56, 72, 88] {
        let y = level(n);
        if y > water + 5. {
            write!(
                out,
                r##"<path d="M132 {y}h138" stroke="#{live:06x}" opacity=".18"/>"##
            )
            .unwrap();
        }
    }
    label(labels, [0., 113., 86.], 13., "Pump", muted);
    label(labels, [0., 131., 86.], 13., format!("{rate} L/min"), live);
    label(labels, [124., 7., 154.], 19., format!("{stored} L"), live);
    label(
        labels,
        [112., target_y - 18., 170.],
        11.,
        format!("Target {target} L"),
        amber,
    );
    label(labels, [133., initial + 5., 136.], 11., "Start 36 L", ink);
    label(
        labels,
        [72., 233., 260.],
        12.,
        format!("{rate} L/min × {minutes} min = {pumped} L added"),
        ink,
    );
    if spill > 0 {
        write!(out, r##"<path d="M268 42q40 -5 36 19" fill="none" stroke="#{error:06x}" stroke-width="3" stroke-dasharray="4 4"/>"##).unwrap();
        label(
            labels,
            [301., 9., 110.],
            12.,
            format!("{spill} L spilled"),
            error,
        );
    }
}

fn detector(out: &mut String, labels: &mut Vec<Label>, c: Ink, threshold: i32) {
    let Ink {
        ink,
        muted,
        panel,
        live,
        amber,
        error,
    } = c;
    let observations = [
        (15, false),
        (55, true),
        (35, false),
        (84, true),
        (60, false),
        (20, false),
        (70, true),
        (45, false),
        (95, true),
        (65, false),
    ];
    let level = |score: i32| 210. - score as f32 * 1.57;
    let alert = level(threshold);
    for score in [0, 25, 50, 75, 100] {
        let y = level(score);
        write!(
            out,
            r##"<path d="M23 {y}H390" stroke="#{muted:06x}" opacity=".2"/>"##
        )
        .unwrap();
        label(labels, [0., y - 7., 26.], 10., score, muted);
    }
    write!(out, r##"<rect x="23" y="53" width="367" height="{}" fill="#{live:06x}" opacity=".08"/><path d="M23 {alert}H391" stroke="#{live:06x}" stroke-width="2" stroke-dasharray="4 3"/>"##, alert - 53.).unwrap();
    label(
        labels,
        [276., alert - 19., 114.],
        10.,
        format!("{threshold}% alert"),
        live,
    );
    for (index, (score, storm)) in observations.into_iter().enumerate() {
        let x = 42. + index as f32 * 36.;
        let y = level(score);
        let predicted = score >= threshold;
        let wrong = storm != predicted;
        let color = if wrong {
            error
        } else if predicted {
            live
        } else {
            muted
        };
        write!(out, r##"<path d="M{x} 211V{y}" stroke="#{color:06x}" stroke-width="7" opacity=".4" stroke-linecap="round"/>
            <circle cx="{x}" cy="{y}" r="12" fill="#{panel:06x}" stroke="#{color:06x}" stroke-width="1.5"/>"##).unwrap();
        if storm {
            write!(
                out,
                r##"<path d="M{} {}l8 0-4 7h5l-10 13 3-9h-5z" fill="#{amber:06x}"/>"##,
                x - 3.,
                y - 8.
            )
            .unwrap();
        } else {
            write!(
                out,
                r##"<circle cx="{x}" cy="{y}" r="5" fill="none" stroke="#{ink:06x}"/>"##
            )
            .unwrap();
        }
        label(labels, [x - 17., 220., 34.], 12., score, muted);
        if wrong {
            label(
                labels,
                [x - 18., 237., 36.],
                10.,
                if storm { "Miss" } else { "False" },
                error,
            );
        }
    }
    write!(
        out,
        r##"<path d="M12 14h8l-4 7h6l-10 13 2-9H8z" fill="#{amber:06x}"/>
        <circle cx="183" cy="23" r="6" stroke="#{ink:06x}" fill="none"/>
        <path d="M292 23h18" stroke="#{error:06x}" stroke-width="5"/>"##
    )
    .unwrap();
    label(labels, [25., 14., 120.], 12., "Observed storm", ink);
    label(labels, [192., 14., 47.], 12., "Clear", ink);
    label(labels, [316., 14., 57.], 12., "Error", error);
}

fn turtle(out: &mut String, labels: &mut Vec<Label>, c: Ink, [turn, repeat]: [i32; 2]) {
    let Ink {
        ink,
        muted,
        panel,
        live,
        amber,
        error,
    } = c;
    let mut points = vec![(0_f32, 0_f32)];
    let (mut x, mut y) = (0., 0.);
    for step in 0..repeat {
        let angle = (step * turn) as f32 * std::f32::consts::PI / 180.;
        x += 42. * angle.cos();
        y += 42. * angle.sin();
        points.push((x, y));
    }
    let closes = x.hypot(y) < 0.001;
    let (mut low_x, mut high_x, mut low_y, mut high_y) = (0_f32, 0_f32, 0_f32, 0_f32);
    for &(x, y) in &points {
        low_x = low_x.min(x);
        high_x = high_x.max(x);
        low_y = low_y.min(y);
        high_y = high_y.max(y);
    }
    let scale = 3_f32
        .min(290. / (high_x - low_x).max(42.))
        .min(160. / (high_y - low_y).max(42.));
    let plotted: Vec<_> = points
        .into_iter()
        .map(|(x, y)| {
            (
                210. + (x - (high_x + low_x) / 2.) * scale,
                127. + (y - (high_y + low_y) / 2.) * scale,
            )
        })
        .collect();
    write!(out, r##"<rect x="28" y="37" width="364" height="180" rx="7" fill="#{panel:06x}" stroke="#{muted:06x}" opacity=".85"/>"##).unwrap();
    for i in 0..=18 {
        let x = 30 + i * 20;
        write!(
            out,
            r##"<path d="M{x} 39v176" opacity=".18" stroke="#{muted:06x}"/>"##
        )
        .unwrap();
    }
    for i in 0..=8 {
        let y = 39 + i * 20;
        write!(
            out,
            r##"<path d="M30 {y}h360" opacity=".18" stroke="#{muted:06x}"/>"##
        )
        .unwrap();
    }
    let path: String = plotted
        .iter()
        .enumerate()
        .map(|(index, (x, y))| format!("{}{x:.1} {y:.1}", if index == 0 { "M" } else { "L" }))
        .collect();
    write!(out, r##"<path d="{path}" fill="none" stroke="#{live:06x}" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"/>"##).unwrap();
    for &(x, y) in plotted.iter().take(repeat as usize) {
        write!(
            out,
            r##"<circle cx="{x}" cy="{y}" r="3" fill="#{amber:06x}"/>"##
        )
        .unwrap();
    }
    let (sx, sy) = plotted[0];
    let (ex, ey) = plotted[plotted.len() - 1];
    let heading = (turn * repeat) % 360;
    write!(out, r##"<circle cx="{sx}" cy="{sy}" r="8" fill="none" stroke="#{amber:06x}" stroke-dasharray="2 3"/>
        <g transform="translate({ex} {ey}) rotate({heading})">
        <path d="M-10-6q-5 6 0 12h10l8-6-8-6z" fill="#{panel:06x}" stroke="#{live:06x}" stroke-width="1.5"/>
        <path d="M-9-8l4 5m-4 11 4-5" stroke="#{live:06x}" stroke-width="2" stroke-linecap="round"/>
        <circle cx="6" cy="0" r="4" fill="#{live:06x}"/></g>"##).unwrap();
    label(labels, [28., 10., 140.], 13., "Forward 1 step", muted);
    label(
        labels,
        [260., 10., 132.],
        13.,
        format!("Turn {turn}°"),
        amber,
    );
    label(labels, [28., 234., 58.], 12., "◌ Start", amber);
    label(
        labels,
        [100., 234., 220.],
        12.,
        format!("{repeat} moves · {}° of turns", turn * repeat),
        ink,
    );
    label(
        labels,
        [324., 234., 68.],
        12.,
        if closes { "Closed" } else { "Open" },
        if closes { live } else { error },
    );
}

fn search(out: &mut String, labels: &mut Vec<Label>, c: Ink, goal: u8, probe: i32) {
    let Ink {
        ink,
        muted,
        panel,
        live,
        amber,
        ..
    } = c;
    let low = if goal == 0 { 1 } else { 17 };
    let high = 31;
    let inside = probe >= low && probe <= high;
    let worst = if inside {
        (probe - low).max(high - probe)
    } else {
        high - low + 1
    };
    label(
        labels,
        [20., 10., 180.],
        13.,
        format!("Search range {low}–{high}"),
        ink,
    );
    label(
        labels,
        [245., 10., 155.],
        13.,
        format!("Worst case {worst}"),
        amber,
    );
    for n in 1..=31 {
        let x = 20 + ((n - 1) % 8) * 48;
        let y = 45 + ((n - 1) / 8) * 44;
        let active = n >= low;
        let remaining = active
            && (!inside
                || if probe < 23 {
                    n > probe
                } else if probe > 23 {
                    n < probe
                } else {
                    n == probe
                });
        let chosen = inside && n == probe;
        let color = if chosen {
            amber
        } else if remaining {
            live
        } else {
            muted
        };
        let fill = if chosen { amber } else { panel };
        let opacity = if active { 1. } else { 0.32 };
        let fill_opacity = if chosen {
            0.24
        } else if remaining {
            0.8
        } else {
            0.4
        };
        write!(out, r##"<rect x="{x}" y="{y}" width="40" height="34" rx="5" fill="#{fill:06x}" fill-opacity="{fill_opacity}" stroke="#{color:06x}" stroke-width="{}" opacity="{opacity}"/>"##, if chosen { 2 } else { 1 }).unwrap();
        if active && !chosen && !remaining {
            write!(
                out,
                r##"<path d="M{} {}l16 16" stroke="#{muted:06x}" stroke-width="1" opacity=".5"/>"##,
                x + 12,
                y + 9
            )
            .unwrap();
        }
        label(labels, [x as f32, y as f32 + 8., 40.], 14., n, color);
    }
    for (x, color, name, width) in [
        (20, amber, "Probe", 62.),
        (106, live, "Still possible", 96.),
        (225, muted, "Ruled out", 88.),
    ] {
        write!(out, r##"<rect x="{x}" y="234" width="12" height="12" rx="2" stroke="#{color:06x}" fill="none"/>"##).unwrap();
        label(labels, [x as f32 + 14., 230., width], 12., name, ink);
    }
}

pub(super) fn drawing(topic: &str, goal: u8, values: [i32; 2], width: f32) -> Div {
    let c = Ink::current();
    let mut labels = Vec::new();
    let mut svg = String::from(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="420" height="260" viewBox="0 0 420 260">"#,
    );
    let topic = match topic {
        "Math" => {
            tank(&mut svg, &mut labels, c, goal, values);
            0
        }
        "AI" => {
            detector(&mut svg, &mut labels, c, values[0]);
            1
        }
        "Coding" => {
            turtle(&mut svg, &mut labels, c, values);
            2
        }
        "Logic" => {
            search(&mut svg, &mut labels, c, goal, values[0]);
            3
        }
        _ => return div(),
    };
    svg.push_str("</svg>");
    let key = Key {
        topic,
        goal,
        values,
        palette: c.signature(),
    };
    let image = PLATE.with_borrow_mut(|plate| {
        if let Some((cached, image)) = plate.as_ref() {
            if *cached == key {
                return image.clone();
            }
        }
        let image = artwork::raster(&svg, WIDTH as u32, HEIGHT as u32, false);
        *plate = Some((key, image.clone()));
        image
    });
    let width = width.min(WIDTH);
    let scale = width / WIDTH;
    let height = HEIGHT * scale;
    div()
        .relative()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .child(img(image).size_full())
        .children(labels.into_iter().map(|v| {
            txt(v.text, (v.size * scale).round().max(9.) as u16, v.color)
                .absolute()
                .left(px(v.x * scale))
                .top(px(v.y * scale))
                .w(px(v.width * scale))
                .text_center()
                .line_height(relative(1.))
        }))
}
