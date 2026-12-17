//! A turn is a snapshot. Past recommendations and weekly counts must not
//! silently change when a learner completes another lesson.
use super::*;
use rig::Emotion;

pub(super) const THINK_MS: u64 = 440;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Offer {
    pub kind: String,
    pub value: String,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Turn {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub offers: Vec<Offer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent_at: Option<chrono::DateTime<chrono::Utc>>,
    pub question: String,
    pub reply: String,
    pub topic: Choice,
    pub lesson: Option<String>,
}

impl Turn {
    // A single recommendation is a useful topic for the next question even
    // after restarting. Don't guess which lesson a comparison refers to.
    pub fn focus_lesson(&self) -> Option<&str> {
        if self.topic == AgentReply {
            let mut lessons = self.offers.iter().filter(|o| o.kind == "lesson");
            if let Some(only) = lessons.next()
                && lessons.next().is_none()
            {
                return Some(&only.value);
            }
        }
        match self.topic {
            LessonHint | LessonTask | AgentReply => self.lesson.as_deref(),
            _ => None,
        }
    }

    pub fn emotion(&self) -> Emotion {
        match self.topic {
            Answer(i, n) if QUIZ[i].correct == n => Emotion::Celebrating,
            Answer(..) | Hint(_) | Stuck | LessonHint => Emotion::Encouraging,
            Win => Emotion::Celebrating,
            Hello | CheckIn | Introduce | Thanks => Emotion::Greeting,
            _ => Emotion::Curious,
        }
    }

    pub fn duration(&self) -> u64 {
        (self.reply.len() as u64 * 20).clamp(560, 2600)
    }

    // Drive the face from the same text clock as the bubbles. Closed
    // consonants and punctuation break the rhythm between vowel shapes.
    pub fn speech(&self, ms: u64) -> V {
        let Some(t) = ms.checked_sub(THINK_MS) else {
            return V::default();
        };
        if t >= self.duration() || self.reply.is_empty() {
            return V::default();
        }
        let cursor = self.reply.len() as u64 * t / self.duration();
        let beat = (t as f32 * 0.032).sin() * 0.5 + 0.5;
        match self.reply.as_bytes()[cursor as usize].to_ascii_lowercase() {
            b'm' | b'b' | b'p' | b' ' | b'.' | b',' | b'?' | b'!' => V::default(),
            b'u' | b'o' => V(0.72, 1., 0.),
            b'a' | b'e' | b'i' => V(0.96, 0., 0.),
            _ => V(0.16 + 0.63 * beat, 0.15, 0.),
        }
    }

    // Reveal whole words, including combining marks and joined emoji.
    pub fn visible(&self, ms: u64) -> &str {
        if ms < THINK_MS {
            return "";
        }
        let duration = self.duration();
        let end = self.reply.len() as u64 * (ms - THINK_MS).min(duration) / duration;
        self.reply
            .split_at(
                self.reply
                    .match_indices(' ')
                    .find(|(i, _)| *i >= end as usize)
                    .map_or(self.reply.len(), |(i, _)| i),
            )
            .0
    }
}

impl Turn {
    pub fn valid(&self) -> bool {
        match self.topic {
            Quiz(i) | Hint(i) => i < QUIZ.len(),
            Answer(i, n) => QUIZ.get(i).is_some_and(|q| n < q.options.len()),
            Next | Progress | Explore | Hello | CheckIn | LessonTask | LessonHint | Introduce
            | Thanks | Win | Stuck | Unknown | AgentReply | Interrupted => true,
            _ => false,
        }
    }
}

pub(super) fn greeting(id: Character) -> &'static str {
    match id {
        Character::Wisp => "Want to pick up where you left off, or try a quick puzzle?",
        Character::Kip => "Ready for a little mission? I can find our next lesson.",
        Character::Luma => "Let’s dive in together. How about a warm-up question?",
        Character::Byte => "I’ve got a puzzle for you. Say “quiz me” when you’re ready.",
        Character::Puff => "We can take this one small step at a time. What’s on your mind?",
        Character::Sol => "Let’s brighten up your study break. Want to see how far you’ve come?",
    }
}

pub(super) fn contextual(text: &str, last: Choice, studying: bool) -> Choice {
    let topic = interpret(text, last);
    if !studying {
        return topic;
    }
    let lower = text.to_lowercase();
    let mentions = |terms: &[&str]| terms.iter().any(|s| lower.contains(s));
    if mentions(&["lesson hint", "hint for this lesson", "hint for the lesson"]) {
        return LessonHint;
    }
    if mentions(&[
        "assignment",
        "current lesson",
        "this lesson",
        "what am i working on",
        "what do i do",
        "my task",
        "what lesson",
    ]) {
        return LessonTask;
    }
    if topic == Stuck
        || (topic == Explore && mentions(&["help"]))
        || (topic == Unknown && mentions(&["explain", "clue"]))
    {
        return LessonHint;
    }
    topic
}

pub(super) fn interpret(text: &str, last: Choice) -> Choice {
    let lower = text.to_lowercase();
    let words: Vec<_> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let has = |terms: &[&str]| words.iter().any(|word| terms.contains(word));
    let stuck = has(&[
        "stuck",
        "confused",
        "frustrated",
        "hard",
        "difficult",
        "lost",
        "hint",
        "struggling",
        "overwhelmed",
        "sad",
        "wrong",
        "upset",
        "failed",
        "tired",
        "discouraged",
        "unhappy",
    ]) || lower.contains("don’t understand")
        || lower.contains("don't understand")
        || lower.contains("not happy")
        || lower.contains("can’t do")
        || lower.contains("can't do");
    if let Quiz(i) | Hint(i) = last {
        if let Some(n) = QUIZ[i]
            .options
            .iter()
            .position(|answer| words.contains(answer))
        {
            return Answer(i, n);
        }
        if stuck
            || has(&["help", "explain", "clue"])
            || words.iter().any(|w| w.parse::<i32>().is_ok())
        {
            return Hint(i);
        }
    }
    if stuck {
        return Stuck;
    }
    if lower.contains("how are you") || lower.contains("how do you feel") {
        return CheckIn;
    }
    if lower.contains("your name") || lower.contains("who are you") {
        return Introduce;
    }
    if has(&[
        "yay",
        "hooray",
        "passed",
        "solved",
        "finished",
        "won",
        "happy",
        "completed",
    ]) || lower.contains("did it")
        || lower.contains("got it")
    {
        return Win;
    }
    if has(&["quiz", "puzzle", "question", "riddle", "trivia"])
        || (matches!(last, Answer(..)) && has(&["more", "another", "again"]))
    {
        return Quiz(match last {
            Answer(i, _) | Quiz(i) | Hint(i) => (i + 1) % QUIZ.len(),
            _ => 0,
        });
    }
    if has(&[
        "goal", "goals", "progress", "week", "streak", "doing", "stats",
    ]) {
        return Progress;
    }
    if has(&[
        "practice", "browse", "find", "search", "paths", "courses", "help", "explore",
    ]) {
        return Explore;
    }
    if has(&[
        "next", "study", "start", "lesson", "resume", "continue", "learn",
    ]) {
        return Next;
    }
    if has(&["thank", "thanks", "ty", "awesome"]) {
        return Thanks;
    }
    if has(&["hi", "hello", "hey", "howdy", "morning"]) {
        return Hello;
    }
    Unknown
}

// Provider input is scoped to the selected conversation. Keep desktop
// entities, exercise solutions, editor buffers and other threads out of it.
pub(super) struct LessonContext<'a> {
    pub key: &'a str,
    pub title: &'a str,
    pub task: &'a str,
    pub hint: &'a str,
}
pub(super) struct Request<'a> {
    pub guide: Character,
    pub nickname: &'a str,
    pub learner: &'a str,
    pub input: &'a str,
    pub action: Choice,
    pub history: &'a [Turn],
    pub lesson: Option<LessonContext<'a>>,
    pub next: Option<(String, &'a str, &'a str)>,
    pub week: Option<(learning::Week, bool)>,
}

pub(super) trait Provider {
    fn status(&self) -> &'static str;
    fn reply(&self, request: Request<'_>) -> Turn;
}

pub(super) struct Scripted;
impl Provider for Scripted {
    fn status(&self) -> &'static str {
        "Scripted replies · On this device"
    }
    fn reply(&self, request: Request<'_>) -> Turn {
        let Request {
            guide: id,
            nickname: name,
            learner,
            input,
            action,
            history,
            lesson: current,
            next,
            week,
        } = request;
        let topic = action;
        let mut lesson = None;
        let (question, reply) = match topic {
            LessonHint | LessonTask => {
                let hint = topic == LessonHint;
                let question = if hint {"Can I get a lesson hint?"} else {"What’s my assignment?"};
                let reply = if let Some(item) = current {
                    lesson=Some(item.key.to_owned());
                    let copy = if hint { item.hint } else { item.task };
                    format!("{} — {}",item.title,copy.trim())
                } else {
                    "Open a lesson and I’ll help with the assignment.".into()
                };
                (question,reply)
            }
            Next => {
                let reply = if let Some((key, course, title))=next {
                        lesson = Some(key);
                        format!("Let’s pick up with “{}” in {}. Want to try it together?", title, course)
                    } else {
                        "Let’s find a module in the marketplace.".into()
                    };
                ("What should I study next?",reply)
            }
            Progress => {
                let (week,studied_today)=week.expect("Progress includes the weekly snapshot");
                let tip = if week.days >= week.target {
                    "You hit your goal!"
                } else if studied_today {
                    "Today already counts. Come back tomorrow to add another day."
                } else {
                    "Submit one attempt today to add a day."
                };
                ("How am I doing?", format!("Weekly goal · {} of {} days. {tip}", week.days, week.target))
            }
            Explore => ("Help me find something", "I can take you to a lesson, a learning path or the practice queue. Which sounds good?".into()),
            Quiz(i) => ("Quiz me", QUIZ[i].prompt.into()),
            Hint(i) => ("Give me a hint", QUIZ[i].hint.into()),
            Answer(i,n) => {
                let q = &QUIZ[i];
                let result = if q.correct == n { "You got it!" } else { "Good try. Let’s walk through it." };
                (q.options[n], format!("{result} {}", q.explanation))
            }
            Introduce => ("Who are you?",format!("I’m {name}, your study guide. I keep track of where you left off and have a few puzzles we can try together.")),
            CheckIn => ("How are you?",match id {
                Character::Wisp => "Floating a little higher now that you’re here! How’s studying going?",
                Character::Kip => "Helmet on, scarf flying. Ready for a mission! What are we studying?",
                Character::Luma => "I just did a loop through the stars. Feeling pretty good! How about you?",
                Character::Byte => "Fully charged! I’ve been saving a puzzle for you. Want to try it?",
                Character::Puff => "Cozy in my jacket. I’m glad you stopped by. How’s your day going?",
                Character::Sol => "Sunny with a good chance of a study break. How are you feeling?",
            }.into()),
            Hello if !history.is_empty() => ("Hey there!",format!("Welcome back! {}",greeting(id))),
            Hello => ("Hey there!", if learner.trim().is_empty() {
                "Hey! I’m happy you’re here. How’s studying going?".into()
            } else {
                format!("Hey, {}! How’s studying going?", learner.trim())
            }),
            Stuck => ("I’m stuck", "Let’s slow it down. What did you expect to happen? Try the smallest example you can, then compare what you got with your prediction.".into()),
            Win => ("I did it!", "Yes! Take a second to enjoy that. Can you explain the trick that made it click? Try it once more while it’s fresh.".into()),
            Thanks => ("Thanks!", "Anytime! I’m glad we got to work on this together.".into()),
            Unknown => ("", "I only know a few study prompts so far. Try “quiz me”, “I’m stuck” or “show my progress”. You can also search your courses.".into()),
            _ => unreachable!("only dialogue choices produce turns"),
        };
        Turn {
            offers: vec![],
            sent_at: None,
            question: if input.is_empty() { question } else { input }.into(),
            reply,
            topic,
            lesson,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Choice::*, THINK_MS, Turn, interpret};
    #[test]
    fn replies_follow_the_question_and_recognize_whole_words() {
        assert_eq!(interpret("this", Start), Unknown);
        assert_eq!(interpret("Hey there", Start), Hello);
        assert_eq!(interpret("I’m stuck", Start), Stuck);
        assert_eq!(interpret("I did it!", Start), Win);
        assert_eq!(interpret("I finished a lesson!", Start), Win);
        assert_eq!(interpret("how are you doing?", Start), CheckIn);
        assert_eq!(interpret("I'm not happy", Start), Stuck);
        assert_eq!(interpret("help", Quiz(0)), Hint(0));
        assert_eq!(interpret("I think 16!", Hint(0)), Answer(0, 2));
        assert_eq!(interpret("another", Answer(0, 2)), Quiz(1));
        assert_eq!(interpret("How’s my progress?", Start), Progress);
        assert_eq!(interpret("16", Start), Unknown);
    }
    #[test]
    fn lesson_help_is_scoped_and_distinct_from_quiz_hints() {
        use super::contextual;
        assert_eq!(contextual("Hint please", Start, true), LessonHint);
        assert_eq!(contextual("Hint please", Quiz(1), true), Hint(1));
        assert_eq!(contextual("lesson hint", Quiz(1), true), LessonHint);
        assert_eq!(contextual("What am I working on?", Start, true), LessonTask);
        assert_eq!(contextual("next lesson", Start, true), Next);
        assert_eq!(contextual("hint", Start, false), Stuck);
    }
    #[test]
    fn reveal_whole_words() {
        let t = Turn {
            offers: vec![],
            sent_at: None,
            question: "Hello".into(),
            reply: "Hi 🌙 let’s begin!".into(),
            topic: Hello,
            lesson: None,
        };
        assert_eq!(t.visible(0), "");
        assert_eq!(t.speech(0), super::V::default());
        assert_eq!(t.speech(1600), super::V::default());
        assert!((THINK_MS..1600).any(|ms| t.speech(ms).0 > 0.9));
        for ms in THINK_MS..1600 {
            let partial = t.visible(ms);
            assert!(t.reply[partial.len()..].starts_with(' ') || partial == t.reply);
        }
        assert_eq!(t.visible(1600), t.reply);
    }
}
