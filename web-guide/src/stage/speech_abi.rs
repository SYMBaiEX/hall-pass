//! One local reply in the existing guide worker. JS writes a UTF-8 prefix,
//! prepares it and copies optional PCM before issuing the next draw.
use super::{Character, STAGE, V, speech::Score};

#[derive(Default)]
pub(super) struct Utterance {
    input: Vec<u8>,
    samples: Vec<i16>,
    score: Option<(usize, Score)>,
    elapsed: Option<u32>,
}

impl Utterance {
    pub(super) fn articulation(&mut self, id: usize) -> V {
        // PCM is already in Web Audio. Only the compact score survives.
        self.samples = Vec::new();
        // Consume the timestamp once. Normal draws need no additional call to
        // reset the mouth, including cancellation or switching companions.
        if let Some(ms) = self.elapsed.take()
            && let Some((speaker, score)) = &self.score
            && id == *speaker
            && ms < score.duration()
        {
            let (jaw, round) = score.mouth(ms);
            return V(jaw, round, 0.);
        }
        V::default()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn speech_input() -> *mut u8 {
    STAGE.with_borrow_mut(|stage| {
        stage.speech.input.resize(4096, 0);
        stage.speech.input.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn speech_prepare(id: usize, len: usize, audible: bool) -> u32 {
    STAGE.with_borrow_mut(|stage| {
        let utterance = &mut stage.speech;
        let mut input = std::mem::take(&mut utterance.input);
        *utterance = Utterance::default();
        let score = input
            .get(..len)
            .and_then(|bytes| std::str::from_utf8(bytes).ok())
            .filter(|text| id < Character::ALL.len() && !text.trim().is_empty())
            .map(|text| Score::phrase_for(id as u8, text, 0));
        input.fill(0);
        let Some(score) = score else { return 0 };
        if audible {
            utterance.samples = score.audio(id as u8);
        }
        let duration = score.duration();
        utterance.score = Some((id, score));
        duration
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn speech_pcm() -> *const i16 {
    STAGE.with_borrow(|stage| stage.speech.samples.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn speech_len() -> usize {
    STAGE.with_borrow(|stage| stage.speech.samples.len())
}

#[unsafe(no_mangle)]
pub extern "C" fn speech_seek(ms: u32) {
    STAGE.with_borrow_mut(|stage| stage.speech.elapsed = Some(ms));
}
