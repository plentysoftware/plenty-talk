//! Each contact's colour (design handover §6): the person's choice, or automatic (picked from the name, as 0.20.4's
//! letter pictures: the shared `letterBackgroundColors` by the name's Java hash). Text on it is dark or light by
//! the 4.5:1 rule `plenty-ui` uses for the accent; a contact's text bubbles use a dark tint of it that passes 4.5:1
//! with white text.

use crate::flavour::Rgb;

/// The automatic colours, as 0.20.4 (the shared `letterBackgroundColors`, without their 80% alpha).
pub const AUTOMATIC: [Rgb; 10] = [
    0xD32F2F, 0xC2185B, 0x1976D2, 0x0288D1, 0x0097A7, 0x00796B, 0x388E3C, 0x689F38, 0xF57C00,
    0xE64A19,
];

/// The 8 swatches in Edit contact (handover §6.2; a starting set Declan can change).
pub const SWATCHES: [Rgb; 8] = [
    0xE8735A, 0xF2B134, 0x7BC47F, 0x2BB3A0, 0x4A90D9, 0x7E6BD9, 0xD65DB1, 0x8D99AE,
];

/// The 12 in the Choose a colour dialog (§6.3).
pub const DIALOG_SWATCHES: [Rgb; 12] = [
    0xE8735A, 0xD94F4F, 0xF2B134, 0xE0C341, 0x7BC47F, 0x3FA34D, 0x2BB3A0, 0x4A90D9, 0x2F5DA8,
    0x7E6BD9, 0xD65DB1, 0x8D99AE,
];

/// `#RRGGBB` (any case, with or without `#`) as a colour.
pub fn parse_hex(s: &str) -> Option<Rgb> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(h, 16).ok()
}

/// A colour as `#RRGGBB` (capitals, as the record and the vCard carry it).
pub fn hex(c: Rgb) -> String {
    format!("#{:06X}", c & 0xFF_FFFF)
}

/// Java's `String.hashCode` (UTF-16 units, wrapping).
pub fn java_hash(s: &str) -> i32 {
    let mut h: i32 = 0;
    for u in s.encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(i32::from(u));
    }
    h
}

/// The automatic colour for a name (0.20.4: `letterBackgroundColors[abs(hash) % 10]`).
pub fn automatic(name: &str) -> Rgb {
    let i = (java_hash(name).unsigned_abs() % AUTOMATIC.len() as u32) as usize;
    AUTOMATIC.get(i).copied().unwrap_or(0x8D99AE)
}

/// A contact's colour: their own, or automatic from the name.
pub fn of(own: Option<&str>, name: &str) -> Rgb {
    own.and_then(parse_hex).unwrap_or_else(|| automatic(name))
}

fn channel(c: Rgb, shift: u32) -> f64 {
    let v = f64::from((c >> shift) & 0xFF) / 255.0;
    if v <= 0.03928 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// Relative luminance (WCAG).
pub fn luminance(c: Rgb) -> f64 {
    0.2126 * channel(c, 16) + 0.7152 * channel(c, 8) + 0.0722 * channel(c, 0)
}

/// Contrast between two colours (1 to 21).
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    let (hi, lo) = if x > y { (x, y) } else { (y, x) };
    (hi + 0.05) / (lo + 0.05)
}

/// Black and white, the two text colours.
pub const DARK_TEXT: Rgb = 0x000000;
/// White text.
pub const LIGHT_TEXT: Rgb = 0xFFFFFF;

/// Text on a colour: white when it reaches 4.5:1 (and beats black), else black.
pub fn text_on(c: Rgb) -> Rgb {
    if contrast(c, LIGHT_TEXT) >= 4.5 && contrast(c, LIGHT_TEXT) >= contrast(c, DARK_TEXT) {
        LIGHT_TEXT
    } else {
        DARK_TEXT
    }
}

fn mix(c: Rgb, with: Rgb, t: f64) -> Rgb {
    let ch = |s: u32| {
        let a = f64::from((c >> s) & 0xFF);
        let b = f64::from((with >> s) & 0xFF);
        ((a + (b - a) * t).round().clamp(0.0, 255.0) as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// Their bubbles: a dark tint of the colour that passes 4.5:1 with white text (in every theme).
pub fn bubble(c: Rgb) -> Rgb {
    let mut t = 0.35;
    loop {
        let b = mix(c, 0x000000, t);
        if contrast(b, LIGHT_TEXT) >= 4.5 || t >= 0.95 {
            return b;
        }
        t += 0.05;
    }
}

/// A photo's main colour (for "Pick from her photo"), from RGBA pixels: the most common lively colour, in steps of
/// 32 per channel, averaged. Greys and near-black or near-white pixels count only when there's nothing else.
pub fn main_colour(rgba: &[u8]) -> Option<Rgb> {
    let mut buckets: std::collections::HashMap<u32, (u64, u64, u64, u64)> =
        std::collections::HashMap::new();
    let mut greys: std::collections::HashMap<u32, (u64, u64, u64, u64)> =
        std::collections::HashMap::new();
    for px in rgba.as_chunks::<4>().0 {
        let [r, g, b, a] = *px;
        if a < 128 {
            continue;
        }
        let key = (u32::from(r) >> 5) << 6 | (u32::from(g) >> 5) << 3 | (u32::from(b) >> 5);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let lively = max - min > 40 && max > 40 && min < 230;
        let slot = if lively { &mut buckets } else { &mut greys }
            .entry(key)
            .or_insert((0, 0, 0, 0));
        slot.0 += 1;
        slot.1 += u64::from(r);
        slot.2 += u64::from(g);
        slot.3 += u64::from(b);
    }
    let pick = |m: &std::collections::HashMap<u32, (u64, u64, u64, u64)>| {
        m.values()
            .max_by_key(|v| v.0)
            .filter(|v| v.0 > 0)
            .map(|v| ((v.1 / v.0) as u32) << 16 | ((v.2 / v.0) as u32) << 8 | (v.3 / v.0) as u32)
    };
    pick(&buckets).or_else(|| pick(&greys))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_both_ways() {
        assert_eq!(parse_hex("#e8735a"), Some(0xE8735A));
        assert_eq!(parse_hex("E8735A"), Some(0xE8735A));
        assert_eq!(parse_hex("#E8735"), None);
        assert_eq!(parse_hex("red"), None);
        assert_eq!(hex(0xE8735A), "#E8735A");
        assert_eq!(hex(0x00796B), "#00796B");
    }

    #[test]
    fn automatic_as_0_20_4() {
        // Java: "Sam".hashCode() = 82879, 82879 % 10 = 9
        assert_eq!(java_hash("Sam"), 82879);
        assert_eq!(automatic("Sam"), AUTOMATIC[9]);
        // "Jess".hashCode() = 2305275, % 10 = 5; "" = 0 → first
        assert_eq!(java_hash("Jess"), 2305275);
        assert_eq!(automatic("Jess"), AUTOMATIC[5]);
        assert_eq!(automatic(""), AUTOMATIC[0]);
        // Java's Integer.MIN_VALUE hash (where the Kotlin's abs() stays negative) never fails here
        assert_eq!(java_hash("polygenelubricants"), i32::MIN);
        assert!(AUTOMATIC.contains(&automatic("polygenelubricants")));
        assert_eq!(of(Some("#123456"), "Sam"), 0x123456);
        assert_eq!(of(None, "Sam"), automatic("Sam"));
    }

    #[test]
    fn readable_on_every_swatch_and_bubble() {
        for c in SWATCHES
            .iter()
            .chain(DIALOG_SWATCHES.iter())
            .chain(AUTOMATIC.iter())
        {
            assert!(contrast(*c, text_on(*c)) >= 4.5, "{}", hex(*c));
            assert!(contrast(bubble(*c), LIGHT_TEXT) >= 4.5, "{}", hex(*c));
        }
        assert!(contrast(0x000000, 0xFFFFFF) > 20.9);
    }

    #[test]
    fn a_photos_main_colour() {
        let mut px = Vec::new();
        for _ in 0..100 {
            px.extend_from_slice(&[232, 115, 90, 255]);
        }
        for _ in 0..300 {
            px.extend_from_slice(&[250, 250, 250, 255]);
        }
        for _ in 0..50 {
            px.extend_from_slice(&[40, 90, 200, 255]);
        }
        assert_eq!(main_colour(&px), Some(0xE8735A));
        assert_eq!(main_colour(&[10, 10, 10, 255]), Some(0x0A0A0A));
        assert_eq!(main_colour(&[]), None);
    }
}
