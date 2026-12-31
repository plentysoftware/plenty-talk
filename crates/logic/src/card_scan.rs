//! Scan a business card or sign (T18, 0.25.6): a photo of the card, read on this phone (Plenty Core's `ocr` piece,
//! `ocrs`), and what was read put into a new contact to check before it's saved. Nothing is sent anywhere, and the
//! photo isn't kept.
//!
//! The two models (about 12 MB) aren't in the app: they're downloaded once, the first time Scan is used, after
//! asking, from Plenty's own release (never a third party at run time), on Wi-Fi only unless the person chooses
//! otherwise. Each is pinned by its size and SHA-256: a file that doesn't match is deleted and never used
//! (`plenty_transcribe::model::download`; `plenty_ocr::TextReader` checks them again before reading).
//!
//! The models: "Ocrs models (https://github.com/robertknight/ocrs-models), trained on the HierText dataset by Google
//! Research. Licensed under CC BY-SA 4.0." ([`CREDIT`]).

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use plenty_sync::http::Http;
use plenty_transcribe::model::{DownloadError, Pinned};
use talk::records::{Contact, Labelled};

use crate::{fill, w};

/// One model: its file name and its pin.
pub struct Model {
    /// The file's name (as `plenty_ocr::TextReader::from_folder` reads it).
    pub name: &'static str,
    /// Where it's downloaded from, its size and SHA-256.
    pub pin: Pinned<'static>,
}

/// Both models (the sizes and SHA-256 are Plenty Core's pins, `plenty_ocr::MODELS`).
pub const MODELS: [Model; 2] = [
    Model {
        name: "text-detection.onnx",
        pin: Pinned {
            url: const_url::DETECTION,
            bytes: 2_499_479,
            sha256: "a917b23dbd9524b465df7e922641b3ff2981623df4ded5a0234004ef2fee7cfe",
        },
    },
    Model {
        name: "text-recognition.onnx",
        pin: Pinned {
            url: const_url::RECOGNITION,
            bytes: 9_713_177,
            sha256: "86c145c2edb96c8caed5b1ebb8f44d706408922211451c309c625157dd6061c5",
        },
    },
];

/// Where the models are downloaded from: Plenty's own release (plentysoftware/plenty-models, ocrs-1).
mod const_url {
    pub const DETECTION: &str =
        "https://github.com/plentysoftware/plenty-models/releases/download/ocrs-1/text-detection.onnx";
    pub const RECOGNITION: &str =
        "https://github.com/plentysoftware/plenty-models/releases/download/ocrs-1/text-recognition.onnx";
}

/// The models' credit (About and the release note).
pub const CREDIT: &str = "Ocrs models (https://github.com/robertknight/ocrs-models), trained on the HierText dataset by Google Research. Licensed under CC BY-SA 4.0.";

/// Download the models on Wi-Fi only (on).
pub const WIFI_ONLY: &str = "talk_scan_wifi_only";
/// The background job that downloads them once on Wi-Fi.
pub const JOB: &str = "scan_models";
/// Room left over on the phone after the models.
const SPARE_ROOM: u64 = 20 * 1024 * 1024;

/// The models' folder (in the app's own files).
pub fn folder(files: &Path) -> PathBuf {
    files.join("models").join("ocrs")
}

/// Both models' size together, in bytes.
pub fn total() -> u64 {
    MODELS.iter().map(|m| m.pin.bytes).sum()
}

/// Whether both models are here at their pinned size (the reader checks their SHA-256 again).
pub fn has_models(files: &Path) -> bool {
    let dir = folder(files);
    MODELS
        .iter()
        .all(|m| std::fs::metadata(dir.join(m.name)).is_ok_and(|x| x.len() == m.pin.bytes))
}

/// "Scanning needs a 12 MB download, once" (the ask's words).
pub fn ask_words() -> (String, String) {
    (
        fill("talk_scan_needs", &[&crate::speech::megabytes(total())]),
        w("talk_scan_needs_line"),
    )
}

/// Downloads whichever model isn't here yet (through `.part` files kept between tries); a file that doesn't match
/// its pin is deleted. `free` is the room on the phone.
pub fn download(http: &dyn Http, files: &Path, free: u64, stop: &AtomicBool) -> Result<(), String> {
    let dir = folder(files);
    let no_room = || fill("talk_scan_no_room", &[&crate::speech::megabytes(total())]);
    std::fs::create_dir_all(&dir).map_err(|_| no_room())?;
    let need: u64 = MODELS
        .iter()
        .filter(|m| std::fs::metadata(dir.join(m.name)).map(|x| x.len()).ok() != Some(m.pin.bytes))
        .map(|m| m.pin.bytes)
        .sum();
    if free < need + SPARE_ROOM {
        return Err(no_room());
    }
    for m in &MODELS {
        let dest = dir.join(m.name);
        if std::fs::metadata(&dest).map(|x| x.len()).ok() == Some(m.pin.bytes) {
            continue;
        }
        let _ = std::fs::remove_file(&dest);
        let part = dir.join(format!("{}.part", m.name));
        plenty_transcribe::model::download(
            http,
            &m.pin,
            &part,
            &dest,
            stop,
            &mut |_| {},
            &std::thread::sleep as &dyn Fn(Duration),
        )
        .map_err(|e| match e {
            DownloadError::Stopped | DownloadError::Failed => w("talk_scan_download_failed"),
            DownloadError::Damaged => w("talk_scan_download_damaged"),
            DownloadError::Disk => no_room(),
        })?;
    }
    Ok(())
}

/// Deletes the models (they didn't pass the reader's check, or the person took them away).
pub fn forget(files: &Path) {
    let _ = std::fs::remove_dir_all(folder(files));
}

// ---------------------------------------------------------------- what was read, as a contact

fn is_email(t: &str) -> Option<String> {
    t.split_whitespace()
        .map(|x| x.trim_matches(|c: char| matches!(c, ',' | ';' | '(' | ')' | '<' | '>')))
        .map(|x| x.strip_prefix("mailto:").unwrap_or(x))
        .map(|x| {
            x.strip_prefix("E:")
                .or_else(|| x.strip_prefix("e:"))
                .unwrap_or(x)
        })
        .find(|x| {
            let Some((a, b)) = x.split_once('@') else {
                return false;
            };
            !a.is_empty() && b.contains('.') && !b.starts_with('.') && !b.ends_with('.')
        })
        .map(str::to_lowercase)
}

fn is_website(t: &str) -> Option<String> {
    t.split_whitespace()
        .find(|x| {
            let l = x.to_lowercase();
            !l.contains('@')
                && (l.starts_with("www.")
                    || l.starts_with("http")
                    || l.ends_with(".com.au")
                    || l.ends_with(".com"))
        })
        .map(str::to_string)
}

/// The numbers on a line, with their kind (Android's: 2 mobile, 3 work, 4 work fax, 7 other).
fn numbers_in(t: &str) -> Vec<(String, i64)> {
    let lower = t.to_lowercase();
    if lower.contains('@') || lower.contains("abn") || lower.contains("acn") {
        return Vec::new();
    }
    // runs of digits, spaces, brackets, dashes, dots and a leading +
    let mut out = Vec::new();
    let mut run = String::new();
    let flush = |run: &mut String, out: &mut Vec<String>| {
        let d: String = run.chars().filter(char::is_ascii_digit).collect();
        if (8..=15).contains(&d.len()) || (d.len() == 6 && d.starts_with("13")) {
            out.push(run.trim().trim_end_matches(['-', '.']).to_string());
        }
        run.clear();
    };
    let mut found = Vec::new();
    for c in t.chars() {
        if c.is_ascii_digit()
            || matches!(c, ' ' | '(' | ')' | '-' | '.')
            || (c == '+' && run.trim().is_empty())
        {
            run.push(c);
        } else {
            flush(&mut run, &mut found);
        }
    }
    flush(&mut run, &mut found);
    let kind = if lower.contains("fax") {
        4
    } else if lower.starts_with('m') || lower.contains("mob") || lower.contains("cell") {
        2
    } else if lower.starts_with('t')
        || lower.starts_with('p')
        || lower.contains("ph")
        || lower.contains("office")
    {
        3
    } else {
        7
    };
    for n in found {
        let d: String = n.chars().filter(char::is_ascii_digit).collect();
        // an Australian mobile is a mobile whatever the label says
        let k = if d.starts_with("04") || d.starts_with("614") {
            2
        } else {
            kind
        };
        out.push((n, k));
    }
    out
}

const COMPANY_WORDS: [&str; 12] = [
    "pty",
    "ltd",
    "limited",
    "inc",
    "llc",
    "group",
    "co.",
    "company",
    "services",
    "solutions",
    "studio",
    "& co",
];
const JOB_WORDS: [&str; 16] = [
    "director",
    "manager",
    "officer",
    "engineer",
    "consultant",
    "owner",
    "founder",
    "partner",
    "agent",
    "advisor",
    "adviser",
    "designer",
    "developer",
    "accountant",
    "ceo",
    "sales",
];

fn has_word(line: &str, words: &[&str]) -> bool {
    let l = line.to_lowercase();
    words.iter().any(|w| {
        l.split(|c: char| !c.is_alphanumeric() && c != '.' && c != '&')
            .any(|x| x == *w)
            || (w.contains(' ') && l.contains(w))
    })
}

/// A line that could be a person's name: two to four words, letters only, each starting with a capital (never a
/// business's "Leo's Plumbing").
fn looks_like_name(line: &str) -> bool {
    let words: Vec<&str> = line.split_whitespace().collect();
    (2..=4).contains(&words.len())
        && words.iter().all(|w| {
            w.chars().next().is_some_and(char::is_uppercase)
                && w.chars()
                    .all(|x| x.is_alphabetic() || matches!(x, '-' | '\'' | '.'))
        })
        && !words.iter().any(|w| w.ends_with("'s"))
        && !has_word(line, &COMPANY_WORDS)
        && !has_word(line, &JOB_WORDS)
}

/// What was read on a card, as a new contact: the name, company and job, numbers, email, website and address; the
/// rest goes in the notes, so nothing read is lost. `None` when nothing useful was read.
pub fn contact_from(text: &str) -> Option<Contact> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let mut c = Contact::default();
    // each line with whether it's been used yet
    let mut lines: Vec<(&str, bool)> = lines.into_iter().map(|l| (l, false)).collect();
    for (l, used) in &mut lines {
        if let Some(e) = is_email(l) {
            c.emails.push(Labelled {
                value: e,
                kind: 2,
                label: String::new(),
            });
            *used = true;
        }
        let nums = numbers_in(l);
        if !nums.is_empty() {
            for (n, k) in nums {
                if !c.phones.iter().any(|p| talk::numbers::same(&p.value, &n)) {
                    c.phones.push(Labelled {
                        value: n,
                        kind: k,
                        label: String::new(),
                    });
                }
            }
            *used = true;
        }
        if !*used {
            if let Some(site) = is_website(l) {
                c.websites.push(site);
                *used = true;
            }
        }
    }
    if let Some((l, used)) = lines.iter_mut().find(|(l, u)| !*u && looks_like_name(l)) {
        let words: Vec<&str> = l.split_whitespace().collect();
        if let Some((last, first)) = words.split_last() {
            c.given = first.join(" ");
            c.family = (*last).to_string();
        }
        *used = true;
    }
    if let Some((l, used)) = lines
        .iter_mut()
        .find(|(l, u)| !*u && has_word(l, &JOB_WORDS))
    {
        c.job = (*l).to_string();
        *used = true;
    }
    if let Some((l, used)) = lines
        .iter_mut()
        .find(|(l, u)| !*u && has_word(l, &COMPANY_WORDS))
    {
        c.company = (*l).to_string();
        *used = true;
    }
    let rest: Vec<&str> = lines.iter().filter(|(_, u)| !*u).map(|(l, _)| *l).collect();
    if c.given.is_empty() && c.company.is_empty() {
        // no name found: the first line left over is the best guess, to check before saving
        if let Some(first) = rest.first() {
            c.company = (*first).to_string();
        }
    }
    if !rest.is_empty() {
        c.notes = fill("talk_scan_also_read", &[&rest.join("\n")]);
    }
    let useful = !c.phones.is_empty() || !c.emails.is_empty() || !c.given.is_empty();
    useful.then_some(c)
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn a_card_becomes_a_contact_to_check() {
        let card = "Example Co Pty Ltd\nAva Nguyen\nSales Manager\nM 0491 570 110\nT (07) 7010 1234\nFax (07) 7010 1299\nava.nguyen@example.com\nwww.example.com\n1 Example St, Brisbane QLD 4000";
        let c = contact_from(card).unwrap();
        assert_eq!((c.given.as_str(), c.family.as_str()), ("Ava", "Nguyen"));
        assert_eq!(c.company, "Example Co Pty Ltd");
        assert_eq!(c.job, "Sales Manager");
        assert_eq!(c.phones.len(), 3);
        assert_eq!(c.phones[0].kind, 2);
        assert_eq!(c.phones[1].kind, 3);
        assert_eq!(c.phones[2].kind, 4);
        assert_eq!(c.emails[0].value, "ava.nguyen@example.com");
        assert_eq!(c.websites, vec!["www.example.com".to_string()]);
        assert!(c.notes.contains("1 Example St"));
        assert!(contact_from("Open 9 to 5\nWelcome").is_none());
        // a sign: the number and the business
        let sign = "Leo's Plumbing\nCall 0491 570 156";
        let s = contact_from(sign).unwrap();
        assert_eq!(s.phones[0].value, "0491 570 156");
        assert_eq!(s.company, "Leo's Plumbing");
        assert_eq!(total(), 12_212_656);
        assert!(MODELS.iter().all(|m| m.pin.url.starts_with(
            "https://github.com/plentysoftware/plenty-models/releases/download/ocrs-1/"
        )));
    }
}
