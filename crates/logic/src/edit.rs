//! Edit contact and New contact (design handover §6.2), and the colour dialog (§6.3), without screens: the form's
//! lines built from a contact, each typed or tapped change applied to it, whether it changed, whether it can be
//! saved, and the photo made ready for Android (a square JPEG). The screen shows the lines and hands back each change.

use talk::records::{event_type, Address, Contact, Date, Labelled};

use crate::{fill, w};

/// What a line of the form is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A group's heading.
    Head,
    /// A box to type in.
    Text,
    /// A type (Mobile, Home…): a tap moves to the next.
    Type,
    /// Take this one away (red).
    Remove,
    /// Add another (a number, an email…).
    Add,
    /// A switch.
    Switch,
    /// A short note under a group.
    Note,
}

impl Kind {
    /// The name the screen goes by.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Head => "head",
            Kind::Text => "text",
            Kind::Type => "type",
            Kind::Remove => "remove",
            Kind::Add => "add",
            Kind::Switch => "switch",
            Kind::Note => "note",
        }
    }
}

/// A line of the form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// What a change to it changes (`given`, `phone:0`, `phone_type:0`, `add:phone`…).
    pub key: String,
    /// The label.
    pub label: String,
    /// What's in it now.
    pub value: String,
    /// What it is.
    pub kind: Kind,
    /// A switch's state.
    pub on: bool,
}

fn line(key: &str, label: &str, value: &str, kind: Kind) -> Line {
    Line {
        key: key.into(),
        label: label.into(),
        value: value.into(),
        kind,
        on: false,
    }
}

/// The phone number types offered, in order (Android's `Phone.TYPE_*`).
pub const PHONE_TYPES: [i64; 8] = [2, 1, 3, 12, 4, 5, 6, 7];
/// The email and address types offered (Home, Work, Other).
pub const PLACE_TYPES: [i64; 3] = [1, 2, 3];
/// The date types offered (Birthday, Anniversary, Other).
pub const DATE_TYPES: [i64; 3] = [event_type::BIRTHDAY, 1, 2];

fn next_of(list: &[i64], now: i64) -> i64 {
    let at = list.iter().position(|x| *x == now);
    match at {
        Some(i) => list.get(i + 1).or(list.first()).copied().unwrap_or(now),
        None => list.first().copied().unwrap_or(now),
    }
}

/// A phone number's type in words ("Mobile", "Work fax", your own label).
pub fn phone_word(kind: i64, label: &str) -> String {
    let key = match kind {
        2 => "talk_type_mobile",
        1 => "talk_type_home",
        3 | 17 => "talk_type_work",
        12 => "talk_type_main",
        4 => "talk_type_work_fax",
        5 => "talk_type_home_fax",
        6 => "talk_type_pager",
        0 if !label.trim().is_empty() => return label.trim().to_string(),
        _ => "talk_other",
    };
    w(key)
}

/// An email's or address's type in words ("Home", "Work", "Other", your own label).
pub fn place_word(kind: i64, label: &str) -> String {
    let key = match kind {
        1 => "talk_type_home",
        2 => "talk_type_work",
        0 if !label.trim().is_empty() => return label.trim().to_string(),
        _ => "talk_other",
    };
    w(key)
}

/// A date's kind in words: Birthday, Anniversary, its own label, or Other.
pub fn date_type(kind: i64, label: &str) -> String {
    match kind {
        event_type::BIRTHDAY => w("talk_birthday"),
        1 => w("talk_anniversary"),
        0 if !label.is_empty() => label.to_string(),
        _ => w("talk_other"),
    }
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A contact's date in words (Declan, 25 Dec, on the 9a: a birthday without its year showed as "--08-29"):
/// "29 August", or "29 August 1986" with its year; "August 29" and "August 29, 1986" where the date format puts
/// the month first. vCard's forms are read: `--MM-DD`, `--MMDD`, `YYYY-MM-DD` and `YYYYMMDD`, a time after a `T`
/// left off. Anything else is shown as it is.
pub fn date_words(value: &str, month_first: bool) -> String {
    let v = value.trim();
    let day_part = v.split('T').next().unwrap_or(v);
    let digits: String = day_part.chars().filter(|c| *c != '-').collect();
    if !digits.chars().all(|c| c.is_ascii_digit()) {
        return v.to_string();
    }
    let (y, md) = match (day_part.starts_with("--"), digits.len()) {
        (true, 4) => (None, digits.as_str()),
        (false, 8) => (digits.get(..4), digits.get(4..).unwrap_or("")),
        _ => return v.to_string(),
    };
    let month: usize = md.get(..2).and_then(|m| m.parse().ok()).unwrap_or(0);
    let day: u32 = md.get(2..).and_then(|d| d.parse().ok()).unwrap_or(0);
    let Some(name) = month.checked_sub(1).and_then(|m| MONTHS.get(m)) else {
        return v.to_string();
    };
    if !(1..=31).contains(&day) {
        return v.to_string();
    }
    match (y, month_first) {
        (None, false) => format!("{day} {name}"),
        (None, true) => format!("{name} {day}"),
        (Some(y), false) => format!("{day} {name} {y}"),
        (Some(y), true) => format!("{name} {day}, {y}"),
    }
}

/// Whether dates put the month before the day: the date format chosen in Settings › Format, else the country's
/// (the one chosen there, else the phone's).
pub fn month_first(chosen: &plenty_ui::region::Choices, phone_country: &str) -> bool {
    let pattern = if chosen.date.is_empty() {
        let country = if chosen.country.is_empty() {
            phone_country
        } else {
            chosen.country.as_str()
        };
        plenty_ui::region::defaults_for(country).date_format
    } else {
        chosen.date.clone()
    };
    match (pattern.find('M'), pattern.find('d')) {
        (Some(m), Some(d)) => m < d,
        _ => false,
    }
}

/// The form's lines for `c`. `name` is how the contact is called in the colour line ("Jess's colour…").
pub fn lines(c: &Contact) -> Vec<Line> {
    let mut out = Vec::new();
    // the colour (the swatches and wheel are their own part of the screen)
    let name = c.display(false);
    out.push(line("", &w("talk_colour"), "", Kind::Head));
    out.push(line(
        "",
        "",
        &if name.trim().is_empty() {
            w("talk_colour_line_new")
        } else {
            fill("talk_colour_line", &[&name])
        },
        Kind::Note,
    ));
    // the name
    out.push(line("", &w("talk_name"), "", Kind::Head));
    out.push(line("given", &w("talk_first_name"), &c.given, Kind::Text));
    out.push(line("family", &w("talk_surname"), &c.family, Kind::Text));
    out.push(line(
        "nickname",
        &w("talk_nickname"),
        &c.nickname,
        Kind::Text,
    ));
    out.push(line("prefix", &w("talk_title"), &c.prefix, Kind::Text));
    out.push(line(
        "middle",
        &w("talk_middle_name"),
        &c.middle,
        Kind::Text,
    ));
    out.push(line("suffix", &w("talk_suffix"), &c.suffix, Kind::Text));
    // numbers
    out.push(line("", &w("talk_phone_numbers"), "", Kind::Head));
    for (i, p) in c.phones.iter().enumerate() {
        out.push(line(
            &format!("phone:{i}"),
            &w("talk_number"),
            &p.value,
            Kind::Text,
        ));
        out.push(line(
            &format!("phone_type:{i}"),
            &w("talk_type"),
            &phone_word(p.kind, &p.label),
            Kind::Type,
        ));
        out.push(line(
            &format!("phone_remove:{i}"),
            &w("talk_remove_number"),
            "",
            Kind::Remove,
        ));
    }
    out.push(line("add:phone", &w("talk_add_number"), "", Kind::Add));
    // emails
    out.push(line("", &w("talk_emails"), "", Kind::Head));
    for (i, e) in c.emails.iter().enumerate() {
        out.push(line(
            &format!("email:{i}"),
            &w("talk_email"),
            &e.value,
            Kind::Text,
        ));
        out.push(line(
            &format!("email_type:{i}"),
            &w("talk_type"),
            &place_word(e.kind, &e.label),
            Kind::Type,
        ));
        out.push(line(
            &format!("email_remove:{i}"),
            &w("talk_remove_email"),
            "",
            Kind::Remove,
        ));
    }
    out.push(line("add:email", &w("talk_add_email"), "", Kind::Add));
    // addresses
    out.push(line("", &w("talk_addresses"), "", Kind::Head));
    for (i, a) in c.addresses.iter().enumerate() {
        out.push(line(
            &format!("street:{i}"),
            &w("talk_street"),
            &a.street,
            Kind::Text,
        ));
        out.push(line(
            &format!("city:{i}"),
            &w("talk_town"),
            &a.city,
            Kind::Text,
        ));
        out.push(line(
            &format!("region:{i}"),
            &w("talk_state"),
            &a.region,
            Kind::Text,
        ));
        out.push(line(
            &format!("postcode:{i}"),
            &w("talk_postcode"),
            &a.postcode,
            Kind::Text,
        ));
        out.push(line(
            &format!("country:{i}"),
            &w("talk_country"),
            &a.country,
            Kind::Text,
        ));
        out.push(line(
            &format!("address_type:{i}"),
            &w("talk_type"),
            &place_word(a.kind, &a.label),
            Kind::Type,
        ));
        out.push(line(
            &format!("address_remove:{i}"),
            &w("talk_remove_address"),
            "",
            Kind::Remove,
        ));
    }
    out.push(line("add:address", &w("talk_add_address"), "", Kind::Add));
    // dates
    out.push(line("", &w("talk_dates"), "", Kind::Head));
    for (i, d) in c.dates.iter().enumerate() {
        out.push(line(
            &format!("date:{i}"),
            &w("talk_date_hint"),
            &d.value,
            Kind::Text,
        ));
        out.push(line(
            &format!("date_type:{i}"),
            &w("talk_type"),
            &date_type(d.kind, &d.label),
            Kind::Type,
        ));
        out.push(line(
            &format!("date_remove:{i}"),
            &w("talk_remove_date"),
            "",
            Kind::Remove,
        ));
    }
    out.push(line("add:date", &w("talk_add_date"), "", Kind::Add));
    // more about them
    let more = if name.trim().is_empty() {
        w("talk_more_about_new")
    } else {
        fill("talk_more_about", &[&name])
    };
    out.push(line("", &more, "", Kind::Head));
    out.push(line(
        "relation",
        &w("talk_relationship"),
        &c.relation,
        Kind::Text,
    ));
    out.push(line("company", &w("talk_company"), &c.company, Kind::Text));
    out.push(line("job", &w("talk_job_title"), &c.job, Kind::Text));
    out.push(line(
        "website",
        &w("talk_website"),
        c.websites.first().map(String::as_str).unwrap_or(""),
        Kind::Text,
    ));
    out.push(line("notes", &w("talk_notes"), &c.notes, Kind::Text));
    // calls and texts
    out.push(line("", &w("talk_calls_and_texts"), "", Kind::Head));
    let mut pin = line("starred", &w("talk_pinned"), "", Kind::Switch);
    pin.on = c.starred;
    out.push(pin);
    out
}

/// The contact's groups as switches (0.20.4's groups on Edit contact): each group there is, on when the contact's
/// in it. A group is made in its account (Google Contacts, DAVx⁵); here people go in and out of the ones there are.
pub fn group_lines(c: &Contact, groups: &[String]) -> Vec<Line> {
    let mut names: Vec<String> = groups.to_vec();
    for g in &c.groups {
        if !names.contains(g) {
            names.push(g.clone());
        }
    }
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup();
    if names.is_empty() {
        return Vec::new();
    }
    let mut out = vec![line("", &w("talk_groups"), "", Kind::Head)];
    for n in names {
        let mut l = line(&format!("group:{n}"), &n, "", Kind::Switch);
        l.on = c.groups.contains(&n);
        out.push(l);
    }
    out
}

fn index(key: &str, prefix: &str) -> Option<usize> {
    key.strip_prefix(prefix)?.strip_prefix(':')?.parse().ok()
}

/// Something typed into line `key`.
pub fn typed(c: &mut Contact, key: &str, text: &str) {
    let t = text.to_string();
    match key {
        "given" => c.given = t,
        "family" => c.family = t,
        "nickname" => c.nickname = t,
        "prefix" => c.prefix = t,
        "middle" => c.middle = t,
        "suffix" => c.suffix = t,
        "relation" => c.relation = t,
        "company" => c.company = t,
        "job" => c.job = t,
        "notes" => c.notes = t,
        "website" => {
            if t.trim().is_empty() {
                if !c.websites.is_empty() {
                    c.websites.remove(0);
                }
            } else if let Some(x) = c.websites.first_mut() {
                *x = t;
            } else {
                c.websites.push(t);
            }
        }
        _ => {
            let set = |field: &mut String| *field = text.to_string();
            if let Some(i) = index(key, "phone") {
                if let Some(p) = c.phones.get_mut(i) {
                    set(&mut p.value);
                }
            } else if let Some(i) = index(key, "email") {
                if let Some(e) = c.emails.get_mut(i) {
                    set(&mut e.value);
                }
            } else if let Some(i) = index(key, "date") {
                if let Some(d) = c.dates.get_mut(i) {
                    set(&mut d.value);
                }
            } else {
                for part in ["street", "city", "region", "postcode", "country"] {
                    if let Some(a) = index(key, part).and_then(|i| c.addresses.get_mut(i)) {
                        match part {
                            "street" => set(&mut a.street),
                            "city" => set(&mut a.city),
                            "region" => set(&mut a.region),
                            "postcode" => set(&mut a.postcode),
                            _ => set(&mut a.country),
                        }
                        // the one-line address follows the parts
                        a.value = [&a.street, &a.city, &a.region, &a.postcode, &a.country]
                            .iter()
                            .map(|s| s.trim())
                            .filter(|s| !s.is_empty())
                            .collect::<Vec<_>>()
                            .join(", ");
                    }
                }
            }
        }
    }
}

/// A tap on line `key` (a type moves on, Add adds, Remove takes away, a switch turns over). True when the form's
/// lines changed shape (the screen shows them again).
pub fn tapped(c: &mut Contact, key: &str) -> bool {
    if key == "starred" {
        c.starred = !c.starred;
        return true;
    }
    if let Some(g) = key.strip_prefix("group:") {
        if c.groups.iter().any(|x| x == g) {
            c.groups.retain(|x| x != g);
        } else {
            c.groups.push(g.to_string());
        }
        return true;
    }
    match key {
        "add:phone" => {
            c.phones.push(Labelled {
                kind: 2,
                ..Labelled::default()
            });
            return true;
        }
        "add:email" => {
            c.emails.push(Labelled {
                kind: 1,
                ..Labelled::default()
            });
            return true;
        }
        "add:address" => {
            c.addresses.push(Address {
                kind: 1,
                ..Address::default()
            });
            return true;
        }
        "add:date" => {
            let kind = if c.dates.iter().any(|d| d.kind == event_type::BIRTHDAY) {
                1
            } else {
                event_type::BIRTHDAY
            };
            c.dates.push(Date {
                kind,
                ..Date::default()
            });
            return true;
        }
        _ => {}
    }
    fn remove<T>(v: &mut Vec<T>, i: Option<usize>) -> bool {
        match i {
            Some(i) if i < v.len() => {
                v.remove(i);
                true
            }
            _ => false,
        }
    }
    if let Some(i) = index(key, "phone_type") {
        if let Some(p) = c.phones.get_mut(i) {
            p.kind = next_of(&PHONE_TYPES, p.kind);
            p.label.clear();
        }
        return true;
    }
    if let Some(i) = index(key, "email_type") {
        if let Some(e) = c.emails.get_mut(i) {
            e.kind = next_of(&PLACE_TYPES, e.kind);
            e.label.clear();
        }
        return true;
    }
    if let Some(i) = index(key, "address_type") {
        if let Some(a) = c.addresses.get_mut(i) {
            a.kind = next_of(&PLACE_TYPES, a.kind);
            a.label.clear();
        }
        return true;
    }
    if let Some(i) = index(key, "date_type") {
        if let Some(d) = c.dates.get_mut(i) {
            d.kind = next_of(&DATE_TYPES, d.kind);
            d.label.clear();
        }
        return true;
    }
    remove(&mut c.phones, index(key, "phone_remove"))
        || remove(&mut c.emails, index(key, "email_remove"))
        || remove(&mut c.addresses, index(key, "address_remove"))
        || remove(&mut c.dates, index(key, "date_remove"))
}

/// The contact as it will be saved: empty numbers, emails, addresses and dates left out, spaces trimmed.
pub fn tidy(c: &Contact) -> Contact {
    let mut c = c.clone();
    for s in [
        &mut c.given,
        &mut c.family,
        &mut c.nickname,
        &mut c.prefix,
        &mut c.middle,
        &mut c.suffix,
        &mut c.company,
        &mut c.job,
        &mut c.relation,
    ] {
        *s = s.trim().to_string();
    }
    c.phones.retain(|p| !p.value.trim().is_empty());
    c.emails.retain(|e| !e.value.trim().is_empty());
    c.addresses.retain(|a| !a.value.trim().is_empty());
    c.dates.retain(|d| !d.value.trim().is_empty());
    c.websites.retain(|x| !x.trim().is_empty());
    c
}

/// Whether there's anything to save: a name, a number, an email or a company. Else the problem in plain words.
pub fn ready(c: &Contact) -> Result<(), String> {
    let t = tidy(c);
    let named = [&t.given, &t.family, &t.nickname, &t.company]
        .iter()
        .any(|s| !s.is_empty());
    if named || !t.phones.is_empty() || !t.emails.is_empty() {
        Ok(())
    } else {
        Err(w("talk_edit_needs_something"))
    }
}

/// Whether the form differs from what it started as (after tidying both).
pub fn changed(before: &Contact, now: &Contact) -> bool {
    tidy(before) != tidy(now)
}

/// A photo picked for a contact, ready for Android: cropped to the middle square, at most 720 pixels, as JPEG. A
/// picture that can't be read is a problem in plain words.
pub fn photo(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use plenty_ui::picture::{decode, Picture, Read};
    let p = decode(
        bytes,
        &Read {
            max_side: 1440,
            upright: true,
        },
    )
    .map_err(|_| w("talk_photo_unreadable"))?;
    let side = p.width.min(p.height);
    if side == 0 {
        return Err(w("talk_photo_unreadable"));
    }
    let (x0, y0) = ((p.width - side) / 2, (p.height - side) / 2);
    let mut px = Vec::with_capacity((side * side) as usize);
    for y in 0..side {
        let start = ((y0 + y) * p.width + x0) as usize;
        px.extend_from_slice(p.pixels.get(start..start + side as usize).unwrap_or(&[]));
    }
    let sq = Picture::from_argb(side, side, px).ok_or_else(|| w("talk_photo_unreadable"))?;
    sq.fitted(720)
        .to_jpeg(88)
        .map_err(|_| w("talk_photo_unreadable"))
}

/// A picture made ready for a picture message: a JPEG no bigger than `limit` bytes (made smaller and plainer until
/// it fits), or a problem in plain words.
pub fn picture_for_message(bytes: &[u8], limit: usize) -> Result<Vec<u8>, String> {
    use plenty_ui::picture::{decode, Read};
    let p = decode(
        bytes,
        &Read {
            max_side: 1600,
            upright: true,
        },
    )
    .map_err(|_| w("talk_photo_unreadable"))?;
    for side in [1600, 1280, 1024, 800, 640, 480] {
        let smaller = p.fitted(side);
        for quality in [85, 70, 55] {
            if let Ok(jpeg) = smaller.to_jpeg(quality) {
                if jpeg.len() <= limit {
                    return Ok(jpeg);
                }
            }
        }
    }
    Err(w("talk_picture_too_big"))
}

/// Whether a file is a picture a picture message can carry (JPEG, PNG, GIF, WebP, BMP or HEIF), by its first bytes
/// (DB-06: anything else "can't be sent by text message").
pub fn is_picture(bytes: &[u8]) -> bool {
    let starts = |m: &[u8]| bytes.starts_with(m);
    starts(&[0xFF, 0xD8, 0xFF])
        || starts(&[0x89, b'P', b'N', b'G'])
        || starts(b"GIF8")
        || starts(b"BM")
        || (starts(b"RIFF") && bytes.get(8..12) == Some(b"WEBP".as_slice()))
        || (bytes.get(4..8) == Some(b"ftyp".as_slice())
            && matches!(
                bytes.get(8..12),
                Some(b"heic" | b"heix" | b"mif1" | b"msf1" | b"avif")
            ))
}

/// The main colour of a contact's photo ("Pick from her photo"), if it has one that isn't grey.
pub fn photo_colour(bytes: &[u8]) -> Option<u32> {
    use plenty_ui::picture::{decode, Read};
    let p = decode(
        bytes,
        &Read {
            max_side: 64,
            upright: true,
        },
    )
    .ok()?;
    talk::colour::main_colour(&p.to_rgba())
}

/// The colour dialog's palette (12 swatches, handover §6.3).
pub fn dialog_palette() -> Vec<u32> {
    talk::colour::DIALOG_SWATCHES.to_vec()
}

/// The form's 8 swatches (handover §6.2 item 2).
pub fn swatches() -> Vec<u32> {
    talk::colour::SWATCHES.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_read_as_words_in_every_vcard_form() {
        assert_eq!(date_words("--08-29", false), "29 August");
        assert_eq!(date_words("--0829", false), "29 August");
        assert_eq!(date_words("--08-29", true), "August 29");
        assert_eq!(date_words("1986-12-14", false), "14 December 1986");
        assert_eq!(date_words("19861214", true), "December 14, 1986");
        assert_eq!(date_words("1986-12-14T00:00", false), "14 December 1986");
        // anything else as it is
        assert_eq!(date_words("next Tuesday", false), "next Tuesday");
        assert_eq!(date_words("--13-01", false), "--13-01");
        assert_eq!(date_words("1986", false), "1986");
        assert_eq!(date_type(event_type::BIRTHDAY, ""), "Birthday");
        let us = plenty_ui::region::Choices {
            country: "US".into(),
            ..plenty_ui::region::Choices::default()
        };
        assert!(month_first(&us, "AU"));
        assert!(!month_first(&plenty_ui::region::Choices::default(), "AU"));
    }

    fn jess() -> Contact {
        Contact {
            given: "Jess".into(),
            family: "Nguyen".into(),
            phones: vec![Labelled {
                value: "0412 345 678".into(),
                kind: 2,
                label: String::new(),
            }],
            ..Contact::default()
        }
    }

    #[test]
    fn lines_follow_the_contact() {
        let c = jess();
        let l = lines(&c);
        assert!(l.iter().any(|x| x.key == "given" && x.value == "Jess"));
        assert!(l
            .iter()
            .any(|x| x.key == "phone:0" && x.value == "0412 345 678"));
        assert!(l
            .iter()
            .any(|x| x.key == "phone_type:0" && x.value == "Mobile"));
        assert!(l
            .iter()
            .any(|x| x.kind == Kind::Note && x.value.contains("Jess")));
        assert!(l.iter().any(|x| x.key == "add:email"));
        assert!(!l.iter().any(|x| x.key == "email:0"));
    }

    #[test]
    fn typing_tapping_and_saving() {
        let before = jess();
        let mut c = before.clone();
        assert!(!changed(&before, &c));
        typed(&mut c, "given", "Jessica");
        assert_eq!(c.given, "Jessica");
        assert!(changed(&before, &c));
        assert!(tapped(&mut c, "phone_type:0"));
        assert_eq!(c.phones[0].kind, 1);
        assert!(tapped(&mut c, "add:email"));
        typed(&mut c, "email:0", "jess@example.org");
        assert_eq!(c.emails[0].value, "jess@example.org");
        assert!(tapped(&mut c, "add:address"));
        typed(&mut c, "city:0", "Brisbane");
        typed(&mut c, "region:0", "QLD");
        assert_eq!(c.addresses[0].value, "Brisbane, QLD");
        assert!(tapped(&mut c, "add:date"));
        assert_eq!(c.dates[0].kind, event_type::BIRTHDAY);
        assert!(tapped(&mut c, "add:date"));
        assert_eq!(c.dates[1].kind, 1);
        assert!(tapped(&mut c, "date_remove:1"));
        assert_eq!(c.dates.len(), 1);
        // an empty number added and left is not saved
        assert!(tapped(&mut c, "add:phone"));
        assert_eq!(tidy(&c).phones.len(), 1);
        assert!(tapped(&mut c, "starred"));
        assert!(c.starred);
        typed(&mut c, "website", "example.org");
        assert_eq!(c.websites, vec!["example.org".to_string()]);
        typed(&mut c, "website", "");
        assert!(c.websites.is_empty());
        assert!(!tapped(&mut c, "phone_remove:9"));
    }

    #[test]
    fn something_to_save() {
        assert!(ready(&Contact::default()).is_err());
        assert!(ready(&jess()).is_ok());
        let only_number = Contact {
            phones: jess().phones,
            ..Contact::default()
        };
        assert!(ready(&only_number).is_ok());
    }

    #[test]
    fn types_go_round() {
        assert_eq!(next_of(&PHONE_TYPES, 7), 2);
        assert_eq!(next_of(&PHONE_TYPES, 99), 2);
        assert_eq!(next_of(&PLACE_TYPES, 1), 2);
    }

    #[test]
    fn photos_are_square_jpegs() {
        let red = plenty_ui::picture::Picture::from_argb(4, 2, vec![0xFFFF_0000; 8]).unwrap();
        let out = photo(&red.to_png().unwrap()).unwrap();
        let back = plenty_ui::picture::decode(&out, &plenty_ui::picture::Read::default()).unwrap();
        assert_eq!((back.width, back.height), (2, 2));
        assert!(photo(b"not a picture").is_err());
    }

    #[test]
    fn pictures_fit_the_carrier() {
        let px: Vec<u32> = (0..64 * 64u32)
            .map(|i| 0xFF00_0000 | (i.wrapping_mul(2_654_435_761) >> 8))
            .collect();
        let pic = plenty_ui::picture::Picture::from_argb(64, 64, px).unwrap();
        let png = pic.to_png().unwrap();
        let out = picture_for_message(&png, 300 * 1024).unwrap();
        assert!(out.len() <= 300 * 1024);
        assert!(picture_for_message(&png, 10).is_err());
    }

    #[test]
    fn groups_go_on_and_off_in_the_form() {
        let mut c = Contact {
            groups: vec!["Footy".into()],
            ..Contact::default()
        };
        let lines = group_lines(&c, &["Family".to_string(), "Footy".to_string()]);
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().any(|l| l.key == "group:Footy" && l.on));
        assert!(lines.iter().any(|l| l.key == "group:Family" && !l.on));
        assert!(tapped(&mut c, "group:Family"));
        assert!(tapped(&mut c, "group:Footy"));
        assert_eq!(c.groups, vec!["Family".to_string()]);
        assert!(group_lines(&Contact::default(), &[]).is_empty());
    }

    #[test]
    fn what_a_picture_message_can_carry() {
        assert!(is_picture(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 0]));
        assert!(is_picture(b"\x89PNG\r\n"));
        assert!(is_picture(b"GIF89a"));
        assert!(is_picture(b"RIFF\x10\0\0\0WEBPVP8 "));
        assert!(is_picture(b"\0\0\0\x18ftypheic"));
        assert!(!is_picture(b"%PDF-1.7"));
        assert!(!is_picture(b"BEGIN:VCARD"));
        assert!(!is_picture(b""));
        assert!(!is_picture(b"RIFF\x10\0\0\0WAVEfmt "));
    }
}
