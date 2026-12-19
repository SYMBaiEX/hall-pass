//! Live replies only. Repainting or loading a saved turn cannot start a voice.
use super::{Character, V, dialogue::THINK_MS, ink::Ink, speech::Score};
use std::time::{Duration, Instant};

// Simple replies appear with the first ink frame. Rich text renders immediately.
pub(super) fn visible_stream(text: &str, elapsed: u64) -> &str {
    if elapsed < THINK_MS && Ink::simple(text) {
        ""
    } else {
        text
    }
}

#[derive(Default)]
pub(super) struct Spoken {
    current: Option<Phrase>,
    stream: Option<Stream>,
    queued: Option<Score>,
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    output: super::super::audio::Output,
}

struct Phrase {
    start: Instant,
    score: Score,
    started: bool,
}

// Read the same cumulative reply the learner sees. Coalesce token bursts into
// one short phrase and never replay a provider's replacement snapshot.
#[derive(Default)]
struct Stream {
    through: usize,
    voiced: bool,
}

impl Stream {
    fn next(&mut self, character: Character, text: &str) -> Option<Score> {
        if text.len() <= self.through {
            return None;
        }
        let fresh = &text[text.ceil_char_boundary(self.through)..];
        self.through = text.len();
        let snippet = fresh[..fresh.floor_char_boundary(192)].trim();
        let duration = (snippet.chars().count() as u32 * 24).clamp(120, 320);
        let score = Score::phrase_for(character as u8, snippet, duration);
        if score.duration() == 0 {
            return None;
        }
        self.voiced = true;
        Some(score)
    }
}

impl Spoken {
    pub fn cancel(&mut self) {
        self.stream = None;
        self.queued = None;
        self.current = None;
        self.silence();
    }

    fn silence(&mut self) {
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        self.output.stop();
    }

    pub fn say(&mut self, start: Instant, score: Score) {
        self.cancel();
        self.current = Some(Phrase {
            start,
            score,
            started: false,
        });
    }

    // The tour card first becomes visible after the flight. Its clock starts
    // on that frame, even if the guide had to cross the entire window.
    pub fn queue_tour(&mut self, score: Score) {
        self.cancel();
        self.queued = Some(score);
    }

    pub fn begin_stream(&mut self) {
        self.cancel();
        self.stream = Some(Stream::default());
    }

    pub fn abort_stream(&mut self) {
        if self.stream.is_some() {
            self.cancel();
        }
    }

    pub fn finish_stream(&mut self, now: Instant, character: Character, text: &str) {
        let Some(mut stream) = self.stream.take() else {
            return; // Hidden or interrupted while waiting for the provider.
        };
        if stream.voiced {
            self.queued = stream.next(character, text);
        } else {
            // Even a streaming provider can complete in the first polling tick.
            self.say(now, Score::phrase_for(character as u8, text, 0));
        }
    }

    pub fn frame(
        &mut self,
        now: Instant,
        character: Character,
        muted: bool,
        visible_text: &str,
    ) -> V {
        if muted {
            self.silence();
        }
        if let Some(phrase) = &self.current {
            let Some(age) = now.checked_duration_since(phrase.start) else {
                return V::default();
            };
            if age >= Duration::from_millis(phrase.score.duration().into()) {
                self.current = None;
            }
        }
        if self.current.is_none() {
            let next = self
                .queued
                .take()
                .or_else(|| self.stream.as_mut()?.next(character, visible_text));
            self.current = next.map(|score| Phrase {
                start: now,
                score,
                started: false,
            });
        }
        let Some(phrase) = &mut self.current else {
            self.silence();
            return V::default();
        };
        let ms = now.duration_since(phrase.start).as_millis() as u32;
        if muted {
            phrase.started = false;
        } else if !phrase.started {
            phrase.started = true;
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            if !cfg!(any(test, feature = "visual-tests")) {
                let pcm = phrase.score.audio(character as u8);
                let offset = (ms * super::super::voice::RATE / 1000) as usize;
                self.output.play(&pcm[offset..]);
            }
        }
        let (jaw, round) = phrase.score.mouth(ms);
        V(jaw, round, 0.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Character::Wisp;

    #[test]
    fn mute_stops_output_without_restarting_or_freezing_the_jaw() {
        let mut reply = Spoken::default();
        let now = Instant::now();
        let start = now + Duration::from_millis(440);
        reply.say(start, Score::phrase_for(Wisp as u8, "Ouch!", 560));
        assert_eq!(reply.frame(now, Wisp, false, ""), V::default());
        reply.frame(start, Wisp, false, "");
        let speaking = start + Duration::from_millis(42);
        let face = reply.frame(speaking, Wisp, true, "");
        assert!(face.0 > 0.);
        assert!(!reply.current.as_ref().unwrap().started);
        assert_eq!(reply.frame(speaking, Wisp, false, ""), face);
        assert!(reply.current.as_ref().unwrap().started);
        reply.cancel();
        assert_eq!(reply.frame(speaking, Wisp, false, ""), V::default());
    }

    #[test]
    fn complete_before_ink_uses_one_full_phrase() {
        let mut reply = Spoken::default();
        let now = Instant::now();
        let text = "Here is one way to solve your next exercise.";
        reply.begin_stream();
        let early = visible_stream(text, THINK_MS - 1);
        assert_eq!(early, "");
        assert_eq!(visible_stream(text, THINK_MS), text);
        assert_eq!(visible_stream("**rich**", 0), "**rich**");
        assert_eq!(reply.frame(now, Wisp, false, early), V::default());
        reply.finish_stream(now, Wisp, text);
        let duration = reply.current.as_ref().unwrap().score.duration();
        assert_eq!(duration, Score::phrase_for(Wisp as u8, text, 0).duration());
        assert!(duration > 320);
        reply.frame(now + Duration::from_secs(5), Wisp, false, text);
        assert!(reply.current.is_none() && reply.queued.is_none());
    }

    #[test]
    fn streaming_replacements_do_not_replay_and_only_one_tail_is_queued() {
        let mut reply = Spoken::default();
        let start = Instant::now();
        reply.begin_stream();
        reply.frame(start, Wisp, false, "Hi");
        let later = start + Duration::from_secs(1);
        reply.frame(later, Wisp, false, "Hi");
        assert!(reply.current.is_none());
        // A replacement may change the UTF-8 boundary at the cursor.
        reply.frame(later, Wisp, false, "旅 here");
        assert!(reply.current.is_some());
        reply.finish_stream(later, Wisp, &"旅 here".repeat(1000));
        assert!(reply.queued.as_ref().unwrap().duration() <= 320);
        reply.frame(later + Duration::from_millis(330), Wisp, false, "");
        assert!(reply.current.is_some() && reply.queued.is_none());
        reply.frame(later + Duration::from_secs(1), Wisp, false, "");
        assert!(reply.current.is_none());
    }

    #[test]
    fn hide_or_abort_disarms_late_tokens_and_completion() {
        let mut reply = Spoken::default();
        let now = Instant::now();
        reply.begin_stream();
        reply.frame(now, Wisp, false, "Hello");
        reply.cancel();
        reply.finish_stream(now, Wisp, "Hello there!");
        assert_eq!(reply.frame(now, Wisp, false, "Late token"), V::default());
        assert!(reply.stream.is_none() && reply.current.is_none() && reply.queued.is_none());
    }

    #[test]
    fn tour_is_spoken_once_on_landing_and_cancellable_in_flight() {
        let mut reply = Spoken::default();
        let tour = || Score::phrase_for(Wisp as u8, "Your next lesson", 0);
        reply.begin_stream();
        reply.queue_tour(tour());
        // A provider error arriving in flight belongs to the old chat.
        reply.abort_stream();
        assert!(reply.current.is_none());
        let landed = Instant::now() + Duration::from_secs(5);
        reply.frame(landed, Wisp, false, "");
        assert_eq!(reply.current.as_ref().unwrap().start, landed);
        reply.frame(landed + Duration::from_secs(5), Wisp, false, "");
        assert!(reply.current.is_none());
        reply.queue_tour(tour());
        reply.cancel();
        reply.frame(landed, Wisp, false, "");
        assert!(reply.current.is_none());
    }
}
