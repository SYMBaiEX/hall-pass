//! A reply has one clock for the ink, mouth and sound. Only newly delivered
//! text is scored. There is no audio, transcript copy or timer on an idle rig.
use super::voice;

/// GPUI indexes glyphs by UTF-8 byte. Never give half a character a new time.
pub fn onsets(text: &str, duration_ms: u32) -> Vec<f32> {
    let mut total = 0f32;
    let mut times = Vec::with_capacity(text.len());
    for ch in text.chars() {
        times.extend(std::iter::repeat_n(total, ch.len_utf8()));
        total += match ch {
            '?' | '!' | '.' | '…' | '。' | '！' | '？' => 5.4,
            ',' | '—' | '\n' | '，' | '、' => 3.2,
            ' ' => 0.62,
            _ => 1.,
        };
    }
    for time in &mut times {
        *time *= duration_ms as f32 / total.max(1.);
    }
    times
}

/// Time for the text reveal. Count characters instead of bytes so accented
/// phrases and CJK text do not get arbitrary extra beats.
pub fn reading_ms(text: &str) -> u32 {
    (text.chars().take(84).count() as u32 * 31).clamp(560, 2600)
}

struct Beat {
    at: u32,
    length: u32,
    seed: u32,
    round: f32,
    pitch: f32,
    accent: f32,
    inflection: f32,
}

#[derive(Default)]
pub struct Score(Vec<Beat>);

impl Score {
    pub fn phrase_for(id: u8, text: &str, duration_ms: u32) -> Self {
        let duration = if duration_ms == 0 {
            reading_ms(text)
        } else {
            duration_ms.min(2600)
        };
        Self::timed(id, text, duration, &onsets(text, duration))
    }

    pub fn timed(id: u8, text: &str, duration: u32, times: &[f32]) -> Self {
        // Strong and weak syllables alternate differently for each character.
        // A phrase begins afresh at punctuation, even inside a streamed reply.
        let rhythm: &[u32] = match id {
            1 => &[70, 93, 63, 121, 78], // Kip bounces ahead of the beat.
            2 => &[142, 86, 112, 77],    // Luma glides into a softer answer.
            3 => &[75, 75, 124, 75],     // Byte speaks in clocked pairs.
            4 => &[145, 99, 134],        // Puff takes a little longer.
            5 => &[84, 132, 69, 77, 114],
            _ => &[87, 73, 135, 104, 82],
        };
        let mut beats: Vec<Beat> = Vec::new();
        let mut seed = 0x68bc_21ebu32.wrapping_mul(1 + id as u32);
        let mut next = 0;
        let mut syllable = 0;
        for (index, ch) in text.char_indices() {
            let at = times[index] as u32;
            seed = seed
                .rotate_left(5)
                .wrapping_add(ch as u32)
                .wrapping_mul(0x9e37_79b9);
            if matches!(
                ch,
                '?' | '!' | '.' | '…' | '。' | '！' | '？' | ',' | '，' | '、' | '—' | '\n'
            ) {
                if syllable > 0
                    && let Some(last) = beats.last_mut()
                {
                    let (inflection, hold) = match ch {
                        '?' | '？' => (0.39, 182),
                        '!' | '！' => (0.03, 144),
                        _ => (-0.18, 170),
                    };
                    last.inflection = inflection;
                    last.accent = 0.95;
                    last.pitch = if inflection > 0. { 1.03 } else { 0.92 };
                    last.length = hold
                        .min(duration - last.at)
                        .min((at.saturating_sub(last.at) + 51).max(65));
                    next = last.at + last.length + 62;
                }
                syllable = 0;
                continue;
            }
            if at + 12 < next || !ch.is_alphanumeric() {
                continue;
            }
            let at = if syllable == 0 {
                at.max(next)
            } else {
                next.max(at.saturating_sub(22))
            };
            let mut length = rhythm[syllable % rhythm.len()];
            if id != 3 {
                length += seed % 13;
            }
            length = length.min(duration.saturating_sub(at));
            if length < 55 {
                break;
            }
            let round = match ch.to_ascii_lowercase() {
                'u' | 'o' | 'w' | 'q' => 0.96,
                'a' | 'e' | 'i' | 'y' => 0.04,
                _ => ((seed >> 9) % 91) as f32 / 100.,
            };
            let pitch =
                [0.92, 1.13, 1.03, 0.86, 0.99][syllable % 5] + (seed >> 25) as f32 * 0.001 - 0.06;
            let accent = match syllable % 4 {
                0 => 1.,
                2 => 0.92,
                _ => 0.72,
            };
            beats.push(Beat {
                at,
                length,
                seed,
                round,
                pitch,
                accent,
                inflection: if syllable % 3 == 0 { 0.07 } else { -0.04 },
            });
            next = at + length + if syllable % 5 == 3 { 62 } else { 0 };
            syllable += 1;
        }
        Self(beats)
    }

    pub fn duration(&self) -> u32 {
        self.0.last().map_or(0, |b| b.at + b.length)
    }

    pub fn mouth(&self, ms: u32) -> (f32, f32) {
        let index = self.0.partition_point(|b| b.at <= ms);
        if index == 0 {
            return (0., 0.);
        }
        let b = &self.0[index - 1];
        let t = (ms - b.at) as f32 / b.length as f32;
        if t >= 1. {
            return (0., 0.);
        }
        (
            voice::envelope(t) * b.accent * (1. - 0.22 * b.round),
            b.round,
        )
    }

    pub fn audio(&self, character: u8) -> Vec<i16> {
        let samples = |ms: u32| (ms * voice::RATE / 1000) as usize;
        let mut out = vec![0; samples(self.duration())];
        for b in &self.0 {
            let wave = voice::syllable(character, b.seed, b.round, b.length, b.pitch, b.inflection);
            let at = samples(b.at);
            for (dst, sample) in out[at..].iter_mut().zip(wave) {
                *dst = (sample as f32 * b.accent) as i16;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_and_lip_closure_share_punctuation_and_endpoints() {
        let score = Score::phrase_for(0, "Okay…   again?", 1200);
        let audio = score.audio(0);
        assert_eq!(score.mouth(0).0, 0.);
        assert!(score.mouth(42).1 > 0.9);
        assert_eq!(score.mouth(500), (0., 0.));
        assert_eq!(score.mouth(score.duration()), (0., 0.));
        assert_eq!(score.mouth(u32::MAX), (0., 0.));
        assert!(score.0.last().unwrap().pitch > 1.);
        const SAMPLES_PER_MS: usize = (voice::RATE / 1000) as usize;
        let (milliseconds, remainder) = audio.as_chunks::<SAMPLES_PER_MS>();
        assert!(remainder.is_empty());
        for (ms, chunk) in milliseconds.iter().enumerate() {
            let jaw = score.mouth(ms as u32).0;
            if jaw > 0.4 {
                assert!(chunk.iter().any(|s| s.unsigned_abs() > 32));
            } else if jaw == 0. && score.mouth(ms as u32 + 1).0 == 0. {
                assert!(chunk.iter().all(|&s| s == 0));
            }
        }
    }

    #[test]
    fn personalities_and_phrase_endings_have_distinct_rhythms() {
        let beats = |id| {
            Score::phrase_for(id, "Welcome back! Ready to try again?", 0)
                .0
                .iter()
                .map(|beat| beat.at)
                .collect::<Vec<_>>()
        };
        let rhythms: std::collections::HashSet<_> = (0..6).map(beats).collect();
        assert_eq!(rhythms.len(), 6);
        for (line, rising) in [("Welcome back.", false), ("Welcome back?", true)] {
            let phrase = Score::phrase_for(0, line, 0);
            assert_eq!(phrase.0.last().unwrap().inflection > 0., rising);
        }
    }

    #[test]
    fn dense_stream_timing_never_overlaps_or_runs_past_the_buffer() {
        let text = "A.你好! B? x…,𝄞".repeat(28);
        for id in 0..6 {
            for duration in [55, 120, 191, 320, 560, 2600] {
                let score = Score::phrase_for(id, &text, duration);
                assert!(score.duration() <= duration);
                assert!(
                    score
                        .0
                        .windows(2)
                        .all(|pair| pair[0].at + pair[0].length <= pair[1].at)
                );
                assert_eq!(score.audio(id).len(), score.duration() as usize * 24);
            }
        }
    }

    #[test]
    fn bounded_for_unicode_and_silent_for_formatting() {
        for text in ["", "...", " 🎓 ", "**...__"] {
            let score = Score::phrase_for(0, text, 0);
            assert_eq!(score.duration(), 0);
            assert!(score.audio(4).is_empty());
        }
        let score = Score::phrase_for(0, &"🌙是的！ Voilà, שלום ".repeat(800), 0);
        assert!((2300..=2600).contains(&score.duration()));
        assert!(score.0.len() < 32);
        assert_eq!(score.audio(5).len(), score.duration() as usize * 24);
    }
}
