//! Voice messages that came in (T11; Plenty Core 0.35.1's VoiceMessage, handover §4.7): an audio part of a picture
//! message, drawn in their bubble with its waveform, played here, and turned into words on this phone with the same
//! speech model as Voicemail ([`crate::speech`]) when the person taps "Tap to turn into words". Voice messages you
//! send aren't turned into words. The words are kept with the part ([`words_key`]) in Voicemail's file.

use plenty_audio::resample::Resampler;

/// The bars drawn for one message.
pub const BARS: usize = 40;
/// A bar's height while the message hasn't been read yet, and the least any bar is drawn.
pub const QUIET_BAR: f32 = 0.12;
/// How far a nudge (a screen reader's swipe on the waveform) moves, in ms.
pub const NUDGE_MS: i64 = 5_000;

/// The longest voice message sent (C-T1): 2 minutes, about 190 KB as AMR-WB, inside carriers' usual 300 KB.
pub const RECORD_MOST_MS: i64 = 120_000;
/// The microphone's rate for a voice message (AMR-WB's own).
pub const RECORD_RATE: u32 = 16_000;
/// AMR-WB's bitrate for a voice message (12.65 kbit/s: clear speech, small enough to send).
pub const RECORD_BITRATE: u32 = 12_650;
/// A voice message's part, as it's sent.
pub const SEND_TYPE: &str = "audio/3gpp";
/// Its file name.
pub const SEND_NAME: &str = "voice.3gp";

/// The most samples a voice message keeps (one channel).
pub fn record_most_samples() -> usize {
    RECORD_RATE as usize * usize::try_from(RECORD_MOST_MS / 1000).unwrap_or(0)
}

/// While recording: "0:12 / 2:00".
pub fn record_words(ms: i64) -> String {
    format!(
        "{} / {}",
        clock(ms.min(RECORD_MOST_MS)),
        clock(RECORD_MOST_MS)
    )
}

/// A recorded voice message (one channel at [`RECORD_RATE`]) made into AMR-WB in a 3GPP file at `path` by the
/// phone's own encoder; its bytes, to send.
#[cfg(target_os = "android")]
pub fn encode(path: &std::path::Path, pcm: &[i16]) -> Result<Vec<u8>, String> {
    use plenty_audio::SoundWriter;
    use plenty_shell::codec::{Container, PlatformWriter, MIME_AMR_WB};
    let made = |_| crate::w("talk_voice_not_made");
    let writer = PlatformWriter::create(
        path,
        Container::ThreeGpp,
        MIME_AMR_WB,
        RECORD_RATE,
        1,
        RECORD_BITRATE,
    )
    .map_err(made)?;
    let mut writer: Box<dyn SoundWriter> = Box::new(writer);
    for piece in pcm.chunks(RECORD_RATE as usize) {
        writer.write(piece).map_err(made)?;
    }
    writer.finish().map_err(made)?;
    std::fs::read(path).map_err(|_| crate::w("talk_voice_not_made"))
}

/// Whether a picture message's part is a voice message (or any sound).
pub fn is_voice(content_type: &str) -> bool {
    content_type
        .trim()
        .to_ascii_lowercase()
        .starts_with("audio/")
}

/// Where a part's words are kept in [`crate::speech::WORDS_FILE`] ("mms-<part>", apart from voicemail's ids).
pub fn words_key(part: i64) -> String {
    format!("mms-{part}")
}

/// A part's address on the phone.
pub fn part_uri(part: i64) -> String {
    format!("content://mms/part/{part}")
}

/// The bars before the message is read: all low.
pub fn quiet_bars() -> Vec<f32> {
    vec![QUIET_BAR; BARS]
}

/// `n` bars from 16-bit sound with `channels` interleaved: each the loudest sample in its share, 0 to 1, made
/// rounder (a square root) so quiet speech still shows, never under [`QUIET_BAR`].
pub fn bars(pcm: &[i16], channels: u16, n: usize) -> Vec<f32> {
    let ch = usize::from(channels.max(1));
    let frames = pcm.len() / ch;
    if n == 0 {
        return Vec::new();
    }
    if frames == 0 {
        return vec![QUIET_BAR; n];
    }
    (0..n)
        .map(|b| {
            let from = frames * b / n * ch;
            let to = (frames * (b + 1) / n * ch).max(from + ch).min(pcm.len());
            let peak = pcm
                .get(from..to)
                .unwrap_or_default()
                .iter()
                .map(|s| i32::from(*s).unsigned_abs())
                .max()
                .unwrap_or(0);
            (peak as f32 / 32_768.0).sqrt().clamp(QUIET_BAR, 1.0)
        })
        .collect()
}

/// How long sound lasts, in ms.
pub fn length_ms(samples: usize, rate: u32, channels: u16) -> i64 {
    let frames = samples / usize::from(channels.max(1));
    let ms = frames.saturating_mul(1000) / (rate.max(1) as usize);
    i64::try_from(ms).unwrap_or(i64::MAX)
}

/// "0:42", "12:05".
pub fn clock(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Under the waveform: "0:42" before it plays, "0:18 / 0:42" while it plays or once moved.
pub fn time_words(at_ms: i64, length_ms: i64, started: bool) -> String {
    if started {
        format!("{} / {}", clock(at_ms.min(length_ms)), clock(length_ms))
    } else {
        clock(length_ms)
    }
}

/// Where the waveform's mark is, 0 to 1.
pub fn position(at_ms: i64, length_ms: i64) -> f32 {
    if length_ms <= 0 {
        return 0.0;
    }
    (at_ms as f32 / length_ms as f32).clamp(0.0, 1.0)
}

/// A tap or drag at `fraction` of the waveform, in ms.
pub fn seek_ms(fraction: f32, length_ms: i64) -> i64 {
    ((fraction.clamp(0.0, 1.0) as f64) * length_ms.max(0) as f64) as i64
}

/// A nudge forward (`by` > 0) or back, kept inside the message.
pub fn nudged(at_ms: i64, by: i32, length_ms: i64) -> i64 {
    (at_ms + i64::from(by.signum()) * NUDGE_MS).clamp(0, length_ms.max(0))
}

/// The sound as one channel at the speaker's `out_rate`, from `from_ms` on (for playing).
pub fn for_speaker(pcm: &[i16], rate: u32, channels: u16, out_rate: u32, from_ms: i64) -> Vec<i16> {
    let ch = usize::from(channels.max(1));
    let start_ms = usize::try_from(from_ms.max(0)).unwrap_or(0);
    let skip = start_ms.saturating_mul(rate as usize) / 1000 * ch;
    let rest = pcm.get(skip.min(pcm.len())..).unwrap_or_default();
    let mut rs = Resampler::new(rate.max(1), ch, out_rate.max(1));
    let mut out = Vec::with_capacity(rest.len() / ch);
    for piece in rest.chunks(4096 * ch) {
        for s in rs.push(piece) {
            out.push((s.clamp(-1.0, 1.0) * 32_767.0) as i16);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_message_is_drawn_timed_and_moved_through() {
        assert!(is_voice("audio/amr"));
        assert!(is_voice(SEND_TYPE));
        assert_eq!(record_most_samples(), 16_000 * 120);
        assert_eq!(record_words(12_400), "0:12 / 2:00");
        assert_eq!(record_words(500_000), "2:00 / 2:00");
        assert!(is_voice(" Audio/mp4"));
        assert!(!is_voice("image/jpeg"));
        assert_eq!(words_key(12), "mms-12");
        assert_eq!(part_uri(12), "content://mms/part/12");
        // a second of silence, then a loud second, in stereo at 8 kHz
        let mut pcm = vec![0i16; 8_000 * 2];
        pcm.extend(std::iter::repeat_n(16_384i16, 8_000 * 2));
        let b = bars(&pcm, 2, 4);
        assert_eq!(b.len(), 4);
        assert!((b[0] - QUIET_BAR).abs() < 1e-6 && (b[1] - QUIET_BAR).abs() < 1e-6);
        assert!(b[2] > 0.6 && b[3] > 0.6);
        assert_eq!(bars(&[], 1, 3), vec![QUIET_BAR; 3]);
        assert_eq!(length_ms(pcm.len(), 8_000, 2), 2_000);
        assert_eq!(clock(42_500), "0:42");
        assert_eq!(clock(725_000), "12:05");
        assert_eq!(time_words(18_000, 42_000, true), "0:18 / 0:42");
        assert_eq!(time_words(0, 42_000, false), "0:42");
        assert!((position(21_000, 42_000) - 0.5).abs() < 1e-6);
        assert_eq!(position(5, 0), 0.0);
        assert_eq!(seek_ms(0.25, 40_000), 10_000);
        assert_eq!(nudged(2_000, -1, 40_000), 0);
        assert_eq!(nudged(38_000, 1, 40_000), 40_000);
        assert_eq!(nudged(10_000, 3, 40_000), 15_000);
        // played from the second second, at the same rate: one channel, one second
        let out = for_speaker(&pcm, 8_000, 2, 8_000, 1_000);
        assert!((7_900..=8_100).contains(&out.len()), "{}", out.len());
    }
}
