//! vCard, our own code (handover §11): versions 2.1, 3.0 and 4.0 in (quoted-printable, folded lines, `item1.`
//! groups with `X-ABLabel`, photos as base64 or `data:` addresses), 4.0 out as 0.20.4 exports, with each contact's
//! colour as `X-PLENTY-COLOUR:#RRGGBB`. Lines this app doesn't understand are kept with the contact and written back
//! out untouched. Outside input never crashes: what can't be read is left out.

use base64::Engine;

use crate::colour;
use crate::records::{event_type, phone_type, Address, Contact, Date, Labelled};

/// The most contacts one file may bring in.
pub const MAX_CONTACTS: usize = 50_000;

/// One property line, unfolded and split.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Line {
    group: Option<String>,
    name: String,
    params: Vec<(String, String)>,
    value: String,
    raw: String,
}

fn unfold(text: &str) -> Vec<String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut out: Vec<String> = Vec::new();
    let mut qp_continues = false;
    for raw in text.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(last) = out.last_mut() {
                // a 2.1 base64 photo's lines keep their text; other folds drop the one space
                last.push_str(line.get(1..).unwrap_or(""));
                continue;
            }
        }
        if qp_continues {
            if let Some(last) = out.last_mut() {
                last.push_str(line);
                qp_continues = line.ends_with('=');
                continue;
            }
        }
        let upper = line.to_ascii_uppercase();
        qp_continues = upper.contains("QUOTED-PRINTABLE") && line.ends_with('=');
        out.push(line.to_string());
    }
    out
}

fn split_unescaped(s: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut esc = false;
    for c in s.chars() {
        if esc {
            cur.push('\\');
            cur.push(c);
            esc = false;
        } else if c == '\\' {
            esc = true;
        } else if c == sep {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    if esc {
        cur.push('\\');
    }
    out.push(cur);
    out
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') | Some('N') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            ',' => out.push_str("\\,"),
            ';' => out.push_str("\\;"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            o => out.push(o),
        }
    }
    out
}

fn quoted_printable(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let c = b.get(i).copied().unwrap_or(0);
        if c == b'=' {
            let h = b.get(i + 1..i + 3);
            match h
                .and_then(|h| std::str::from_utf8(h).ok())
                .and_then(|h| u8::from_str_radix(h, 16).ok())
            {
                Some(v) => {
                    out.push(v);
                    i += 3;
                }
                None => {
                    // a soft line break or a stray "="
                    i += 1;
                }
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

fn parse_line(line: &str) -> Option<Line> {
    // the name and parameters end at the first ":" outside quotes
    let mut in_q = false;
    let mut colon = None;
    for (i, c) in line.char_indices() {
        match c {
            '"' => in_q = !in_q,
            ':' if !in_q => {
                colon = Some(i);
                break;
            }
            _ => {}
        }
    }
    let colon = colon?;
    let (head, rest) = line.split_at(colon);
    let value = rest.get(1..).unwrap_or("").to_string();
    let mut parts = head.split(';');
    let full = parts.next()?.trim();
    let (group, name) = match full.split_once('.') {
        Some((g, n)) => (Some(g.to_string()), n.to_ascii_uppercase()),
        None => (None, full.to_ascii_uppercase()),
    };
    let mut params = Vec::new();
    for p in parts {
        let (k, v) = match p.split_once('=') {
            Some((k, v)) => (
                k.trim().to_ascii_uppercase(),
                v.trim().trim_matches('"').to_string(),
            ),
            // 2.1's bare TYPE values (TEL;CELL;PREF)
            None => ("TYPE".to_string(), p.trim().to_string()),
        };
        for one in v.split(',') {
            params.push((k.clone(), one.to_string()));
        }
    }
    Some(Line {
        group,
        name,
        params,
        value,
        raw: line.to_string(),
    })
}

impl Line {
    fn types(&self) -> Vec<String> {
        self.params
            .iter()
            .filter(|(k, _)| k == "TYPE")
            .map(|(_, v)| v.to_ascii_uppercase())
            .collect()
    }

    fn param(&self, k: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(p, _)| p == k)
            .map(|(_, v)| v.as_str())
    }

    /// The value as text: quoted-printable decoded, escapes undone.
    fn text(&self) -> String {
        let enc = self.param("ENCODING").map(str::to_ascii_uppercase);
        if enc.as_deref() == Some("QUOTED-PRINTABLE") {
            let bytes = quoted_printable(&self.value);
            return String::from_utf8_lossy(&bytes).into_owned();
        }
        self.value.clone()
    }
}

fn phone_kind(types: &[String], label: Option<&str>) -> (i64, String) {
    let has = |t: &str| types.iter().any(|x| x == t);
    if let Some(l) = label.filter(|l| !l.trim().is_empty()) {
        return (phone_type::CUSTOM, l.to_string());
    }
    if has("CELL") || has("MOBILE") {
        if has("WORK") {
            return (phone_type::WORK_MOBILE, String::new());
        }
        return (phone_type::MOBILE, String::new());
    }
    if has("FAX") {
        return if has("HOME") {
            (phone_type::FAX_HOME, String::new())
        } else {
            (phone_type::FAX_WORK, String::new())
        };
    }
    if has("PAGER") {
        return (phone_type::PAGER, String::new());
    }
    if has("MAIN") || has("PREF") && types.len() == 1 {
        return (phone_type::MAIN, String::new());
    }
    if has("HOME") {
        return (phone_type::HOME, String::new());
    }
    if has("WORK") {
        return (phone_type::WORK, String::new());
    }
    let own = types
        .iter()
        .find(|t| t.starts_with("X-") && t.len() > 2)
        .map(|t| t.get(2..).unwrap_or("").to_string());
    match own {
        Some(o) => (phone_type::CUSTOM, o),
        None => (phone_type::OTHER, String::new()),
    }
}

fn kind_of(types: &[String], label: Option<&str>) -> (i64, String) {
    if let Some(l) = label.filter(|l| !l.trim().is_empty()) {
        return (0, l.to_string());
    }
    if types.iter().any(|t| t == "HOME") {
        (1, String::new())
    } else if types.iter().any(|t| t == "WORK") {
        (2, String::new())
    } else {
        (3, String::new())
    }
}

fn photo_bytes(line: &Line) -> Option<Vec<u8>> {
    let v = line.value.trim();
    let b64 = if let Some(rest) = v.strip_prefix("data:") {
        rest.split_once(',')?.1.to_string()
    } else {
        let enc = line.param("ENCODING").map(str::to_ascii_uppercase);
        if !matches!(enc.as_deref(), Some("B") | Some("BASE64")) {
            return None;
        }
        v.to_string()
    };
    let clean: String = b64.chars().filter(|c| !c.is_whitespace()).collect();
    base64::engine::general_purpose::STANDARD.decode(clean).ok()
}

/// Reads every contact in a vCard file.
pub fn read(text: &str) -> Vec<Contact> {
    let mut out = Vec::new();
    let mut cur: Option<(Contact, Vec<Line>)> = None;
    for raw in unfold(text) {
        let Some(line) = parse_line(&raw) else {
            continue;
        };
        match (
            line.name.as_str(),
            line.value.trim().to_ascii_uppercase().as_str(),
        ) {
            ("BEGIN", "VCARD") => cur = Some((Contact::default(), Vec::new())),
            ("END", "VCARD") => {
                if let Some((c, lines)) = cur.take() {
                    out.push(finish(c, &lines));
                    if out.len() >= MAX_CONTACTS {
                        break;
                    }
                }
            }
            _ => {
                if let Some((_, lines)) = cur.as_mut() {
                    lines.push(line);
                }
            }
        }
    }
    out
}

fn finish(mut c: Contact, lines: &[Line]) -> Contact {
    let label_of = |g: &Option<String>| -> Option<String> {
        let g = g.as_ref()?;
        lines
            .iter()
            .find(|l| l.group.as_ref() == Some(g) && l.name == "X-ABLABEL")
            .map(|l| {
                let t = l.text();
                // Apple's built-in labels look like _$!<Mobile>!$_
                t.trim_start_matches("_$!<")
                    .trim_end_matches(">!$_")
                    .to_string()
            })
    };
    let mut fn_name = String::new();
    for l in lines {
        let t = l.text();
        match l.name.as_str() {
            "VERSION" | "PRODID" | "REV" | "UID" | "X-ABLABEL" => {}
            "N" => {
                let p: Vec<String> = split_unescaped(&t, ';')
                    .iter()
                    .map(|s| unescape(s))
                    .collect();
                let get = |i: usize| p.get(i).cloned().unwrap_or_default();
                c.family = get(0);
                c.given = get(1);
                c.middle = get(2);
                c.prefix = get(3);
                c.suffix = get(4);
            }
            "FN" => fn_name = unescape(&t),
            "NICKNAME" => c.nickname = unescape(&t),
            "TEL" => {
                let v = unescape(&t).trim().trim_start_matches("tel:").to_string();
                if !v.is_empty() {
                    let (kind, label) = phone_kind(&l.types(), label_of(&l.group).as_deref());
                    c.phones.push(Labelled {
                        value: v,
                        kind,
                        label,
                    });
                }
            }
            "EMAIL" => {
                let v = unescape(&t).trim().to_string();
                if !v.is_empty() {
                    let (kind, label) = kind_of(&l.types(), label_of(&l.group).as_deref());
                    c.emails.push(Labelled {
                        value: v,
                        kind,
                        label,
                    });
                }
            }
            "ADR" => {
                let p: Vec<String> = split_unescaped(&t, ';')
                    .iter()
                    .map(|s| unescape(s))
                    .collect();
                let get = |i: usize| p.get(i).cloned().unwrap_or_default();
                let (kind, label) = kind_of(&l.types(), label_of(&l.group).as_deref());
                let a = Address {
                    value: String::new(),
                    kind,
                    label,
                    pobox: get(0),
                    neighborhood: get(1),
                    street: get(2),
                    city: get(3),
                    region: get(4),
                    postcode: get(5),
                    country: get(6),
                };
                if !(a.street.is_empty()
                    && a.city.is_empty()
                    && a.country.is_empty()
                    && a.postcode.is_empty())
                {
                    c.addresses.push(a);
                }
            }
            "BDAY" => c.dates.push(Date {
                value: t.trim().to_string(),
                kind: event_type::BIRTHDAY,
                label: String::new(),
            }),
            "ANNIVERSARY" | "X-ANNIVERSARY" => c.dates.push(Date {
                value: t.trim().to_string(),
                kind: event_type::ANNIVERSARY,
                label: String::new(),
            }),
            "ORG" => {
                c.company = split_unescaped(&t, ';')
                    .first()
                    .map(|s| unescape(s))
                    .unwrap_or_default()
            }
            "TITLE" => c.job = unescape(&t),
            "URL" => {
                let u = unescape(&t).trim().to_string();
                if !u.is_empty() {
                    c.websites.push(u);
                }
            }
            "NOTE" => c.notes = unescape(&t),
            "CATEGORIES" => {
                for g in split_unescaped(&t, ',') {
                    let g = unescape(&g).trim().to_string();
                    if !g.is_empty() && !c.groups.contains(&g) {
                        c.groups.push(g);
                    }
                }
            }
            "PHOTO" => {
                if let Some(b) = photo_bytes(l) {
                    c.photo = Some(b);
                }
            }
            "X-PLENTY-COLOUR" => c.colour = colour::parse_hex(t.trim()).map(colour::hex),
            // pinned: ours, and the names other contacts apps write it under
            "X-STARRED" | "X-ANDROID-STARRED" | "X-FAVORITE" => {
                c.starred = matches!(t.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes")
            }
            "RELATED" | "X-RELATION" => c.relation = unescape(&t),
            "IMPP" => {
                let v = unescape(&t).trim().to_string();
                if !v.is_empty() {
                    c.ims.push(Labelled {
                        value: v,
                        kind: 0,
                        label: String::new(),
                    });
                }
            }
            _ => c.unknown.push(l.raw.clone()),
        }
    }
    if c.given.is_empty() && c.family.is_empty() && !fn_name.trim().is_empty() {
        c.given = fn_name.trim().to_string();
    }
    c
}

fn fold(line: &str) -> String {
    // lines of at most 75 octets, continued with a space
    let mut out = String::new();
    let mut count = 0;
    for ch in line.chars() {
        let n = ch.len_utf8();
        if count + n > 75 {
            out.push_str("\r\n ");
            count = 1;
        }
        out.push(ch);
        count += n;
    }
    out.push_str("\r\n");
    out
}

fn phone_type_word(p: &Labelled) -> String {
    match p.kind {
        phone_type::MOBILE => "cell".into(),
        phone_type::HOME => "home".into(),
        phone_type::WORK => "work".into(),
        phone_type::WORK_MOBILE => "work,cell".into(),
        phone_type::MAIN => "main".into(),
        phone_type::FAX_WORK => "work,fax".into(),
        phone_type::FAX_HOME => "home,fax".into(),
        phone_type::PAGER => "pager".into(),
        phone_type::CUSTOM if !p.label.is_empty() => format!("\"x-{}\"", p.label.replace('"', "")),
        _ => "voice".into(),
    }
}

fn kind_word(kind: i64, label: &str) -> String {
    match kind {
        1 => "home".into(),
        2 => "work".into(),
        0 if !label.is_empty() => format!("\"x-{}\"", label.replace('"', "")),
        _ => "other".into(),
    }
}

/// The photo's kind from its first bytes.
fn photo_type(b: &[u8]) -> &'static str {
    if b.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else {
        "image/jpeg"
    }
}

/// Writes contacts as vCard 4.0 (CRLF lines, folded at 75 octets).
pub fn write(contacts: &[Contact], surname_first: bool) -> String {
    let mut out = String::new();
    for c in contacts {
        let mut lines: Vec<String> = vec!["BEGIN:VCARD".into(), "VERSION:4.0".into()];
        lines.push(format!(
            "N:{};{};{};{};{}",
            escape(&c.family),
            escape(&c.given),
            escape(&c.middle),
            escape(&c.prefix),
            escape(&c.suffix)
        ));
        lines.push(format!("FN:{}", escape(&c.display(surname_first))));
        if !c.nickname.is_empty() {
            lines.push(format!("NICKNAME:{}", escape(&c.nickname)));
        }
        for p in &c.phones {
            lines.push(format!(
                "TEL;TYPE={}:{}",
                phone_type_word(p),
                escape(&p.value)
            ));
        }
        for e in &c.emails {
            lines.push(format!(
                "EMAIL;TYPE={}:{}",
                kind_word(e.kind, &e.label),
                escape(&e.value)
            ));
        }
        for a in &c.addresses {
            let street = if a.street.is_empty() {
                &a.value
            } else {
                &a.street
            };
            lines.push(format!(
                "ADR;TYPE={}:{};{};{};{};{};{};{}",
                kind_word(a.kind, &a.label),
                escape(&a.pobox),
                escape(&a.neighborhood),
                escape(street),
                escape(&a.city),
                escape(&a.region),
                escape(&a.postcode),
                escape(&a.country)
            ));
        }
        for d in &c.dates {
            match d.kind {
                event_type::BIRTHDAY => lines.push(format!("BDAY:{}", d.value)),
                event_type::ANNIVERSARY => lines.push(format!("ANNIVERSARY:{}", d.value)),
                _ => {}
            }
        }
        if !c.company.is_empty() {
            lines.push(format!("ORG:{}", escape(&c.company)));
        }
        if !c.job.is_empty() {
            lines.push(format!("TITLE:{}", escape(&c.job)));
        }
        for w in &c.websites {
            lines.push(format!("URL:{}", escape(w)));
        }
        for im in &c.ims {
            lines.push(format!("IMPP:{}", escape(&im.value)));
        }
        if !c.relation.is_empty() {
            lines.push(format!("RELATED;VALUE=text:{}", escape(&c.relation)));
        }
        if !c.notes.is_empty() {
            lines.push(format!("NOTE:{}", escape(&c.notes)));
        }
        if !c.groups.is_empty() {
            let g: Vec<String> = c.groups.iter().map(|g| escape(g)).collect();
            lines.push(format!("CATEGORIES:{}", g.join(",")));
        }
        if let Some(p) = &c.photo {
            lines.push(format!(
                "PHOTO:data:{};base64,{}",
                photo_type(p),
                base64::engine::general_purpose::STANDARD.encode(p)
            ));
        }
        if let Some(col) = &c.colour {
            lines.push(format!("X-PLENTY-COLOUR:{col}"));
        }
        // pinned (Android's starred), so a backup or a shared card keeps it (24 Dec: the 9a's restore lost them)
        if c.starred {
            lines.push("X-STARRED:1".into());
        }
        lines.extend(c.unknown.iter().filter(|l| !is_star_line(l)).cloned());
        lines.push("END:VCARD".into());
        for l in lines {
            out.push_str(&fold(&l));
        }
    }
    out
}

/// A contact as a small vCard 3.0 for a QR code (0.20.4's `PlentyVCard.compact`): names, numbers, emails, work,
/// addresses, the birthday, websites and notes, no photo. Any phone's camera offers to save it.
pub fn compact(c: &Contact) -> String {
    let mut out = String::from("BEGIN:VCARD\nVERSION:3.0\n");
    out.push_str(&format!(
        "N:{};{};{};{};{}\n",
        escape(&c.family),
        escape(&c.given),
        escape(&c.middle),
        escape(&c.prefix),
        escape(&c.suffix)
    ));
    out.push_str(&format!("FN:{}\n", escape(&c.display(false))));
    if !c.nickname.is_empty() {
        out.push_str(&format!("NICKNAME:{}\n", escape(&c.nickname)));
    }
    for p in &c.phones {
        out.push_str(&format!("TEL:{}\n", p.value));
    }
    for e in &c.emails {
        out.push_str(&format!("EMAIL:{}\n", e.value));
    }
    if !c.company.is_empty() || !c.job.is_empty() {
        out.push_str(&format!("ORG:{}\n", escape(&c.company)));
        if !c.job.is_empty() {
            out.push_str(&format!("TITLE:{}\n", escape(&c.job)));
        }
    }
    for a in &c.addresses {
        let v = if a.value.is_empty() {
            [
                a.street.as_str(),
                a.city.as_str(),
                a.region.as_str(),
                a.postcode.as_str(),
                a.country.as_str(),
            ]
            .into_iter()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join(", ")
        } else {
            a.value.clone()
        };
        out.push_str(&format!("ADR:;;{};;;;\n", escape(&v)));
    }
    if let Some(b) = c
        .dates
        .iter()
        .find(|d| d.kind == crate::records::event_type::BIRTHDAY)
    {
        out.push_str(&format!("BDAY:{}\n", b.value));
    }
    for w in &c.websites {
        out.push_str(&format!("URL:{w}\n"));
    }
    if !c.notes.is_empty() {
        out.push_str(&format!("NOTE:{}\n", escape(&c.notes)));
    }
    out.push_str("END:VCARD");
    out
}

/// A line that says a contact is pinned, in any of the names [`read`] knows.
fn is_star_line(line: &str) -> bool {
    let name = line
        .split([':', ';'])
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    matches!(
        name.as_str(),
        "X-STARRED" | "X-ANDROID-STARRED" | "X-FAVORITE"
    )
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn a_pinned_contact_stays_pinned_through_a_card() {
        let c = Contact {
            given: "Mum".into(),
            starred: true,
            ..Contact::default()
        };
        let card = write(&[c], false);
        assert!(card.contains("X-STARRED:1"));
        let back = read(&card);
        assert!(back[0].starred);
        assert_eq!(card.matches("X-STARRED").count(), 1);
        // written again from what was read: still once
        assert_eq!(write(&back, false).matches("X-STARRED").count(), 1);
        let not = read("BEGIN:VCARD\nVERSION:3.0\nFN:Sam\nEND:VCARD\n");
        assert!(!not[0].starred);
        let other = read("BEGIN:VCARD\nVERSION:3.0\nFN:Sam\nX-ANDROID-STARRED:true\nEND:VCARD\n");
        assert!(other[0].starred);
    }

    #[test]
    fn compact_card_for_a_qr_code() {
        let c = Contact {
            given: "Jess".into(),
            family: "Lee".into(),
            phones: vec![Labelled {
                value: "0400 111 222".into(),
                kind: 2,
                label: String::new(),
            }],
            notes: "Netball; Tuesdays".into(),
            photo: Some(vec![1, 2, 3]),
            ..Contact::default()
        };
        let v = compact(&c);
        assert!(v.starts_with("BEGIN:VCARD\nVERSION:3.0\nN:Lee;Jess;;;\nFN:Jess Lee\n"));
        assert!(v.contains("TEL:0400 111 222\n"));
        assert!(v.contains("NOTE:Netball\\; Tuesdays\n"));
        assert!(!v.contains("PHOTO"));
        assert!(v.ends_with("END:VCARD"));
        let back = read(&v);
        assert_eq!(back[0].given, "Jess");
        assert_eq!(back[0].phones[0].value, "0400 111 222");
        assert_eq!(back[0].notes, "Netball; Tuesdays");
    }

    #[test]
    fn reads_2_1_with_quoted_printable() {
        let v = "BEGIN:VCARD\r\nVERSION:2.1\r\nN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:M=C3=BCller;J=C3=BCrgen;;;\r\nTEL;CELL;PREF:0400 111 222\r\nTEL;HOME:07 4700 1234\r\nNOTE;ENCODING=QUOTED-PRINTABLE:Line one=0D=0A=\r\nline two\r\nEND:VCARD\r\n";
        let c = read(v);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].family, "Müller");
        assert_eq!(c[0].given, "Jürgen");
        assert_eq!(c[0].phones[0].kind, phone_type::MOBILE);
        assert_eq!(c[0].phones[1].kind, phone_type::HOME);
        assert_eq!(c[0].notes, "Line one\r\nline two");
    }

    #[test]
    fn reads_3_0_with_labels_groups_and_a_photo() {
        let v = "BEGIN:VCARD\nVERSION:3.0\nN:Lee;Jess;;;\nFN:Jess Lee\nitem1.TEL:0400 111 222\nitem1.X-ABLabel:Nan's\nEMAIL;TYPE=INTERNET,WORK:jess@work.example\nADR;TYPE=HOME:;;1 Beach Rd;Canberra;QLD;4810;Australia\nBDAY:1990-03-02\nCATEGORIES:Family,Netball\nPHOTO;ENCODING=b;TYPE=JPEG:/9j/4A\n AQ\nX-SOMETHING:kept\nX-PLENTY-COLOUR:#e8735a\nEND:VCARD\n";
        let c = &read(v)[0];
        assert_eq!(c.phones[0].kind, phone_type::CUSTOM);
        assert_eq!(c.phones[0].label, "Nan's");
        assert_eq!(c.emails[0].kind, 2);
        assert_eq!(c.addresses[0].city, "Canberra");
        assert_eq!(c.birthday(), Some("1990-03-02"));
        assert_eq!(c.groups, vec!["Family".to_string(), "Netball".to_string()]);
        assert_eq!(
            c.photo.as_deref(),
            Some(&[0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10][..])
        );
        assert_eq!(c.colour.as_deref(), Some("#E8735A"));
        assert_eq!(c.unknown, vec!["X-SOMETHING:kept".to_string()]);
    }

    #[test]
    fn writes_4_0_and_reads_it_back() {
        let c = Contact {
            given: "Sam".into(),
            family: "Smith, Jr; the second".into(),
            phones: vec![Labelled {
                value: "0400 111 222".into(),
                kind: phone_type::MOBILE,
                label: String::new(),
            }],
            notes: "Two\nlines".into(),
            groups: vec!["Family".into()],
            colour: Some("#E8735A".into()),
            photo: Some(vec![0x89, b'P', b'N', b'G', 1, 2, 3]),
            unknown: vec!["X-KEPT:yes".into()],
            ..Contact::default()
        };
        let v = write(std::slice::from_ref(&c), false);
        assert!(
            v.starts_with("BEGIN:VCARD\r\nVERSION:4.0\r\nN:Smith\\, Jr\\; the second;Sam;;;\r\n")
        );
        assert!(v.contains("X-PLENTY-COLOUR:#E8735A\r\n"));
        assert!(v.contains("PHOTO:data:image/png;base64,"));
        assert!(v.contains("X-KEPT:yes\r\n"));
        assert!(v.lines().all(|l| l.len() <= 76));
        let back = &read(&v)[0];
        assert_eq!(back.family, c.family);
        assert_eq!(back.notes, c.notes);
        assert_eq!(back.phones, c.phones);
        assert_eq!(back.photo, c.photo);
        assert_eq!(back.colour, c.colour);
        assert_eq!(back.groups, c.groups);
        assert_eq!(back.unknown, c.unknown);
    }

    #[test]
    fn long_lines_fold_and_unfold() {
        let c = Contact {
            given: "A".into(),
            notes: "é".repeat(100),
            ..Contact::default()
        };
        let v = write(std::slice::from_ref(&c), false);
        assert_eq!(read(&v)[0].notes, c.notes);
    }

    #[test]
    fn junk_is_never_a_crash() {
        assert!(read("").is_empty());
        assert!(read("hello\nBEGIN:VCARD\nTEL\n:x\nEND:VCARD").len() == 1);
        assert!(read("BEGIN:VCARD\nPHOTO;ENCODING=b:!!!\nEND:VCARD")[0]
            .photo
            .is_none());
    }
}
