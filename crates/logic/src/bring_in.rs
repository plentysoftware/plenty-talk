//! Bring in from other apps (T19, 0.25.6): a file that isn't a Plenty backup, read into the same parts a backup
//! has, so Core's choose page shows what's in it (each kind ticked, with its count) and only what's ticked comes in.
//! Already-there contacts are skipped, not doubled up. Read here:
//!
//! - a contact file (`.vcf`, from any phone, iCloud, Google or Fossify Contacts);
//! - a spreadsheet of contacts (Google's or Outlook's `.csv`);
//! - Google Takeout's zip (its `.vcf` files; read in [`crate::backups::read`]);
//! - SMS Backup & Restore's `.xml` (texts, picture messages and calls);
//! - Fossify Phone's and Messages' export files (`.json`);
//! - QKSMS's backup file (`.json`).

use serde_json::{json, Map, Value};
use talk::backup;
use talk::records::{Contact, Labelled};

use crate::backups::Parts;
use crate::w;

/// What a file is, by what's in it (`None`: not one of these).
pub fn read(bytes: &[u8]) -> Option<Result<Parts, String>> {
    let text = std::str::from_utf8(bytes).ok()?;
    let t = text.trim_start_matches(['\u{feff}', ' ', '\n', '\r', '\t']);
    let mut out = Parts::default();
    if t.starts_with("BEGIN:VCARD") {
        out.contacts = talk::vcard::read(t);
    } else if t.starts_with("<?xml") || t.starts_with("<smses") || t.starts_with("<calls") {
        let (texts, calls) = sms_backup_restore(t);
        out.texts = backup::read_texts(&texts.to_string()).unwrap_or_default();
        out.calls = backup::read_calls(&calls.to_string()).unwrap_or_default();
    } else if t.starts_with('{') {
        // QKSMS: { "messageCount": …, "messages": [ … ] }
        let v: Value = serde_json::from_str(t).ok()?;
        let list = v.get("messages")?.as_array()?;
        let texts: Vec<Value> = list.iter().filter_map(qksms).collect();
        out.texts = backup::read_texts(&Value::Array(texts).to_string()).unwrap_or_default();
    } else if t.starts_with('[') {
        // Fossify Phone's calls, or Fossify Messages' texts
        if t.contains("\"phoneNumber\"") && t.contains("\"startTS\"") {
            out.calls = backup::read_calls(t).ok()?;
        } else {
            out.texts = backup::read_texts(t).ok()?;
        }
    } else if looks_like_csv(t) {
        out.contacts = csv_contacts(t);
    } else {
        return None;
    }
    Some(
        if out.contacts.is_empty() && out.calls.is_empty() && out.texts.is_empty() {
            Err(w("talk_bring_in_nothing"))
        } else {
            Ok(out)
        },
    )
}

// ---------------------------------------------------------------- SMS Backup & Restore

/// An XML text's entities undone.
fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some((before, after)) = rest.split_once('&') {
        out.push_str(before);
        let entity = after.split_once(';').filter(|(n, _)| n.len() <= 9);
        let ch = entity.and_then(|(name, _)| match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            n => {
                if let Some(h) = n.strip_prefix("#x").or_else(|| n.strip_prefix("#X")) {
                    u32::from_str_radix(h, 16).ok().and_then(char::from_u32)
                } else {
                    n.strip_prefix('#')
                        .and_then(|d| d.parse().ok())
                        .and_then(char::from_u32)
                }
            }
        });
        match (ch, entity) {
            (Some(c), Some((_, next))) => {
                out.push(c);
                rest = next;
            }
            _ => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// One tag: its name, attributes, whether it closes itself, whether it's a closing tag.
struct Tag {
    name: String,
    attrs: Map<String, Value>,
    empty: bool,
    closing: bool,
}

/// A tag's inside up to its '>' (outside quotes), and what follows.
fn tag_body(rest: &str) -> Option<(&str, &str)> {
    let mut quote: Option<char> = None;
    for (i, c) in rest.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), c) if c == q => quote = None,
            (None, '>') => {
                let (body, after) = rest.split_at(i);
                return Some((body, after.strip_prefix('>').unwrap_or(after)));
            }
            _ => {}
        }
    }
    None
}

/// A tag's attributes.
fn attributes(mut a: &str) -> Map<String, Value> {
    let mut attrs = Map::new();
    while let Some((key, after)) = a.split_once('=') {
        let after = after.trim_start();
        let Some(q) = after.chars().next().filter(|c| *c == '"' || *c == '\'') else {
            break;
        };
        let Some((value, next)) = after.get(1..).and_then(|v| v.split_once(q)) else {
            break;
        };
        attrs.insert(key.trim().to_string(), Value::String(unescape(value)));
        a = next;
    }
    attrs
}

/// Every tag in order (text between tags is never needed: SMS Backup & Restore keeps everything in attributes).
fn tags(xml: &str) -> Vec<Tag> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some((_, after)) = rest.split_once('<') {
        if after.starts_with('?') || after.starts_with('!') {
            match after.split_once('>') {
                Some((_, next)) => rest = next,
                None => break,
            }
            continue;
        }
        let Some((body, next)) = tag_body(after) else {
            break;
        };
        rest = next;
        let body = body.trim();
        let closing = body.starts_with('/');
        let empty = body.ends_with('/');
        let body = body.trim_start_matches('/').trim_end_matches('/').trim();
        let (name, a) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
        out.push(Tag {
            name: name.to_string(),
            attrs: attributes(a),
            empty,
            closing,
        });
    }
    out
}

/// A picture message being read: its attributes, its parts and its addresses.
type Mms = (Map<String, Value>, Vec<Value>, Vec<Value>);

/// SMS Backup & Restore's file as Fossify's JSON shapes: (texts, calls). Its attributes are Android's column names,
/// which [`backup::read_texts`] reads too.
pub fn sms_backup_restore(xml: &str) -> (Value, Value) {
    let mut texts = Vec::new();
    let mut calls = Vec::new();
    let mut mms: Option<Mms> = None;
    for t in tags(xml) {
        match (t.name.as_str(), t.closing) {
            ("sms", false) => {
                let mut m = t.attrs;
                m.retain(|_, v| v.as_str() != Some("null"));
                m.insert("backupType".into(), json!("sms"));
                texts.push(Value::Object(m));
            }
            ("call", false) => {
                let a = &t.attrs;
                let n = |k: &str| {
                    a.get(k)
                        .and_then(Value::as_str)
                        .and_then(|s| s.trim().parse::<i64>().ok())
                        .unwrap_or(0)
                };
                calls.push(json!({
                    "id": 0,
                    "phoneNumber": a.get("number").cloned().unwrap_or(json!("")),
                    "name": a.get("contact_name").and_then(Value::as_str).filter(|s| *s != "(Unknown)").unwrap_or(""),
                    "photoUri": "",
                    "startTS": n("date"),
                    "duration": n("duration"),
                    "type": n("type"),
                    "simID": -1,
                    "simColor": 0,
                    "specificNumber": "",
                    "specificType": "",
                    "isUnknownNumber": false,
                }));
            }
            ("mms", false) if !t.empty => mms = Some((t.attrs, Vec::new(), Vec::new())),
            ("part", false) => {
                if let Some((_, parts, _)) = mms.as_mut() {
                    let mut p = t.attrs;
                    // "null" is how the app writes a column with nothing in it
                    p.retain(|_, v| v.as_str() != Some("null"));
                    parts.push(Value::Object(p));
                }
            }
            ("addr", false) => {
                if let Some((_, _, addrs)) = mms.as_mut() {
                    let a = &t.attrs;
                    let n = |k: &str| {
                        a.get(k)
                            .and_then(Value::as_str)
                            .and_then(|s| s.parse::<i64>().ok())
                            .unwrap_or(0)
                    };
                    addrs.push(json!({
                        "address": a.get("address").cloned().unwrap_or(json!("")),
                        "type": n("type"),
                        "charset": n("charset"),
                    }));
                }
            }
            ("mms", true) => {
                if let Some((mut m, parts, addrs)) = mms.take() {
                    m.retain(|_, v| v.as_str() != Some("null"));
                    m.insert("parts".into(), Value::Array(parts));
                    m.insert("addresses".into(), Value::Array(addrs));
                    m.insert("backupType".into(), json!("mms"));
                    texts.push(Value::Object(m));
                }
            }
            _ => {}
        }
    }
    (Value::Array(texts), Value::Array(calls))
}

// ---------------------------------------------------------------- QKSMS

fn qksms(v: &Value) -> Option<Value> {
    let address = v.get("address")?.as_str()?;
    let flag = |k: &str| match v.get(k) {
        Some(Value::Bool(b)) => json!(i64::from(*b)),
        Some(x) => x.clone(),
        None => json!(0),
    };
    Some(json!({
        "subscriptionId": v.get("subId").cloned().unwrap_or(json!(-1)),
        "address": address,
        "body": v.get("body").cloned().unwrap_or(Value::Null),
        "date": v.get("date").cloned().unwrap_or(json!(0)),
        "dateSent": v.get("dateSent").cloned().unwrap_or(json!(0)),
        "locked": flag("locked"),
        "protocol": v.get("protocol").map(|p| json!(p.to_string())).unwrap_or(Value::Null),
        "read": flag("read"),
        "status": v.get("status").cloned().unwrap_or(json!(-1)),
        "type": v.get("type").cloned().unwrap_or(json!(1)),
        "serviceCenter": v.get("serviceCenter").cloned().unwrap_or(Value::Null),
        "backupType": "sms",
    }))
}

// ---------------------------------------------------------------- Google and Outlook spreadsheets

fn looks_like_csv(t: &str) -> bool {
    let head = t.lines().next().unwrap_or("").to_lowercase();
    head.contains(',')
        && (head.contains("first name")
            || head.contains("given name")
            || head.contains("display name"))
}

/// A CSV's rows (quotes, doubled quotes and line breaks inside quotes kept).
fn csv_rows(t: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        match (quoted, c) {
            (true, '"') if chars.peek() == Some(&'"') => {
                cell.push('"');
                chars.next();
            }
            (true, '"') => quoted = false,
            (true, c) => cell.push(c),
            (false, '"') => quoted = true,
            (false, ',') => row.push(std::mem::take(&mut cell)),
            (false, '\r') => {}
            (false, '\n') => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            (false, c) => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

/// Android's phone type for a spreadsheet's label.
fn phone_kind(label: &str) -> (i64, String) {
    let l = label.trim().trim_start_matches("* ").to_lowercase();
    match l.as_str() {
        "mobile" | "cell" | "mobile phone" => (2, String::new()),
        "home" | "home phone" => (1, String::new()),
        "work" | "business" | "business phone" => (3, String::new()),
        "" | "other" | "other phone" => (7, String::new()),
        _ => (0, label.trim().to_string()),
    }
}

/// Google's and Outlook's contact spreadsheets.
pub fn csv_contacts(t: &str) -> Vec<Contact> {
    let rows = csv_rows(t);
    let Some((head, rest)) = rows.split_first() else {
        return Vec::new();
    };
    let col: Vec<String> = head.iter().map(|h| h.trim().to_lowercase()).collect();
    let find = |names: &[&str]| col.iter().position(|c| names.contains(&c.as_str()));
    let given = find(&["first name", "given name"]);
    let middle = find(&["middle name", "additional name"]);
    let family = find(&["last name", "family name"]);
    let nickname = find(&["nickname"]);
    let company = find(&["organization name", "organization 1 - name", "company"]);
    let job = find(&["organization title", "organization 1 - title", "job title"]);
    let notes = find(&["notes"]);
    let display = find(&["display name", "name"]);
    // Google: "Phone 1 - Label"/"Phone 1 - Type" and "Phone 1 - Value" (several split by " ::: ")
    let mut phone_cols: Vec<(Option<usize>, usize, &'static str)> = Vec::new();
    let mut email_cols: Vec<usize> = Vec::new();
    for n in 1..=9 {
        if let Some(v) = find(&[format!("phone {n} - value").as_str()]) {
            let label = find(&[
                format!("phone {n} - label").as_str(),
                format!("phone {n} - type").as_str(),
            ]);
            phone_cols.push((label, v, ""));
        }
        if let Some(v) = find(&[format!("e-mail {n} - value").as_str()]) {
            email_cols.push(v);
        }
    }
    // Outlook: its own columns for each kind
    for (name, kind) in [
        ("mobile phone", "Mobile"),
        ("home phone", "Home"),
        ("business phone", "Work"),
        ("other phone", "Other"),
        ("primary phone", "Other"),
    ] {
        if let Some(v) = find(&[name]) {
            phone_cols.push((None, v, kind));
        }
    }
    for name in [
        "e-mail address",
        "e-mail 2 address",
        "e-mail 3 address",
        "email",
    ] {
        if let Some(v) = find(&[name]) {
            email_cols.push(v);
        }
    }
    let cell = |r: &[String], i: Option<usize>| -> String {
        i.and_then(|i| r.get(i))
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    rest.iter()
        .filter(|r| r.iter().any(|c| !c.trim().is_empty()))
        .filter_map(|r| {
            let mut c = Contact {
                given: cell(r, given),
                middle: cell(r, middle),
                family: cell(r, family),
                nickname: cell(r, nickname),
                company: cell(r, company),
                job: cell(r, job),
                notes: cell(r, notes),
                ..Contact::default()
            };
            if c.given.is_empty() && c.family.is_empty() {
                c.given = cell(r, display);
            }
            for (label, v, fixed) in &phone_cols {
                let l = if fixed.is_empty() {
                    cell(r, *label)
                } else {
                    (*fixed).to_string()
                };
                for value in cell(r, Some(*v))
                    .split(":::")
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    let (kind, label) = phone_kind(&l);
                    c.phones.push(Labelled {
                        value: value.to_string(),
                        kind,
                        label,
                    });
                }
            }
            for v in &email_cols {
                for value in cell(r, Some(*v))
                    .split(":::")
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    c.emails.push(Labelled {
                        value: value.to_string(),
                        kind: 1,
                        label: String::new(),
                    });
                }
            }
            let named = !(c.given.is_empty() && c.family.is_empty() && c.company.is_empty());
            (named || !c.phones.is_empty() || !c.emails.is_empty()).then_some(c)
        })
        .collect()
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    const XML: &str = r#"<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<!--File Created By SMS Backup & Restore-->
<smses count="2">
  <sms protocol="0" address="0491 570 110" date="1765000000000" type="1" subject="null" body="Can you grab milk? &amp; bread &#128512;" toa="null" sc_toa="null" service_center="null" read="1" status="-1" locked="0" date_sent="1765000000000" sub_id="1" readable_date="" contact_name="Ava" />
  <mms date="1765000100000" ct_t="application/vnd.wap.multipart.related" msg_box="2" m_type="128" read="1" sub_id="1" text_only="1">
    <parts>
      <part seq="0" ct="text/plain" name="null" chset="106" cd="null" fn="null" cid="&lt;text&gt;" cl="text.txt" ctt_s="null" ctt_t="null" text="On my way" />
    </parts>
    <addrs>
      <addr address="0491 570 110" type="151" charset="106" />
    </addrs>
  </mms>
</smses>"#;

    #[test]
    fn sms_backup_and_restore_texts_and_picture_messages() {
        let p = read(XML.as_bytes()).unwrap().unwrap();
        assert_eq!(p.texts.len(), 2);
        let j = backup::write_texts(&p.texts);
        assert!(j.contains("Can you grab milk? & bread 😀"), "{j}");
        assert!(j.contains("On my way"));
        assert!(j.contains("\"messageBox\":2"));
    }

    #[test]
    fn its_calls_and_qksms_and_spreadsheets() {
        let calls = r#"<?xml version='1.0' ?><calls count="1"><call number="0491570110" duration="125" date="1765000000000" type="2" presentation="1" contact_name="(Unknown)" /></calls>"#;
        let p = read(calls.as_bytes()).unwrap().unwrap();
        assert_eq!(p.calls.len(), 1);
        assert_eq!(p.calls[0].duration, 125);
        assert_eq!(p.calls[0].name, "");
        let q = r#"{"messageCount":1,"messages":[{"type":2,"address":"0491570156","date":1765,"dateSent":0,"read":true,"status":-1,"body":"Hi","protocol":0,"serviceCenter":null,"locked":false,"subId":-1}]}"#;
        assert_eq!(read(q.as_bytes()).unwrap().unwrap().texts.len(), 1);
        let google = "First Name,Middle Name,Last Name,Phone 1 - Label,Phone 1 - Value,E-mail 1 - Label,E-mail 1 - Value\nAva,,Nguyen,Mobile,0491 570 110 ::: 07 7010 1234,* Home,ava@example.com\n\"Lee, Jordan\",,,,,,\n";
        let c = read(google.as_bytes()).unwrap().unwrap().contacts;
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].phones.len(), 2);
        assert_eq!(c[0].phones[0].kind, 2);
        assert_eq!(c[0].emails[0].value, "ava@example.com");
        assert_eq!(c[1].given, "Lee, Jordan");
        let outlook = "First Name,Last Name,Mobile Phone,E-mail Address,Company\nLeo,Martin,0491 570 113,leo@example.com,Example Co\n";
        let c = csv_contacts(outlook);
        assert_eq!(c[0].phones[0].value, "0491 570 113");
        assert_eq!(c[0].company, "Example Co");
        assert!(read(b"hello there").is_none());
    }
}
