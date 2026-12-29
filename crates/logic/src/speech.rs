//! Voicemail's Turn into words, on the phone and nothing sent anywhere (Declan, 17 December 2026: as Plenty Voice
//! Recorder does it): Plenty Core's `plenty-transcribe` (whisper.cpp) with FUTO's English-74 model, the one Voice
//! Recorder recommends, downloaded straight from FUTO once, the first time it's asked for, and pinned by its exact
//! size and SHA-256 (Voice Recorder's facts, `crates/recorder/src/models.rs`). The message is decoded by the phone,
//! made 16 kHz mono, cut at pauses (25 seconds at most a piece) and written down piece by piece; the words are kept
//! with the message's id, as 0.20.4 kept its words (`plenty_voicemail`).

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

use plenty_audio::resample::Resampler;
use plenty_audio::speech::SpeechChunker;
use plenty_sync::http::Http;
use plenty_transcribe::model::{DownloadError, Pinned};
use plenty_transcribe::runner::{one_line, quick_ctx, Engine, Options};

use crate::{fill, w};

/// FUTO's English-74 (OpenAI's Whisper base.en, fine-tuned by FUTO for short pieces), as Voice Recorder pins it.
pub const MODEL: Pinned<'static> = Pinned {
    url: "https://keyboard.futo.org/voice-input-english-74.bin",
    bytes: 81_781_811,
    sha256: "e9b4b7b81b8a28769e8aa9962aa39bb9f21b622cf6a63982e93f065ed5caf1c8",
};
/// The model's file name (Voice Recorder's, in this app's own `files/models/`).
pub const MODEL_FILE: &str = "english-74.bin";
/// Room left over on the phone after the model.
pub const SPARE_ROOM: u64 = 50 * 1024 * 1024;
/// The words kept for each message (0.20.4's file).
pub const WORDS_FILE: &str = "plenty_voicemail";
/// The hint carried from one piece to the next: the end of the words so far.
const HINT: usize = 200;

/// The model's place on the phone.
pub fn model_path(files: &Path) -> PathBuf {
    files.join("models").join(MODEL_FILE)
}

/// The model is on the phone, whole.
pub fn has_model(files: &Path) -> bool {
    std::fs::metadata(model_path(files)).is_ok_and(|m| m.len() == MODEL.bytes)
}

/// "82 MB".
pub fn megabytes(bytes: u64) -> String {
    format!("{} MB", (bytes + 500_000) / 1_000_000)
}

/// Whether this phone's processor runs whisper.cpp as built (ARMv8.2's dot product and half floats on 64-bit ARM,
/// NEON on 32-bit), from `/proc/cpuinfo` (Voice Recorder's check).
pub fn phone_can(arch: &str, cpuinfo: &str) -> bool {
    let needs: &[&str] = match arch {
        "aarch64" => &["asimddp", "asimdhp"],
        "arm" => &["neon"],
        _ => return true,
    };
    cpuinfo
        .lines()
        .filter(|l| l.trim_start().starts_with("Features"))
        .any(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            needs.iter().all(|n| f.contains(n))
        })
}

/// Downloads the model into place (through a `.part` file kept between tries). `free` is the room on the phone.
pub fn download(
    http: &dyn Http,
    files: &Path,
    free: u64,
    stop: &AtomicBool,
    progress: &mut dyn FnMut(u64),
) -> Result<(), String> {
    let dest = model_path(files);
    let dir = dest.parent().map(Path::to_path_buf).unwrap_or_default();
    let no_room = || fill("talk_words_no_room", &[&megabytes(MODEL.bytes)]);
    std::fs::create_dir_all(&dir).map_err(|_| no_room())?;
    let part = dir.join(format!("{MODEL_FILE}.part"));
    let have = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if free < MODEL.bytes.saturating_sub(have) + SPARE_ROOM {
        return Err(no_room());
    }
    plenty_transcribe::model::download(
        http,
        &MODEL,
        &part,
        &dest,
        stop,
        progress,
        &std::thread::sleep as &dyn Fn(Duration),
    )
    .map_err(|e| match e {
        DownloadError::Stopped | DownloadError::Failed => w("talk_words_download_failed"),
        DownloadError::Damaged => w("talk_words_download_damaged"),
        DownloadError::Disk => no_room(),
    })
}

/// A message's sound (16-bit, interleaved, at `rate` with `channels`) written down with `engine` and the model at
/// `model`. The words in one line, or the problem in plain words.
pub fn words_of(
    engine: &mut dyn Engine,
    model: &Path,
    pcm: &[i16],
    rate: u32,
    channels: u16,
    threads: i32,
) -> Result<String, String> {
    let mut rs = Resampler::new(rate.max(1), usize::from(channels.max(1)), 16_000);
    let mut cut = SpeechChunker::default();
    let mut pieces = Vec::new();
    for part in pcm.chunks(16_000) {
        pieces.extend(cut.push(&rs.push(part)));
    }
    pieces.extend(cut.flush());
    if pieces.is_empty() {
        return Err(w("talk_words_none"));
    }
    engine.load(model)?;
    let stop = Arc::new(AtomicBool::new(false));
    let mut words = String::new();
    // TALK-07 (Plenty Core 0.35.0): a line the model wasn't sure of is left out, so a made-up line never reads as
    // what someone said; with nothing sure, only that something was said
    let mut unsure = false;
    for p in pieces {
        let start = words
            .char_indices()
            .rev()
            .nth(HINT.saturating_sub(1))
            .map(|(i, _)| i)
            .unwrap_or(0);
        let o = Options {
            threads: threads.clamp(1, 4),
            audio_ctx: quick_ctx(p.samples.len()),
            prompt: words.get(start..).unwrap_or("").to_string(),
        };
        for s in engine.transcribe(&p.samples, &o, stop.clone())? {
            let line = one_line(&s.text);
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            if !s.sure(plenty_transcribe::runner::SHOW_FLOOR) {
                unsure = true;
                continue;
            }
            if !words.is_empty() {
                words.push(' ');
            }
            words.push_str(line);
        }
    }
    if words.is_empty() {
        Err(w(if unsure {
            "talk_words_unsure"
        } else {
            "talk_words_none"
        }))
    } else {
        Ok(words)
    }
}

/// The threads for the model: the phone's cores less one, 1 to 4 (Voice Recorder's).
pub fn threads(cores: usize) -> i32 {
    i32::try_from(cores.saturating_sub(1).clamp(1, 4)).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use plenty_transcribe::runner::Segment;

    struct Fake {
        loaded: bool,
        prompts: Vec<String>,
        /// How sure the model says it is (thousandths).
        sure: Option<u16>,
    }

    impl Engine for Fake {
        fn load(&mut self, _m: &Path) -> Result<(), String> {
            self.loaded = true;
            Ok(())
        }
        fn transcribe(
            &mut self,
            samples: &[f32],
            o: &Options,
            _stop: Arc<AtomicBool>,
        ) -> Result<Vec<Segment>, String> {
            assert!(
                samples.len() <= 25 * 16_000,
                "a piece is 25 seconds at most"
            );
            self.prompts.push(o.prompt.clone());
            Ok(vec![Segment {
                start_ms: 0,
                end_ms: 1000,
                text: format!(" Piece\n{} ", self.prompts.len()),
                confidence: self.sure,
            }])
        }
    }

    /// A tone that comes and goes (speech-like loudness), at 8 kHz as a carrier's voicemail.
    fn talking(seconds: usize) -> Vec<i16> {
        (0..seconds * 8000)
            .map(|i| {
                let on = (i / 4000).is_multiple_of(2);
                if on {
                    ((i as f32 * 0.3).sin() * 12_000.0) as i16
                } else {
                    0
                }
            })
            .collect()
    }

    #[test]
    fn a_message_is_written_down_piece_by_piece() {
        let mut e = Fake {
            loaded: false,
            prompts: Vec::new(),
            sure: Some(900),
        };
        let words = words_of(&mut e, Path::new("m.bin"), &talking(60), 8000, 1, 3).unwrap();
        assert!(e.loaded);
        assert!(e.prompts.len() >= 2, "a minute is more than one piece");
        assert_eq!(e.prompts[0], "");
        assert!(
            e.prompts[1].starts_with("Piece 1"),
            "the words so far are the hint"
        );
        assert!(words.starts_with("Piece 1 Piece 2"));
        assert!(!words.contains('\n'));
    }

    #[test]
    fn words_the_model_isnt_sure_of_are_never_shown() {
        let mut e = Fake {
            loaded: false,
            prompts: Vec::new(),
            sure: Some(200),
        };
        let said = words_of(&mut e, Path::new("m.bin"), &talking(20), 8000, 1, 1);
        assert_eq!(said, Err(w("talk_words_unsure")));
    }

    #[test]
    fn quiet_has_no_words() {
        let mut e = Fake {
            loaded: false,
            prompts: Vec::new(),
            sure: None,
        };
        assert!(words_of(&mut e, Path::new("m.bin"), &[0i16; 80_000], 8000, 1, 1).is_err());
        assert!(!e.loaded, "the model isn't loaded for nothing");
    }

    #[test]
    fn the_model_and_the_phone() {
        let d = tempfile::tempdir().unwrap();
        assert!(!has_model(d.path()));
        assert!(model_path(d.path()).ends_with("models/english-74.bin"));
        assert_eq!(megabytes(MODEL.bytes), "82 MB");
        assert!(phone_can("aarch64", "Features\t: fp asimd asimddp asimdhp"));
        assert!(!phone_can("aarch64", "Features\t: fp asimd"));
        assert!(phone_can("x86_64", ""));
        assert_eq!(threads(8), 4);
        assert_eq!(threads(1), 1);
    }
}
