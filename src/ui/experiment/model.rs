//! Deterministic experiment models shared by the desktop and browser GPUI hosts.

#[derive(Clone, Copy)]
enum Topic {
    Math,
    AI,
    Coding,
    Logic,
}

impl Topic {
    fn from_name(topic: &str) -> Self {
        match topic {
            "Math" => Self::Math,
            "AI" => Self::AI,
            "Coding" => Self::Coding,
            "Logic" => Self::Logic,
            _ => unreachable!("Unexpected experiment topic"),
        }
    }
}

pub(super) struct Control {
    pub(super) label: &'static str,
    pub(super) unit: &'static str,
    pub(super) min: i32,
    pub(super) max: i32,
    pub(super) step: i32,
    pub(super) value: i32,
}

pub(super) struct Scene {
    pub(super) title: &'static str,
    pub(super) brief: &'static str,
    pub(super) question: &'static str,
    pub(super) controls: Vec<Control>,
    pub(super) metric: String,
    pub(super) explanation: String,
    pub(super) tip: String,
    pub(super) solved: bool,
}

type ControlSpec = (&'static str, &'static str, i32, i32, i32, i32);

fn controls(specs: &[ControlSpec], values: [Option<i32>; 2]) -> (Vec<Control>, bool) {
    let mut valid = true;
    let controls = specs
        .iter()
        .zip(values)
        .map(|(&(label, unit, min, max, step, initial), supplied)| {
            let raw = supplied.unwrap_or(initial);
            let bounded = raw.clamp(min, max);
            let value = (min + (bounded - min + step / 2) / step * step).clamp(min, max);
            valid &= value == raw;
            Control {
                label,
                unit,
                min,
                max,
                step,
                value,
            }
        })
        .collect();
    (controls, valid)
}

pub(super) fn lesson(topic: &str, goal: u8, values: [Option<i32>; 2]) -> Scene {
    let extension = goal == 1;
    match Topic::from_name(topic) {
        Topic::Math => math(extension, values),
        Topic::AI => detector(extension, values),
        Topic::Coding => turtle(extension, values),
        Topic::Logic => search(extension, values),
    }
}

fn math(extension: bool, values: [Option<i32>; 2]) -> Scene {
    let (controls, valid) = controls(
        &[
            ("Pump flow", "L/min", 1, 12, 1, 3),
            ("Pump time", "min", 1, 8, 1, 4),
        ],
        values,
    );
    let rate = controls[0].value;
    let minutes = controls[1].value;
    let target = if extension { 90 } else { 72 };
    let pumped = rate * minutes;
    let total = 36 + pumped;
    let stored = total.min(100);
    let spill = (total - 100).max(0);
    let gap = target - stored;
    let metric = if spill > 0 {
        format!("{stored} L stored · {spill} L overflow")
    } else {
        format!("{stored} of {target} L")
    };
    let result = if spill > 0 {
        format!("The 100 L capacity is exceeded by {spill} L.")
    } else {
        format!("The final level is {stored} L.")
    };
    let tip = if spill > 0 {
        "Decrease the flow or time to avoid spilling water."
    } else if gap > 0 {
        "Increase the amount pumped by adjusting flow or time."
    } else if gap < 0 {
        "Less water is needed. Decrease flow or pumping time."
    } else {
        "The target is exact. Flow multiplied by time gives the volume added."
    };
    Scene {
        title: "Fill the water tank",
        brief: "A community garden tank starts with 36 litres. The pump has a steady, adjustable flow.",
        question: if extension {
            "The garden needs a little more water. Bring the same starting tank to exactly 90 litres."
        } else {
            "Bring the tank to exactly 72 litres without spilling."
        },
        controls,
        metric,
        explanation: format!(
            "The tank started with 36 L. Pumping at {rate} L/min for {minutes} minutes adds {pumped} L. {result}"
        ),
        tip: tip.into(),
        solved: valid && total == target,
    }
}

// Fixed observations with ground truth from the web model. A score is a
// detector output, not a measured probability of any individual storm.
const OBSERVATIONS: [(i32, bool); 10] = [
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

fn detector(extension: bool, values: [Option<i32>; 2]) -> Scene {
    let initial = if extension { 50 } else { 80 };
    let (controls, valid) = controls(&[("Alert threshold", "%", 30, 90, 5, initial)], values);
    let threshold = controls[0].value;
    let mut caught = 0;
    let mut missed = 0;
    let mut false_alerts = 0;
    for (score, storm) in OBSERVATIONS {
        match (storm, score >= threshold) {
            (true, true) => caught += 1,
            (true, false) => missed += 1,
            (false, true) => false_alerts += 1,
            (false, false) => {}
        }
    }
    let missed_limit = if extension { 1 } else { 0 };
    let false_limit = if extension { 0 } else { 2 };
    let solved = missed <= missed_limit && false_alerts <= false_limit;
    let tip = if solved {
        "The detector meets both limits in this sample."
    } else if missed > missed_limit {
        "Lowering the threshold catches more storms, but can add false alerts."
    } else {
        "Raising the threshold reduces false alerts, but can miss storms."
    };
    Scene {
        title: "Tune a storm detector",
        brief: "A weather station recorded ten cases. Its detector gives each one a score, and raises an alert at or above your threshold.",
        question: if extension {
            "The town can tolerate at most one missed storm, but wants no false alerts."
        } else {
            "Detect all four observed storms with at most two false alerts."
        },
        controls,
        metric: format!(
            "{caught}/4 storms detected · {false_alerts} false alerts · {missed} missed"
        ),
        explanation: format!(
            "The detector raises an alert when a score is at least {threshold}%. On these 10 observed cases, {caught} of 4 storms are detected; {missed} storms are missed and {false_alerts} clear cases trigger false alerts."
        ),
        tip: tip.into(),
        solved: valid && solved,
    }
}

fn turtle(extension: bool, values: [Option<i32>; 2]) -> Scene {
    let (initial_turn, initial_repeat, sides) = if extension { (120, 3, 6) } else { (90, 4, 3) };
    let (controls, valid) = controls(
        &[
            ("Turn after each move", "°", 30, 150, 15, initial_turn),
            ("Repeat the move", "moves", 3, 12, 1, initial_repeat),
        ],
        values,
    );
    let turn = controls[0].value;
    let repeat = controls[1].value;
    let total_turn = turn * repeat;
    // Equal nonzero turns produce a closed trail precisely when the
    // accumulated turn is a whole number of revolutions.
    let closes = total_turn % 360 == 0;
    let solved = repeat == sides && total_turn == 360 && closes;
    let position = if closes {
        "It returned to its starting point."
    } else {
        "It ended away from its starting point."
    };
    let result = if solved {
        "The path has the requested number of equal sides."
    } else {
        "The selected repeat count and turn have not yet made the requested regular shape."
    };
    let tip = if solved {
        "One full turn is distributed equally over the sides of this shape."
    } else if repeat != sides {
        "Choose one move for each side of the shape."
    } else {
        "A closed regular shape distributes one full turn over its repeated corners."
    };
    Scene {
        title: "Program a drawing turtle",
        brief: "Each instruction moves the turtle one equal step forward, then turns it. Change the repeated instructions and watch the trail.",
        question: if extension {
            "Change the program to draw a regular, closed six-sided shape in exactly six moves."
        } else {
            "Draw a closed triangle using exactly three moves."
        },
        controls,
        metric: format!(
            "{repeat} moves · {total_turn}° of total turning · {} path",
            if closes { "closed" } else { "open" }
        ),
        explanation: format!(
            "The turtle moved forward one equal step and turned {turn}° each time, repeating {repeat} times. {position} {result}"
        ),
        tip: tip.into(),
        solved: valid && solved,
    }
}

fn search(extension: bool, values: [Option<i32>; 2]) -> Scene {
    let initial = if extension { 17 } else { 7 };
    let (controls, valid) = controls(&[("Probe number", "", 1, 31, 1, initial)], values);
    let probe = controls[0].value;
    let low = if extension { 17 } else { 1 };
    let high = 31;
    let secret = 23;
    let inside = (low..=high).contains(&probe);
    let left = if inside { probe - low } else { high - low + 1 };
    let right = if inside { high - probe } else { high - low + 1 };
    let worst = left.max(right);
    let goal = (high - low) / 2;
    let comparison = if !inside {
        "Outside the search interval"
    } else if probe < secret {
        "The target is higher"
    } else if probe > secret {
        "The target is lower"
    } else {
        "The probe found the target"
    };
    let solved = inside && worst == goal;
    let metric = if inside {
        format!("{comparison} · at most {worst} candidates could remain")
    } else {
        comparison.into()
    };
    let explanation = if inside {
        format!(
            "Probing {probe} leaves {left} possible numbers below it and {right} above it. {comparison} for this example. Before you know the comparison, the larger group of {worst} is the worst case."
        )
    } else {
        format!(
            "The current range is {low} to {high}. Choose a number inside that interval before comparing."
        )
    };
    let tip = if solved {
        "Both sides are balanced. This guarantees the smallest possible worst case."
    } else {
        "Look for a probe that leaves the two sides as close in size as possible."
    };
    Scene {
        title: "Split a search range",
        brief: "A hidden number lies within a sorted range. Each probe tells you higher, lower, or exact.",
        question: if extension {
            "The first example tells you to look in 17–31. Choose the next probe that guarantees at most seven numbers remain."
        } else {
            "Choose a first probe that guarantees at most 15 possible numbers remain."
        },
        controls,
        metric,
        explanation,
        tip: tip.into(),
        solved: valid && solved,
    }
}
